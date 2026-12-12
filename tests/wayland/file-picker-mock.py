"""Disposable D-Bus fixture; responds immediately to test subscription ordering."""
import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName("org.freedesktop.portal.Desktop", bus=bus)
count = 0


class Request(dbus.service.Object):
    @dbus.service.signal("org.freedesktop.portal.Request", signature="ua{sv}")
    def Response(self, response, results):
        pass

    @dbus.service.method("org.freedesktop.portal.Request")
    def Close(self):
        pass


class Portal(dbus.service.Object):
    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
    def Get(self, interface, prop):
        assert interface == "org.freedesktop.portal.FileChooser" and prop == "version"
        return dbus.UInt32(4)

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        return {"version": dbus.UInt32(4)} if interface == "org.freedesktop.portal.FileChooser" else {}

    @dbus.service.method("org.freedesktop.portal.FileChooser", in_signature="ssa{sv}", out_signature="o", sender_keyword="sender")
    def OpenFile(self, parent, title, options, sender=None):
        global count
        count += 1
        assert parent == "" and not options["multiple"]
        assert bool(options["directory"]) == (count == 2)
        token = str(options["handle_token"])
        path = "/org/freedesktop/portal/desktop/request/" + sender[1:].replace(".", "_") + "/" + token
        request = Request(bus, path)
        requests.append(request)
        if count == 2:
            request.Response(1, {})
        else:
            uri = "file:///synthetic/example%20file.txt" if count == 1 else "https://example.invalid/file"
            request.Response(0, {"uris": dbus.Array([uri], signature="s")})
        return dbus.ObjectPath(path)


requests = []
portal = Portal(bus, "/org/freedesktop/portal/desktop")
GLib.MainLoop().run()
