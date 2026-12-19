#!/usr/bin/env python3
"""Capture paired startup or live layout screens on a dedicated, booted Simulator or emulator.

Build the selected variants with scripts/compare first. Each run uses a new output directory.
The devices must be disposable. Packages are installed, launched and left installed.
"""
import argparse
from pathlib import Path
import plistlib
import re
import subprocess
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
IOS = (
    "extra-small", "large", "extra-extra-extra-large", "accessibility-extra-large",
    "accessibility-extra-extra-extra-large",
)
ANDROID = (("0.85", 1), ("1.0", 1), ("1.3", 1), ("2.0", 1), ("1.0", .85), ("1.0", 1.2), ("1.3", 1.2))


def run(*args):
    return subprocess.check_output(args, timeout=120).decode().strip()


def sequences(apps, settings, live):
    """Each live run starts and ends at the default, with no intervening launch."""
    if live:
        for app in apps.items():
            for index, value in enumerate(settings):
                yield value, [app], index == 0, index == len(settings) - 1
    else:
        for value in settings:
            yield value, apps.items(), True, True


def iphone(serial, out, pause, live, day_only):
    sim = ("xcrun", "simctl")
    ui = (*sim, "ui", serial)
    initial = run(*ui, "content_size").lower()
    appearance = run(*ui, "appearance")
    if appearance not in ("light", "dark") or initial in ("unknown", "unsupported"):
        raise RuntimeError("Boot and unlock a dedicated iOS simulator first")
    apps = {}
    for sample in ("Landmarks", "Scrumdinger"):
        for variant in (("Day",) if day_only else ("SwiftUI", "Day")):
            build = ROOT / sample / variant / "build"
            if variant == "Day":
                product = max(build.glob("day/day-src/*/ios-uikit/Debug-iphonesimulator/*.app"),
                              key=lambda path: path.stat().st_mtime)
            else:
                product = build / f"reference/Build/Products/Debug-iphonesimulator/{sample}.app"
            bundle = plistlib.loads((product / "Info.plist").read_bytes())["CFBundleIdentifier"]
            run(*sim, "install", serial, product)
            apps[sample + "-" + variant] = bundle
    try:
        run(*ui, "appearance", "light")
        settings = ("large", *IOS, "large") if live else IOS
        for size, batch, launch, last in sequences(apps, settings, live):
            run(*ui, "content_size", size)
            time.sleep(1)
            if run(*ui, "content_size").lower() != size:
                raise RuntimeError(size)
            for app, bundle in batch:
                suffix = "-start" if live and launch else "-return" if live and last else ""
                path = out / f"{app}-{size}{suffix}.png"
                if launch:
                    result = run(*sim, "launch", "--terminate-running-process", serial, bundle)
                    pid = result.split()[-1]
                time.sleep(pause)
                if live:
                    processes = run(*sim, "spawn", serial, "launchctl", "list")
                    if not any(bundle in line and line.split()[0] == pid for line in processes.splitlines()):
                        raise RuntimeError(f"{bundle} process {pid} disappeared")
                run(*sim, "io", serial, "screenshot", path)
                if last:
                    run(*sim, "terminate", serial, bundle)
                print(path, flush=True)
    finally:
        run(*ui, "content_size", initial)
        run(*ui, "appearance", appearance)


def android(serial, out, pause, live, day_only):
    if not re.fullmatch(r"emulator-\d+", serial):
        raise ValueError("Use a dedicated Android emulator")
    adb = ("adb", "-s", serial)

    def shell(*cmd):
        return run(*adb, "shell", *cmd)

    def font():
        return shell("settings", "get", "system", "font_scale")

    def density():
        return re.findall(r"density: (\d+)", shell("wm", "density"))

    def wait_for_content(app):
        # The launcher can report success while the first list is still empty.
        # These English strings come from the sample data in both implementations.
        expected = "Package shipped" if app.startswith("Reply-") else "Redesigning"
        path = f"/sdcard/layout-{uuid.uuid4().hex}.xml"
        try:
            for _ in range(8):
                if "dumped to" in shell("uiautomator", "dump", path):
                    if expected in shell("cat", path):
                        return
                time.sleep(0.5)
            raise RuntimeError(f"{app} never showed {expected!r}")
        finally:
            shell("rm", "-f", path)

    original = font()
    densities = density()
    baseline = int(densities[-1])
    apps = {}
    for sample in ("Reply", "Jetnews"):
        for variant in (("Day",) if day_only else ("JetpackCompose", "Day")):
            build = ROOT / sample / variant
            apk = build / ("build/android" if variant == "Day" else "") / "app/build/outputs/apk/debug/app-debug.apk"
            run(*adb, "install", "-r", apk)
            package = ("dev.daybrite." if variant == "Day" else "com.example.") + sample.lower()
            apps[sample + "-" + variant] = shell("cmd", "package", "resolve-activity", "--brief", package).splitlines()[-1]
    try:
        default = ("1.0", 1)
        settings = (default, *ANDROID, default) if live else ANDROID
        for (scale, multiplier), batch, launch, last in sequences(apps, settings, live):
            dpi = str(round(baseline * multiplier))
            shell("wm", "density", dpi)
            shell("settings", "put", "system", "font_scale", scale)
            time.sleep(2)
            if float(font()) != float(scale) or density()[-1] != dpi:
                raise RuntimeError((scale, dpi))
            for app, component in batch:
                suffix = "-start" if live and launch else "-return" if live and last else ""
                path = out / f"{app}-{scale}-{dpi}{suffix}.png"
                package = component.split("/")[0]
                if launch:
                    if "Status: ok" not in shell("am", "start", "-W", "-S", "-n", component):
                        raise RuntimeError(component)
                    pid = shell("pidof", package)
                time.sleep(pause)
                if live and launch:
                    wait_for_content(app)
                if not pid or shell("pidof", package) != pid:
                    raise RuntimeError(f"{package} process {pid} disappeared")
                focus = shell("dumpsys", "window")
                if not any("mCurrentFocus" in line and component.split("/")[0] in line for line in focus.splitlines()):
                    raise RuntimeError(f"Unexpected foreground window for {component}")
                image = subprocess.check_output([*adb, "exec-out", "screencap", "-p"], timeout=45)
                if not image.startswith(b"\x89PNG") or b"IEND" not in image[-12:]:
                    raise RuntimeError("Incomplete screenshot")
                path.write_bytes(image)
                print(path, flush=True)
    finally:
        if original == "null":
            shell("settings", "delete", "system", "font_scale")
        else:
            shell("settings", "put", "system", "font_scale", original)
        shell("wm", "density", densities[-1] if len(densities) > 1 else "reset")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("platform", choices=["ios", "android"])
    parser.add_argument("device", help="Simulator UDID or emulator serial")
    parser.add_argument("output", type=Path)
    parser.add_argument("--day-only", action="store_true",
                        help="capture only Day for regression checks against an earlier build")
    parser.add_argument("--live", action="store_true",
                        help="change settings while each app runs, then return to default")
    parser.add_argument("--pause", type=float, default=3, help="seconds to settle after each launch")
    args = parser.parse_args()
    args.output.mkdir(parents=True)
    (iphone if args.platform == "ios" else android)(args.device, args.output, args.pause, args.live, args.day_only)

