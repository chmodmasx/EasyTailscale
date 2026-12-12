// Test-only wrapper around Tailscale's upstream integration fixture.
// Not a production control server or relay. All listeners bind to loopback.
package main

import (
	"context"
	"log"
	"net"
	"net/http"
	"net/http/httptest"
	"os"

	"tailscale.com/derp/derpserver"
	"tailscale.com/net/stunserver"
	"tailscale.com/tailcfg"
	"tailscale.com/tstest/integration/testcontrol"
	"tailscale.com/types/key"
)

func main() {
	if len(os.Args) != 1 {
		switch {
		case len(os.Args) == 2 && os.Args[1] == "taildrop-progress":
			os.Exit(fixtureTaildropProgress())
		case len(os.Args) == 2 && os.Args[1] == "ipn-watch":
			os.Exit(fixtureWatchIPN())
		case len(os.Args) == 2 && os.Args[1] == "service":
			fixtureService()
			return
		case len(os.Args) == 2 && os.Args[1] == "local-check":
			os.Exit(fixtureProbe("127.0.0.1", false))
		case len(os.Args) == 3 && os.Args[1] == "peer-check":
			os.Exit(fixtureProbe(os.Args[2], true))
		default:
			os.Exit(2)
		}
	}
	const address = "127.0.0.1:18080"
	listener, err := net.Listen("tcp", address)
	if err != nil {
		log.Fatal("fixture listener unavailable")
	}
	defer listener.Close()

	// Match upstream RunDERPAndSTUN: Starting needs a live peer or DERP.
	// The self-signed test TLS server and its map exist only in this fixture.
	discard := func(string, ...any) {}
	relay := derpserver.New(key.NewNode(), discard)
	defer relay.Close()
	tlsServer := httptest.NewTLSServer(derpserver.AddWebSocketSupport(relay, derpserver.Handler(relay)))
	defer tlsServer.Close()
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()
	stun := stunserver.New(ctx)
	if err := stun.Listen("127.0.0.1:0"); err != nil {
		log.Fatal("fixture STUN unavailable")
	}
	go func() {
		if err := stun.Serve(); err != nil {
			log.Print("fixture STUN stopped")
		}
	}()
	control := &testcontrol.Server{
		ExplicitBaseURL: "http://" + address,
		DERPMap: &tailcfg.DERPMap{
			Regions: map[tailcfg.DERPRegionID]*tailcfg.DERPRegion{
				1: {
					RegionID: 1, RegionCode: "test",
					Nodes: []*tailcfg.DERPNode{{
						Name: "fixture-relay", RegionID: 1,
						HostName: "127.0.0.1", IPv4: "127.0.0.1", IPv6: "none",
						STUNPort: stun.LocalAddr().(*net.UDPAddr).Port,
						STUNTestIP: "127.0.0.1",
						DERPPort: tlsServer.Listener.Addr().(*net.TCPAddr).Port,
						InsecureForTests: true,
					}},
				},
			},
		},
		RequireAuth: os.Getenv("EASY_FIXTURE_REQUIRE_AUTH") == "1",
		RequireMachineAuth: os.Getenv("EASY_FIXTURE_MODE") == "approval",
		AllNodesSameUser: true,
		AllOnline: true,
		Logf: discard,
	}
	if os.Getenv("EASY_FIXTURE_MODE") == "approval" {
		go runApprovalScenario(control)
	}
	if err := http.Serve(listener, control); err != nil {
		log.Fatal("fixture server stopped")
	}
}
