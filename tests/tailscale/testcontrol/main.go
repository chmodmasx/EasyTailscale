// Test-only wrapper around Tailscale's upstream integration fixture.
// Not a production control server or relay. All listeners bind to loopback.
package main

import (
	"context"
	"log"
	"net"
	"net/http"
	"net/http/httptest"

	"tailscale.com/derp/derpserver"
	"tailscale.com/net/stunserver"
	"tailscale.com/tailcfg"
	"tailscale.com/tstest/integration/testcontrol"
	"tailscale.com/types/key"
)

func main() {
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
		AllNodesSameUser: true,
		AllOnline: true,
		Logf: discard,
		ModifyFirstMapResponse: func(response *tailcfg.MapResponse, _ *tailcfg.MapRequest) {
			if response.Node != nil {
				response.Node.StableTailnetID = tailcfg.StableTailnetID("synthetic-network-a")
			}
		},
	}
	if err := http.Serve(listener, control); err != nil {
		log.Fatal("fixture server stopped")
	}
}
