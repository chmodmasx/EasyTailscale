# tailscale-client

Initial Linux CLI read-only adapter behind feature `cli`. The command is fixed to /usr/bin/tailscale status --json --peers=false, with no PATH lookup, shell, sudo, environment secrets, or raw logging. Output and deadline are bounded; failure does not invent status. Only recognized backend state and coarse health are exposed. Provider identity, peers and mutation capability are deliberately withheld. Version compatibility, actual live CLI execution, profile source, worker and GUI wiring remain separate gates. The fixture CI uses an isolated, unregistered official daemon, without networking or production credentials.

Dedicated installed-path integration tests are ignored during ordinary local tests and explicitly invoked in the isolated CI container. They exercise the actual fixed-path CLI/daemon chain without administrator privileges in the adapter process. No enrollment or peer inventory is implied.

Separate client_version and versions diagnostics expose only numeric release components and client development/unstable flags. They do not perform update checks, enable operations or determine compatibility. The installed-path integration tests cover both forms; results pending for the new candidate.

The inventory module is an independent read-only observation contract, separate from status and version. It is not wired to the GUI until an enrolled test network is validated. It retains no raw JSON or keys and returns None rather than inventing an inventory for an unidentified scope.

The observation module composes status and inventory from a single full response with a shared timestamp. Invalid inventory does not erase valid status. If the full command fails, a fresh minimal read can still report status without any inventory. No UI or mutation behavior is activated by this API.

Enrolled two-daemon fixture passed in run 46653868276, including scope, local and peer identities and observation timestamp. This is isolated upstream fixture interoperability, not a SaaS test.
