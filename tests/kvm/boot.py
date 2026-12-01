"""Boot a synthetic x86 BIOS guest, not a Linux or application VM."""
import os
import pathlib
import subprocess
import tempfile

# mov dx, 0xf4; mov al, 0x10; out dx, al; cli; hlt.
# QEMU isa-debug-exit turns the guest's write into exit status 33.
code = bytes.fromhex("ba f4 00 b0 10 ee fa f4")
with tempfile.TemporaryDirectory() as directory:
    image = pathlib.Path(directory) / "boot.img"
    boot = code.ljust(510, b"\0") + b"\x55\xaa"
    image.write_bytes(boot.ljust(1474560, b"\0"))
    result = subprocess.run(
        [
            "qemu-system-x86_64",
            "-accel", "kvm",
            "-cpu", "host",
            "-m", "64M",
            "-drive", f"file={image},format=raw,if=floppy,readonly=on",
            "-boot", "a",
            "-nic", "none",
            "-display", "none",
            "-serial", "none",
            "-monitor", "none",
            "-no-reboot",
            "-device", "isa-debug-exit,iobase=0xf4,iosize=0x04",
        ],
        timeout=45,
        check=False,
    )
    if result.returncode != 33:
        raise SystemExit(f"KVM guest boot not verified: exit {result.returncode}")
    message = "KVM: PASS (synthetic BIOS guest executed under explicit KVM acceleration)"
    print(message)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as output:
            output.write(message + "\n")
