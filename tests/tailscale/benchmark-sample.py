"""Measure a disposable GUI and its descendants, not the entire runner."""
import json
import os
from pathlib import Path
import statistics
import sys
import time

PROC = Path("/proc")
HZ = os.sysconf("SC_CLK_TCK")
MARKERS = (
    "LAB_STATUS: automatic-read",
    "LAB_STATUS: read-failed",
    "IPN_DESKTOP: event-read",
    "IPN_DESKTOP: safety-read",
    "IPN_DESKTOP: watch-ready",
    "IPN_DESKTOP: watch-ended",
)


def proc_stat(pid):
    # comm may contain spaces or parentheses. Fields after comm start at 3.
    fields = (PROC / str(pid) / "stat").read_text().rsplit(")", 1)[1].split()
    return {
        "start": int(fields[19]),
        "cpu": int(fields[11]) + int(fields[12]),
        "waited": int(fields[13]) + int(fields[14]),
        "rss_pages": int(fields[21]),
    }


def tree(root):
    todo, found = [root], {}
    while todo:
        pid = todo.pop()
        if pid in found:
            continue
        found[pid] = proc_stat(pid)
        for task in (PROC / str(pid) / "task").iterdir():
            todo.extend(int(x) for x in (task / "children").read_text().split())
    return found


def pss(pid):
    for line in (PROC / str(pid) / "smaps_rollup").read_text().splitlines():
        if line.startswith("Pss:"):
            return int(line.split()[1])
    raise ValueError("missing Pss")


def snapshot(root):
    # Retry if a child exits or is reaped during sampling. Compare identity
    # and waited CPU counters to limit double-counting during that race.
    for _ in range(30):
        try:
            before = tree(root)
            memory = {pid: pss(pid) for pid in before}
            after = tree(root)
            identity = lambda t: {p: (s["start"], s["waited"]) for p, s in t.items()}
            if identity(before) != identity(after):
                continue
            return {
                "time_ns": time.monotonic_ns(),
                "cpu_ticks": sum(s["cpu"] + s["waited"] for s in after.values()),
                "pss_kib": sum(memory.values()),
                "gui_pss_kib": memory[root],
                "gui_rss_kib": after[root]["rss_pages"] * os.sysconf("SC_PAGE_SIZE") // 1024,
                "processes": len(after),
                "identities": [f"{p}:{s['start']}" for p, s in after.items()],
                "root_start": after[root]["start"],
            }
        except (OSError, ValueError, IndexError):
            time.sleep(0.02)
    raise SystemExit("Unable to sample stable same-UID process tree")


def counts(log):
    with log.open(errors="replace") as stream:
        lines = stream.read().splitlines()
    return {marker: lines.count(marker) for marker in MARKERS}


def measure(root, output, log, mode):
    duration = 120
    baseline = counts(log)
    first = snapshot(root)
    samples = [first]
    deadline = first["time_ns"] + duration * 1_000_000_000
    for second in range(1, duration + 1):
        due = first["time_ns"] + second * 1_000_000_000
        time.sleep(max(0, (due - time.monotonic_ns()) / 1e9))
        sample = snapshot(root)
        if sample["root_start"] != first["root_start"]:
            raise SystemExit("GUI identity changed")
        samples.append(sample)
    last = samples[-1]
    if last["time_ns"] < deadline:
        raise SystemExit("Idle measurement ended early")
    elapsed = (last["time_ns"] - first["time_ns"]) / 1e9
    cpu_seconds = (last["cpu_ticks"] - first["cpu_ticks"]) / HZ
    if cpu_seconds < 0:
        raise SystemExit("Non-monotonic CPU accounting")
    end = counts(log)
    delta = {marker: end[marker] - baseline[marker] for marker in MARKERS}
    memory = [sample["pss_kib"] for sample in samples]
    result = {
        "mode": mode,
        "elapsed_seconds": elapsed,
        "clock_ticks_per_second": HZ,
        "cpu_seconds_estimate": cpu_seconds,
        "cpu_percent_one_core_estimate": 100 * cpu_seconds / elapsed,
        "pss_kib_median": statistics.median(memory),
        "pss_kib_max_sampled": max(memory),
        "gui_pss_kib_median": statistics.median(s["gui_pss_kib"] for s in samples),
        "gui_rss_kib_median": statistics.median(s["gui_rss_kib"] for s in samples),
        "max_sampled_processes": max(s["processes"] for s in samples),
        "distinct_sampled_processes": len({p for s in samples for p in s["identities"]}),
        "marker_deltas": delta,
        "samples": samples,
    }
    output.write_text(json.dumps(result, indent=2) + "\n")
    output.chmod(0o644)
    if delta["LAB_STATUS: read-failed"] != 0:
        raise SystemExit("Idle run contained a failed status read")
    if delta["LAB_STATUS: automatic-read"] <= 0:
        raise SystemExit("No automatic read observed")
    if mode == "ipn" and (
        delta["IPN_DESKTOP: watch-ended"] < 1 or delta["IPN_DESKTOP: watch-ready"] < 1
    ):
        raise SystemExit("No IPN renewal observed during idle interval")
    if mode == "polling" and any(delta[m] for m in MARKERS[2:]):
        raise SystemExit("Polling run unexpectedly enabled IPN")
    print(f"BENCHMARK: {mode} idle sample complete")


if __name__ == "__main__":
    if len(sys.argv) != 5 or sys.argv[4] not in ("polling", "ipn"):
        raise SystemExit("invalid sampler arguments")
    measure(int(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4])
