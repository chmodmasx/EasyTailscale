/* Test-only persistent input device on a private Wayland compositor.
 * The application never links to this helper or requests input injection.
 */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <wayland-client.h>
#include "virtual-pointer-client.h"

static struct wl_seat *seat;
static struct zwlr_virtual_pointer_manager_v1 *manager;
static uint32_t capabilities;

static void seat_caps(void *data, struct wl_seat *value, uint32_t caps) {
    (void)data; (void)value;
    capabilities = caps;
}
static void seat_name(void *data, struct wl_seat *value, const char *name) {
    (void)data; (void)value; (void)name;
}
static const struct wl_seat_listener seat_listener = {
    .capabilities = seat_caps, .name = seat_name,
};
static void global(void *data, struct wl_registry *registry, uint32_t name,
                   const char *interface, uint32_t version) {
    (void)data;
    if (!seat && strcmp(interface, wl_seat_interface.name) == 0) {
        seat = wl_registry_bind(registry, name, &wl_seat_interface,
                                version < 5 ? version : 5);
        wl_seat_add_listener(seat, &seat_listener, NULL);
    } else if (!manager && strcmp(interface, zwlr_virtual_pointer_manager_v1_interface.name) == 0) {
        manager = wl_registry_bind(registry, name, &zwlr_virtual_pointer_manager_v1_interface, 1);
    }
}
static void removed(void *data, struct wl_registry *registry, uint32_t name) {
    (void)data; (void)registry; (void)name;
}
static const struct wl_registry_listener registry_listener = {
    .global = global, .global_remove = removed,
};
int main(void) {
    struct wl_display *display = wl_display_connect(NULL);
    if (!display) return 1;
    struct wl_registry *registry = wl_display_get_registry(display);
    wl_registry_add_listener(registry, &registry_listener, NULL);
    if (wl_display_roundtrip(display) < 0 || !seat || !manager) return 2;
    struct zwlr_virtual_pointer_v1 *pointer =
        zwlr_virtual_pointer_manager_v1_create_virtual_pointer(manager, seat);
    if (!pointer || wl_display_roundtrip(display) < 0) return 3;
    for (int i = 0; i < 5 && !(capabilities & WL_SEAT_CAPABILITY_POINTER); ++i) {
        if (wl_display_roundtrip(display) < 0) return 4;
    }
    if (!(capabilities & WL_SEAT_CAPABILITY_POINTER)) return 5;
    puts("READY");
    fflush(stdout);
    while (wl_display_dispatch(display) >= 0) {}
    zwlr_virtual_pointer_v1_destroy(pointer);
    zwlr_virtual_pointer_manager_v1_destroy(manager);
    wl_seat_destroy(seat);
    wl_registry_destroy(registry);
    wl_display_disconnect(display);
    return 0;
}
