"""Verify a synthetic preview's native xdg surface submitted a frame.

A mapped toplevel, configure acknowledgment, non-null buffer attachment
and completed frame callback must belong to the same surface. This is
protocol evidence, not proof of pixel correctness or accessibility.
"""
import re
import sys
from pathlib import Path

trace = Path(sys.argv[1]).read_text(errors="replace")
title = sys.argv[2] if len(sys.argv) > 2 else "EasyTailscale — Preview"
object_id = r"[@#](\d+)"
surface_for_xdg = {}
surface_for_top = {}
title_tops = set()
acked = set()
attached = set()
pending = {}
completed = set()

for line in trace.splitlines():
    match = re.search(r"xdg_wm_base" + object_id + r"\.get_xdg_surface\(new id xdg_surface" + object_id + r", wl_surface" + object_id, line)
    if match:
        surface_for_xdg[match[2]] = match[3]
    match = re.search(r"xdg_surface" + object_id + r"\.get_toplevel\(new id xdg_toplevel" + object_id, line)
    if match and match[1] in surface_for_xdg:
        surface_for_top[match[2]] = surface_for_xdg[match[1]]
    match = re.search(r'xdg_toplevel' + object_id + r'\.set_title\("' + re.escape(title) + r'"\)', line)
    if match:
        title_tops.add(match[1])
    match = re.search(r"xdg_surface" + object_id + r"\.ack_configure\(", line)
    if match and match[1] in surface_for_xdg:
        acked.add(surface_for_xdg[match[1]])
    match = re.search(r"wl_surface" + object_id + r"\.attach\(wl_buffer" + object_id, line)
    if match:
        attached.add(match[1])
    match = re.search(r"wl_surface" + object_id + r"\.frame\(new id wl_callback" + object_id, line)
    if match:
        pending[match[2]] = match[1]
    match = re.search(r"wl_callback" + object_id + r"\.done\(", line)
    if match and match[1] in pending:
        completed.add(pending.pop(match[1]))

target = {surface_for_top[top] for top in title_tops if top in surface_for_top}
if not target & acked & attached & completed:
    raise SystemExit(1)
print("Native xdg_toplevel configured, buffer attached and frame callback completed: PASS")
