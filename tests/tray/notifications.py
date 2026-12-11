#!/usr/bin/python3
"""Private notification oracle: only allowlisted, redacted payloads."""
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName("org.freedesktop.Notifications", bus=bus)
INTERFACE = "org.freedesktop.Notifications"
BODIES = {
    "Tailscale reports Running.": "Running",
    "Tailscale reports Stopped.": "Stopped",
    "Tailscale requires sign-in.": "NeedsLogin",
    "Tailscale requires device approval.": "NeedsApproval",
}


class Notifications(dbus.service.Object):
    def __init__(self):
        super().__init__(name, "/org/freedesktop/Notifications")
        self.count = 0

    @dbus.service.method(INTERFACE, in_signature="susssasa{sv}i", out_signature="u")
    def Notify(self, app, replace, icon, summary, body, actions, hints, timeout):
        if (
            app != "EasyTailscale" or replace != 0 or icon != ""
            or summary != "EasyTailscale" or body not in BODIES
            or actions or hints or timeout != -1
        ):
            print("INVALID", flush=True)
            raise dbus.exceptions.DBusException("Unexpected notification payload")
        self.count += 1
        print("NOTICE " + BODIES[body], flush=True)
        return dbus.UInt32(self.count)


server = Notifications()
print("READY", flush=True)
GLib.MainLoop().run()
