# Real chooser acceptance

Native portal adapters (KDE and GTK) are exercised independently on a
disposable hosted runner using a private Wayland compositor, D-Bus session,
home and explicit backend config. The GTK backend is the common GNOME file
chooser backend; this is not a complete GNOME login-session validation.
Require native xdg_shell windows, actual keyboard input, exact selected
synthetic file/folder paths, and actual cancellation. No mock backend,
physical host input or production data. Screenshot artifacts retained.
Pending CI; the preceding mock D-Bus and Iced tests passed independently.

Initial run 49034977239: GTK opened an actual focused xdg_shell file dialog (artifact 16642651834); the automated path selection did not complete. KDE backend aborted with missing Qt shell integration (artifact 16643000583). Add the explicit Qt Wayland package for KDE, PipeWire runtime config, private FUSE mount cleanup, longer input sequencing and intermediate screenshots. No product portal code changed; both backends remain pending real selection/cancellation acceptance.

Run 49035546990 opened both native dialogs but failed selection. Screenshots show GTK leaving the full path in its location entry and KDE navigating to the synthetic Home with neither file selected nor Open enabled. The next test uses guarded native pointer clicks on the fixed 1280x800 isolated compositor and keeps screenshots. Folder layout still requires CI validation. Exact path and cancellation assertions remain unchanged; no production adapter changes or additional privileges.

Run 49038671269 now emitted FILE_PASS in both backends. Directory acceptance failed: GTK Select was disabled in location-entry mode; KDE used a distinct Qt folder layout whose Choose button is at (1230,747), not the file Open position. The next iteration selects the sole directory from GTK's isolated Home and clicks Choose in KDE. Cancellation still requires the actual Rust assertion. Startup logs also show a manual frontend process losing the D-Bus activation race; this is recorded separately and is not established as the directory failure cause.

Run 49038918287: KDE passed all three markers (file, directory, cancel). GTK file passed, but folder assertion failed. Its Home screenshot shows a disabled file row at y=130 and the folder row at y=155, beneath the header, whereas the previous click targeted the header. Correct only the GTK row selection based on artifact 16643518327, keep exact path assertion and repeat both backend jobs.

Run 49039125332: KDE passed all three markers. GTK passed FILE_PASS and DIRECTORY_PASS, then the exact cancellation assertion failed after 125.72 seconds (artifact 16643743161, probe.log). The captured GTK cancellation.png shows the native Cancel button at (47,23) on the focused 1280x800 surface. Use that actual button instead of Escape; preserve the assertion and repeat both jobs.
