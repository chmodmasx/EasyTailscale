#!/usr/bin/python3
"""Test-only fake SNI watcher; run exclusively under dbus-run-session."""
import sys
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName("org.kde.StatusNotifierWatcher", bus=bus)
WATCHER = "org.kde.StatusNotifierWatcher"


class Watcher(dbus.service.Object):
    def __init__(self):
        super().__init__(name, "/StatusNotifierWatcher")
        self.items = []

    @dbus.service.method(WATCHER, in_signature="s", out_signature="")
    def RegisterStatusNotifierItem(self, service):
        self.items.append(service + "/StatusNotifierItem")
        with open(sys.argv[1], "w", encoding="utf-8") as target:
            target.write(str(service) + "\n")

    @dbus.service.method(
        "org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v"
    )
    def Get(self, interface, prop):
        if interface != WATCHER:
            raise dbus.exceptions.DBusException("Unknown interface")
        if prop == "IsStatusNotifierHostRegistered":
            return dbus.Boolean(True)
        if prop == "RegisteredStatusNotifierItems":
            return dbus.Array(self.items, signature="s")
        raise dbus.exceptions.DBusException("Unknown property")

    @dbus.service.method(
        "org.freedesktop.DBus.Properties", in_signature="s", out_signature="a{sv}"
    )
    def GetAll(self, interface):
        return {
            "IsStatusNotifierHostRegistered": dbus.Boolean(True),
            "RegisteredStatusNotifierItems": dbus.Array(self.items, signature="s"),
        }


watcher = Watcher()
print("READY", flush=True)
GLib.MainLoop().run()
