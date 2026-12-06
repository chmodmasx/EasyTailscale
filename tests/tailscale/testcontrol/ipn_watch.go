// Test-only upstream LocalAPI observer. Never distributed with the product.
package main

import (
	"context"
	"fmt"
	"time"

	"tailscale.com/client/local"
	"tailscale.com/ipn"
)

// Only fixed category markers are emitted, not notifications, preferences,
// auth URLs, session identifiers or arbitrary upstream error messages.
func fixtureWatchIPN() int {
	ctx, cancel := context.WithTimeout(context.Background(), 75*time.Second)
	defer cancel()
	client := &local.Client{
		Socket:        "/var/run/tailscale/tailscaled.sock",
		UseSocketOnly: true,
	}
	watcher, err := client.WatchIPNBus(ctx, ipn.NotifyInitialState)
	if err != nil {
		fmt.Println("IPN_GATE: subscribe-failed")
		return 1
	}
	defer watcher.Close()
	expected := []ipn.State{ipn.Running, ipn.Stopped, ipn.Running}
	markers := []string{"initial-running", "observed-stopped", "observed-running"}
	for phase, want := range expected {
		for {
			n, err := watcher.Next()
			if err != nil || n.ErrMessage != nil || n.Suspended {
				fmt.Println("IPN_GATE: stream-failed")
				return 1
			}
			if n.State == nil {
				if phase == 0 {
					fmt.Println("IPN_GATE: missing-initial-state")
					return 1
				}
				continue
			}
			if *n.State == want {
				fmt.Println("IPN_GATE: " + markers[phase])
				break
			}
			// Duplicates and Starting during explicit reconnect are allowed.
			// Other states invalidate the scenario rather than being waited away.
			if (phase == 1 && *n.State == ipn.Running) ||
				(phase == 2 && (*n.State == ipn.Stopped || *n.State == ipn.Starting)) {
				continue
			}
			fmt.Println("IPN_GATE: unexpected-state")
			return 1
		}
	}
	// An independently stopped daemon must close the original subscription.
	// A context deadline is not accepted as evidence of daemon disconnect.
	for {
		_, err := watcher.Next()
		if err != nil {
			if ctx.Err() != nil {
				fmt.Println("IPN_GATE: disconnect-timeout")
				return 1
			}
			fmt.Println("IPN_GATE: stream-closed")
			return 0
		}
	}
}
