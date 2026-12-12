# Real chooser acceptance

Native portal adapters (KDE and GTK) are exercised independently on a
disposable hosted runner using a private Wayland compositor, D-Bus session,
home and explicit backend config. The GTK backend is the common GNOME file
chooser backend; this is not a complete GNOME login-session validation.
Require native xdg_shell windows, actual keyboard input, exact selected
synthetic file/folder paths, and actual cancellation. No mock backend,
physical host input or production data. Screenshot artifacts retained.
Pending CI; the preceding mock D-Bus and Iced tests passed independently.
