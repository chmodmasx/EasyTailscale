# diagnostics

M5 initial domain candidate: coarse typed local snapshot summary, excluding all profile and peer data. Unavailable snapshots cannot report stale Running or capability. No export, telemetry, network probes or filesystem writes.

The M5 branch stages a local read-only Diagnostics page using the existing redacted status report and Summary::from_observation. It shares the existing bounded observation scheduler, does not initiate probes, and does not claim network reachability. Initial desktop CI reached only formatting; apply pinned rustfmt diagnostics and retest.
