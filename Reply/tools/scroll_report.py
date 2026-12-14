"""Extract one row per Reply trial from gfxinfo and Perfetto (Python 3.10+)."""

import argparse
import csv
from pathlib import Path
import re
import subprocess
import sys


def summarize(trace: Path, processor: str) -> dict:
    data = trace.with_suffix(".frames").read_text()

    def metric(key: str) -> int:
        # Some versions of gfxinfo repeat the stats after the histogram.
        match = re.search(rf"^{re.escape(key)}: (\d+)", data, re.MULTILINE)
        if not match:
            raise ValueError(f"Missing {key} in {trace.stem}")
        return int(match[1])

    frames = metric("Total frames rendered")
    jank = metric("Janky frames")
    if not frames:
        raise ValueError(f"No frames recorded for {trace.stem}")

    sql = Path(__file__).with_name("scroll.sql")
    output = subprocess.check_output(
        [processor, "query", "--format", "csv", "-f", str(sql), str(trace)], text=True
    )
    record = next(csv.DictReader(output.splitlines()))
    if not int(record["draws"]):
        raise ValueError(f"No Reply render slices in {trace.name}")
    return {
        "app": trace.stem.split("-")[0],
        "frames": frames,
        "janky": jank,
        "jank_pct": round(100 * jank / frames, 2),
        "p50_ms": metric("50th percentile"),
        "p95_ms": metric("95th percentile"),
        "p99_ms": metric("99th percentile"),
        "main_cpu_ms_per_frame": round(float(record["main_cpu_ms"]) / frames, 3),
        "render_cpu_ms_per_frame": round(float(record["render_cpu_ms"]) / frames, 3),
        **{key: float(value) if value != "[NULL]" else "" for key, value in record.items()},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folders", nargs="+", type=Path)
    parser.add_argument("--processor", default="trace_processor")
    args = parser.parse_args()
    traces = sorted(
        (path for folder in args.folders for path in folder.glob("*.perfetto-trace")),
        key=lambda path: int(path.stem.rsplit("-", 1)[1]),
    )
    if not traces:
        parser.error("No traces found")
    for index, path in enumerate(traces, 1):
        row = {"trial": index, **summarize(path, args.processor)}
        if index == 1:
            writer = csv.DictWriter(sys.stdout, fieldnames=list(row), lineterminator="\n")
            writer.writeheader()
        writer.writerow(row)


if __name__ == "__main__":
    main()
