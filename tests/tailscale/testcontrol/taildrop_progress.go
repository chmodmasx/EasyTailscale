// Test-only real transport oracle. It is not linked into the Rust product.
package main

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"time"

	"tailscale.com/client/local"
	"tailscale.com/ipn"
	"tailscale.com/tailcfg"
)

const fixtureSize = 4 * 1024 * 1024

type pacedFixtureReader struct {
	ctx context.Context
	r   *bytes.Reader
}

func (r *pacedFixtureReader) Read(p []byte) (int, error) {
	select {
	case <-r.ctx.Done():
		return 0, r.ctx.Err()
	case <-time.After(100 * time.Millisecond):
	}
	if len(p) > 64*1024 {
		p = p[:64*1024]
	}
	return r.r.Read(p)
}

// Only fixed synthetic fixture names, socket paths and bytes are accepted.
// No user supplied file, peer, network, or arguments.
func fixtureTaildropProgress() int {
	if os.Getenv("EASY_FIXTURE_MODE") != "taildrop-progress" {
		return 2
	}
	ctx, cancel := context.WithTimeout(context.Background(), 100*time.Second)
	defer cancel()
	a := &local.Client{Socket: "/var/run/tailscale/tailscaled.sock", UseSocketOnly: true}
	b := &local.Client{Socket: "/tmp/b.sock", UseSocketOnly: true}
	if err := runTaildropProgress(ctx, a, b); err != nil {
		fmt.Println("TAILDROP_PROGRESS: FAIL", err)
		return 1
	}
	return 0
}

func runTaildropProgress(ctx context.Context, a, b *local.Client) error {
	sa, err := a.Status(ctx)
	if err != nil || sa.Self == nil || sa.Self.HostName != "fixture-a" || sa.BackendState != "Running" {
		return errors.New("unexpected synthetic sender")
	}
	sb, err := b.Status(ctx)
	if err != nil || sb.Self == nil || sb.Self.HostName != "fixture-b" || sb.BackendState != "Running" {
		return errors.New("unexpected synthetic receiver")
	}
	targets, err := a.FileTargets(ctx)
	if err != nil || len(targets) != 1 || targets[0].Node == nil || targets[0].Node.StableID != sb.Self.ID {
		return errors.New("unexpected fixture target catalog")
	}
	peer := sb.Self.ID
	if peer == "" || peer == sa.Self.ID {
		return errors.New("invalid fixture identity")
	}
	payload := bytes.Repeat([]byte{'P'}, fixtureSize)
	if err := observeFixtureTransfer(ctx, a, peer, "progress-fixture.bin", payload, false); err != nil {
		return err
	}
	rc, size, err := b.GetWaitingFile(ctx, "progress-fixture.bin")
	if err != nil {
		return errors.New("acknowledged fixture not in inbox")
	}
	got, err := io.ReadAll(io.LimitReader(rc, fixtureSize+1))
	rc.Close()
	if err != nil || size != fixtureSize || !bytes.Equal(got, payload) {
		return errors.New("received fixture byte mismatch")
	}
	fmt.Println("TAILDROP_PROGRESS: VERIFIED_RECEIVED_BYTES")
	if err := b.DeleteWaitingFile(ctx, "progress-fixture.bin"); err != nil {
		return errors.New("fixture cleanup failed")
	}
	if err := observeFixtureTransfer(ctx, a, peer, "cancel-fixture.bin", payload, true); err != nil {
		return err
	}
	// A cancellation is not a rollback claim. Independently check only that
	// this particular deliberately interrupted fixture is not a completed file.
	waiting, err := b.WaitingFiles(ctx)
	if err != nil {
		return errors.New("inbox observation unavailable")
	}
	for _, file := range waiting {
		if file.Name == "cancel-fixture.bin" {
			return errors.New("interrupted fixture already completed")
		}
	}
	fmt.Println("TAILDROP_PROGRESS: CANCELLED_NO_COMPLETED_FILE")
	fmt.Println("TAILDROP_PROGRESS: COMPLETE")
	return nil
}

func observeFixtureTransfer(parent context.Context, client *local.Client, peer tailcfg.StableNodeID, name string, payload []byte, cancelAfterProgress bool) error {
	ctx, stop := context.WithTimeout(parent, 40*time.Second)
	defer stop()
	watcher, err := client.WatchIPNBus(ctx, ipn.NotifyInitialOutgoingFiles|ipn.NotifyPeerChanges)
	if err != nil {
		return errors.New("progress subscription unavailable")
	}
	defer watcher.Close()
	initial, err := watcher.Next()
	if err != nil {
		return errors.New("initial observation unavailable")
	}
	for _, file := range initial.OutgoingFiles {
		if file.PeerID == peer && file.Name == name {
			return errors.New("fixture operation name already exists")
		}
	}
	updates := make(chan *ipn.Notify, 8)
	go func() {
		defer close(updates)
		for {
			event, err := watcher.Next()
			if err != nil {
				return
			}
			select {
			case updates <- event:
			case <-ctx.Done():
				return
			}
		}
	}()
	sendCtx, cancelSend := context.WithCancel(ctx)
	defer cancelSend()
	result := make(chan error, 1)
	go func() {
		result <- client.PushFile(sendCtx, peer, int64(len(payload)), name, &pacedFixtureReader{ctx: sendCtx, r: bytes.NewReader(payload)})
	}()
	var id string
	var last int64
	intermediate := false
	finished := false
	acknowledged := false
	cancelled := false
	for {
		select {
		case <-ctx.Done():
			return errors.New("fixture operation deadline")
		case err := <-result:
			result = nil
			if cancelAfterProgress {
				if !cancelled || err == nil {
					return errors.New("interrupted operation unexpectedly acknowledged")
				}
				fmt.Println("TAILDROP_PROGRESS: CANCEL_REQUEST_RETURNED")
				return nil
			}
			if err != nil {
				return errors.New("real transfer failed")
			}
			acknowledged = true
		case event, ok := <-updates:
			if !ok {
				return errors.New("progress stream closed")
			}
			for _, file := range event.OutgoingFiles {
				if file.PeerID != peer || file.Name != name {
					continue
				}
				if file.ID == "" || file.DeclaredSize != int64(len(payload)) ||
					(id != "" && file.ID != id) || file.Sent < last || file.Sent > int64(len(payload)) {
					return errors.New("inconsistent real progress")
				}
				id = file.ID
				last = file.Sent
				if last > 0 && last < int64(len(payload)) && !file.Finished && !intermediate {
					intermediate = true
					fmt.Println("TAILDROP_PROGRESS: INTERMEDIATE_BYTES")
					if cancelAfterProgress {
						cancelled = true
						cancelSend()
					}
				}
				if file.Finished {
					finished = true
				}
			}
		}
		// Finished/Succeeded on the bus is not the acceptance oracle.
		// Require actual response AND a subsequent byte-for-byte inbox check.
		if !cancelAfterProgress && acknowledged && finished {
			if !intermediate {
				return errors.New("no intermediate real progress observed")
			}
			fmt.Println("TAILDROP_PROGRESS: ACKNOWLEDGED")
			return nil
		}
	}
}
