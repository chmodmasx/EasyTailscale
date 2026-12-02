"""Contract tests for the trace oracle; no compositor needed."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

VERIFY = Path(__file__).with_name("verify-frame.py")
TRACE = """[1.0] -> xdg_wm_base@4.get_xdg_surface(new id xdg_surface@20, wl_surface@19)
[1.1] -> xdg_surface@20.get_toplevel(new id xdg_toplevel@21)
[1.2] -> xdg_toplevel@21.set_title("EasyTailscale — Preview")
[1.3] -> xdg_surface@20.ack_configure(44)
[1.4] -> wl_surface@19.attach(wl_buffer@22, 0, 0)
[1.5] -> wl_surface@19.frame(new id wl_callback@23)
[1.6] wl_callback@23.done(42)
"""


class FrameOracle(unittest.TestCase):
    def verify(self, trace):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "trace"
            path.write_text(trace)
            return subprocess.run(
                [sys.executable, str(VERIFY), str(path)],
                capture_output=True,
                check=False,
            ).returncode

    def test_real_frame(self):
        self.assertEqual(self.verify(TRACE), 0)

    def test_callback_for_other_surface(self):
        self.assertNotEqual(self.verify(TRACE.replace("wl_surface@19.frame", "wl_surface@99.frame")), 0)

    def test_no_buffer(self):
        self.assertNotEqual(self.verify(TRACE.replace("attach(wl_buffer@22", "attach(nil")), 0)

    def test_no_callback(self):
        self.assertNotEqual(self.verify(TRACE.replace("wl_callback@23.done", "wl_callback@99.done")), 0)

    def test_other_title(self):
        self.assertNotEqual(self.verify(TRACE.replace("EasyTailscale — Preview", "Other app")), 0)


if __name__ == "__main__":
    unittest.main()
