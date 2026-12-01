"""Add a persistent synthetic network ID to the pinned upstream test fixture.

Only the disposable upstream testcontrol source is modified. The official
CLI/daemon binaries and product source are untouched.
"""
import pathlib
import sys

path = pathlib.Path(sys.argv[1]) / "tstest/integration/testcontrol/testcontrol.go"
source = path.read_text()
marker = 'StableID:          tailcfg.StableNodeID(fmt.Sprintf("TESTCTRL%08x", int(nodeID))),'
if source.count(marker) != 1:
    raise SystemExit("unexpected upstream fixture layout")
source = source.replace(
    marker,
    marker + '\n\t\t\tStableTailnetID: tailcfg.StableTailnetID("synthetic-network-a"),',
)
path.write_text(source)
print("Persistent synthetic fixture identity configured")
