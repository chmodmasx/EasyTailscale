# Roadmap

- M0: repository, domain boundaries and documentation (scaffold only).
- M1a: dependency-free core state contracts, fake backend, workspace checks and lockfile; no privileges.
- M1b: minimal native Iced window, design tokens, native QR widget and theme/renderer feasibility; validate keyboard, scaling and accessibility limitations.
- M2a: official daemon discovery, read-only status adapter, version fixtures and permission UX.
- M2b: real QR/browser enrollment and safe connect/disconnect on isolated test machines; signed package installation feasibility.
- M3: persistent connection, explicit disconnect and N-device inventory; restart and failure validation.
- M4: tray and desktop notifications; packaging and usability checks.
- M5: optional file transfer and diagnostic features.
- Separate research track: scoped temporary access and Headscale. Exact time-limited mode is blocked until upstream capabilities, plan/role constraints, overlapping grants and revocation enforcement are verified. Prefer documented sharing with manual revocation as a distinct later feature; no guest access to the whole tailnet by default.

License choice and trademark review remain open. Do not release or use upstream logos while these questions remain unresolved.
