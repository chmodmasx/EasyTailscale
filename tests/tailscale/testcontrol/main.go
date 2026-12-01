// Test-only wrapper around Tailscale's upstream integration fixture.
// Not a production control server. Do not expose outside the isolated container.
package main

import (
    "log"
    "net"
    "net/http"

    "tailscale.com/tailcfg"
    "tailscale.com/tstest/integration/testcontrol"
)

func main() {
    const address = "127.0.0.1:18080"
    listener, err := net.Listen("tcp", address)
    if err != nil {
        log.Fatal("fixture listener unavailable")
    }
    defer listener.Close()
    control := &testcontrol.Server{
        ExplicitBaseURL: "http://" + address,
        DERPMap: &tailcfg.DERPMap{Regions: map[tailcfg.DERPRegionID]*tailcfg.DERPRegion{}},
        AllNodesSameUser: true,
        AllOnline: true,
        Logf: func(string, ...any) {},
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
