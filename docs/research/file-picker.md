# Native file chooser candidate

Use the XDG Desktop Portal FileChooser OpenFile API for files and directories,
with a unique request token and a response subscription before the call.
Do not use GTK/Qt/X11 directly. Local file URI only; selection is not authority
to transfer or open the file, and paths must not enter logs. The first candidate
is an isolated adapter with a private mock portal; a real KDE/GNOME dialog and
Iced composition still need acceptance. Empty parent means the dialog is not
attached to the Iced window. No automatic fallback to arbitrary external commands.

References:
- https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html
- https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Request.html
