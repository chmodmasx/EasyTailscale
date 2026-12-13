# Combined M4/M5 candidate

This branch combines M4 native desktop and M5 diagnostics, Taildrop contracts,
real isolated daemon transport tests and synthetic transfer UI. Both original
branches remain independently testable. All activated public workflows use
hosted runners, not the private self-hosted runner.

- M4: cec9738be902ccb4ccf328d89ae425d74ed25f33
- M5 UI/domain: 6b20a2c89fd0732ebf718323472c01edfc34dbd5
- Explicitly resolve sidebar navigation/diagnostics and observation scheduling;
  preserve native keyboard focus and add the read-only diagnostics target.
- Rustfmt fixes from previous UI CI; no production transfer transport enabled.
- Preserve native Wayland-only features and pinned Rust/Cargo.lock.
- Scale, keyboard, GNOME, Plasma, DEB, enrolled, domain and transport gates run
  on this branch. Failed hosted Spectacle capture is retained on the original
  branch; QEMU visual evidence supersedes it for visual proof only.
- Full guest acceptance stays on DevelopmentLab with reviewed pinned source.

## Release blockers

No release license or trademark/branding approval has been selected.
Do not publish release or binary package. No atomic expected-profile condition
exists on the reviewed upstream Taildrop mutation APIs. Production remains
fail-closed; isolated fixtures can exercise transport. Native file picker,
production progress/cancel, complete keyboard accessibility, enrolled OS
reboot and recovery remain separate acceptance items.

Do not merge to main before evidence review.

## Second integration candidate

Combine previously passing picker (3449dc0), progress (a7c361f) and internal icon/package (39b0a82). The transfer preview uses the real portal selection result and keeps selected paths local; review and progress remain synthetic. Enrolled OS reboot passed private run 49013273678 (artifact 16632823271) with the same synthetic identity and TSMP peer connectivity. Full accessibility deferred by owner; preserve validated sidebar keyboard regression. Release remains unauthorized; no license assumed and production transport remains fail-closed pending supported profile binding.

## Third candidate: real transport regression

Integrate the passing isolated progress fixture b34ed09 (run 49035455180), retaining target, collision/transfer and progress scenarios in the same fail-fast-disabled matrix. Session D-Bus now also triggers when transfer examples change, because its workspace format check covers those sources. Production remains disabled: the fixture does not provide an atomic profile-bound mutation or production receive safety. Re-run all affected gates on this candidate before acceptance.

## Fourth candidate: outgoing event contract and asset evidence

The three real isolated Taildrop scenarios passed run 49038675379 and Session D-Bus passed run 49038675272 on b82198d. Merge the independently approved worker-domain contract (0896cb1, run 49038964377) and asset evidence collector (05685fb, run 49038830515, artifact 16644371686) from the same parent, without replacing unrelated source. Production profile-bound dispatch and safe receive commit are still unimplemented. The audit reports three tracked asset/locale entries and fourteen workspace packages without declared licenses; rights, maintainer, naming and authorization remain pending. Real portal folder/cancel acceptance is still a separate gate; do not merge the experimental portal branch until it passes.

## Fifth candidate: real portal acceptance

Run 49044335695 passed both KDE and GTK jobs with exact local synthetic file and directory selection and cancellation. Merge only the four portal fixture paths from bba0abe; retain formatted examples, worker progress binding, real Taildrop and release evidence. Enable the new gate on the integration candidate. Private installed Plasma regression uses the already passing f965e6b source pin in DevelopmentLab, not a dynamic public ref. The hosted development lab is available on this branch, including exact public source and rustfmt evidence. Production Taildrop remains disabled until profile and filesystem contracts are satisfied.

## Sixth candidate: local receive filesystem safety

Independent run 49044854617 passed pinned formatting, Clippy and unprivileged tests on Ubuntu 24.04 and 26.04 (4be0014). Merge only the six reviewed filesystem feature paths; the local sink is opt-in, descriptor-anchored, non-overwriting, and never deletes a daemon inbox entry. It stages anonymous files with exact size and sync before linking, rejects changed directories and symlink paths, and reports uncertain durability separately. Unsupported O_TMPFILE/openat2/procfs cases fail closed. This is a local filesystem prerequisite, not a production transport, inbox cleanup or UI claim. Keep the product's default feature graph and existing Wayland-only build unchanged. Regression gates are required on this merge.

## Seventh candidate: local send and cancellable receive

Independent Ubuntu 24.04/26.04 matrix runs 49058136240 and 49058105074 both passed pinned Rustfmt, dependency-free default graph, Clippy and isolated filesystem tests. Integrate descriptor-bound regular-file send sources and cooperative cancellation of anonymous local receive staging. No production daemon transport is enabled; profile atomicity, reader deadlines, exact transport acknowledgment and safe inbox cleanup remain separate obligations. No new dependencies or default feature activation.

## Eighth candidate: native Transfers navigation

Run 49058164510 passed formatting, lint, desktop tests and experimental tray compilation at dbf7820. Integrate the exact nine reviewed UI branch paths; retain all previously approved local filesystem features. The live Transfers page reports availability without authorizing real transfer operations. Its profile-scoped transport prerequisite is still open. Prior filesystem integration 02b90bb passed nine workflows. The private Plasma regression 49044330401 passed on pinned f965e6b, not this new candidate. Require new integration regressions.

## Frontend-first cleanup

The official unprivileged CLI transport matrix at 83612e140c414a6b7a9f9f22d69791d0c6378ddf passed run 49073631012. Retire the unused experimental send/receive filesystem modules, local-fs features, exclusive filesystem workflow and empty privileged-helper placeholder. Keep the GUI and operation-domain work; the production transfer page remains disabled until a safe official adapter is wired. No changes to the official daemon or existing product connection path in this cleanup. The prior tree remains available in Git. Locked core, domain, and transport regression results for the cleanup are pending.
