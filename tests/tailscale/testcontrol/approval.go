// Test-only, single-node approval sequence. No additional network endpoint.
package main

import (
	"context"
	"encoding/json"
	"log"
	"os"
	"os/exec"
	"regexp"
	"time"

	"tailscale.com/tstest/integration/testcontrol"
)

const approvalDir = "/tmp/easy-fixture-approval"
const fixtureBase = "http://127.0.0.1:18080"

func awaitApprovalMarker(name string) {
	deadline := time.Now().Add(90 * time.Second)
	for time.Now().Before(deadline) {
		if _, err := os.Stat(approvalDir + "/" + name); err == nil {
			return
		}
		time.Sleep(100 * time.Millisecond)
	}
	log.Fatal("fixture approval marker timeout")
}

func runApprovalScenario(control *testcontrol.Server) {
	awaitApprovalMarker("authenticate")
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	output, err := exec.CommandContext(ctx, "/usr/bin/tailscale", "status", "--json", "--peers=false").Output()
	cancel()
	if err != nil || len(output) > 1024*1024 {
		log.Fatal("fixture pending status unavailable")
	}
	var status struct {
		BackendState string
		AuthURL      string
	}
	if json.Unmarshal(output, &status) != nil || status.BackendState != "NeedsLogin" {
		log.Fatal("fixture pending status invalid")
	}
	// Only a synthetic URL issued by this exact local testcontrol is accepted.
	if !regexp.MustCompile(`^http://127\.0\.0\.1:18080/auth/[0-9a-f]{20,40}$`).MatchString(status.AuthURL) {
		log.Fatal("fixture challenge invalid")
	}
	if control.NumNodes() != 1 || !control.CompleteAuth(status.AuthURL) {
		log.Fatal("fixture authentication failed")
	}
	log.Print("fixture authentication completed")
	awaitApprovalMarker("approve")
	nodes := control.AllNodes()
	if len(nodes) != 1 || nodes[0].MachineAuthorized {
		log.Fatal("fixture approval precondition failed")
	}
	if !control.CompleteDeviceApproval(fixtureBase, fixtureBase+"/admin", &nodes[0].Key) {
		log.Fatal("fixture device approval failed")
	}
	log.Print("fixture device approved")
}
