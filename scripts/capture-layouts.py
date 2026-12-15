#!/usr/bin/env python3
"""Capture paired startup screens on a dedicated, booted Simulator or emulator.

Build both variants with scripts/compare first. Each run uses a new output directory.
The devices must be disposable. Packages are installed, launched and left installed.
"""
import argparse
from pathlib import Path
import plistlib
import re
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
IOS = (
    "extra-small", "large", "extra-extra-extra-large", "accessibility-extra-large",
    "accessibility-extra-extra-extra-large",
)
ANDROID = (("0.85", 1), ("1.0", 1), ("1.3", 1), ("2.0", 1), ("1.0", .85), ("1.0", 1.2), ("1.3", 1.2))


def run(*args):
    return subprocess.check_output(args, timeout=120).decode().strip()


def iphone(serial, out, pause):
    sim = ("xcrun", "simctl")
    ui = (*sim, "ui", serial)
    initial = run(*ui, "content_size").lower()
    appearance = run(*ui, "appearance")
    if appearance not in ("light", "dark") or initial in ("unknown", "unsupported"):
        raise RuntimeError("Boot and unlock a dedicated iOS simulator first")
    apps = {}
    for sample in ("Landmarks", "Scrumdinger"):
        for variant in ("SwiftUI", "Day"):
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
        for size in IOS:
            run(*ui, "content_size", size)
            time.sleep(1)
            if run(*ui, "content_size").lower() != size:
                raise RuntimeError(size)
            for app, bundle in apps.items():
                path = out / f"{app}-{size}.png"
                run(*sim, "launch", "--terminate-running-process", serial, bundle)
                time.sleep(pause)
                run(*sim, "io", serial, "screenshot", path)
                run(*sim, "terminate", serial, bundle)
                print(path, flush=True)
    finally:
        run(*ui, "content_size", initial)
        run(*ui, "appearance", appearance)


def android(serial, out, pause):
    if not re.fullmatch(r"emulator-\d+", serial):
        raise ValueError("Use a dedicated Android emulator")
    adb = ("adb", "-s", serial)

    def shell(*cmd):
        return run(*adb, "shell", *cmd)

    def font():
        return shell("settings", "get", "system", "font_scale")

    def density():
        return re.findall(r"density: (\d+)", shell("wm", "density"))

    original = font()
    densities = density()
    baseline = int(densities[-1])
    apps = {}
    for sample in ("Reply", "Jetnews"):
        for variant in ("JetpackCompose", "Day"):
            build = ROOT / sample / variant
            apk = build / ("build/android" if variant == "Day" else "") / "app/build/outputs/apk/debug/app-debug.apk"
            run(*adb, "install", "-r", apk)
            package = ("dev.daybrite." if variant == "Day" else "com.example.") + sample.lower()
            apps[sample + "-" + variant] = shell("cmd", "package", "resolve-activity", "--brief", package).splitlines()[-1]
    try:
        for scale, multiplier in ANDROID:
            dpi = str(round(baseline * multiplier))
            shell("wm", "density", dpi)
            shell("settings", "put", "system", "font_scale", scale)
            time.sleep(2)
            if float(font()) != float(scale) or density()[-1] != dpi:
                raise RuntimeError((scale, dpi))
            for app, component in apps.items():
                path = out / f"{app}-{scale}-{dpi}.png"
                if "Status: ok" not in shell("am", "start", "-W", "-S", "-n", component):
                    raise RuntimeError(component)
                time.sleep(pause)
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
    parser.add_argument("--pause", type=float, default=3, help="seconds to settle after each launch")
    args = parser.parse_args()
    args.output.mkdir(parents=True)
    (iphone if args.platform == "ios" else android)(args.device, args.output, args.pause)

