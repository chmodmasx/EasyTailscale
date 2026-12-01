# Test-only upstream fixture

Build against the exact official v1.104.7 commit cbc74fe48ef1b1649f69a4d9a602319427e25102. This is not a second production coordination service or an enrollment bypass: the upstream integration fixture owns its synthetic local nodes and is accessible only at loopback in a disposable container with networking disabled. Its explicit empty DERP map prevents use of the production relay map. AllOnline and the injected StableTailnetID are controlled fixture inputs, not proof of production online/offline or Tailscale SaaS semantics. No real account, host socket, keys or external endpoints. The workflow verifies adapter interoperability with real client/daemon binaries under this fixture. It does not validate service traffic, real QR login, Headscale, or production coordination compatibility. No binaries distributed.

Source: https://github.com/tailscale/tailscale/tree/v1.104.7/tstest/integration/testcontrol

The upstream integration harness uses TS_ASSUME_NETWORK_UP_FOR_TEST, TS_DISABLE_PORTMAPPER, TS_PANIC_IF_HIT_MAIN_CONTROL and a local generate_204 endpoint. Our loopback-only container adopts these test-only settings and separate state directories for both daemons. No such environment variables are set by the product. Failure reporting emits only fixed category counts, never raw logs.
