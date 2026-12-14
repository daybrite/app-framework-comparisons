"""Measure the source and optional arm64 release builds of these four samples."""

import argparse
import json
import plistlib
import re
import subprocess
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SAMPLES = json.loads((ROOT / "scripts/samples.json").read_text())


def sources(sample, variant):
    app = ROOT / sample / variant
    if variant == "Day":
        for directory in (app / "src", app / "SampleData/src"):
            for path in directory.rglob("*.rs"):
                if path.name != "tests.rs" and "tests" not in path.relative_to(app).parts:
                    yield path
    elif variant == "SwiftUI":
        for path in (app / sample).rglob("*.swift"):
            if "Preview Content" not in path.parts:
                yield path
        yield from app.glob("TutorialResources/*/Sources/**/*.swift")
    else:
        for path in app.glob("app/src/main/**/*.kt"):
            if path.name != "MultipreviewAnnotations.kt":
                yield path


def app_code(path):
    # These patterns target the declarations in this corpus. Fail if a new
    # test declaration or preview no longer matches, so we can review it.
    code = path.read_text()
    if path.suffix == ".rs":
        code = re.sub(r"(?ms)^#\[cfg\(test\)\]\nmod tests \{.*?^\}", "", code)
        code = code.replace("#[cfg(test)]\nmod tests;", "")
        code = re.sub(r"(?s)#\[cfg\(test\)\]\s+let \w+ = [^;]+;", "", code)
        forbidden = r"#\[cfg\(test\)\]|#\[test\]"
    elif path.suffix == ".swift":
        code = re.sub(r"(?ms)^#Preview[^\n]*\{.*?^\}", "", code)
        forbidden = r"^#Preview"
    else:
        # Preview functions, their annotations and the parameter provider
        # are top-level Kotlin declarations. Retain neighboring app functions.
        code = re.sub(
            r"(?ms)(?:^@\w+[^\n]*(?:\n[ \t]+[^\n]*|\n\)[^\n]*)*\n)*"
            r"^(?:private )?(?:fun|class) \w*Preview\w*\b[^{]*\{.*?^\}",
            "",
            code,
        )
        code = re.sub(
            r"(?m)^import (?:androidx\.compose\.ui\.tooling\.preview\.\w+"
            r"|com\.example\.jetnews\.utils\.CompletePreviews)$",
            "",
            code,
        )
        forbidden = r"^@(?:\w*Previews?|Preview)\b|^(?:private )?fun \w*Preview"
    if re.search(forbidden, code, re.M):
        raise ValueError(f"Check tests and previews in {path}")
    return code


def lines(sample, variant):
    with tempfile.TemporaryDirectory() as temp:
        for i, path in enumerate(sorted(sources(sample, variant))):
            (Path(temp) / f"{i}{path.suffix}").write_text(app_code(path))
        report = subprocess.check_output(
            ["cloc", "--json", "--quiet", "--skip-uniqueness", temp], text=True
        )
        return json.loads(report)["SUM"]["code"]


def apk(path):
    with zipfile.ZipFile(path) as package:
        libraries = [
            p for p in package.infolist()
            if p.filename.startswith("lib/") and p.filename.endswith(".so")
        ]
        abis = sorted({p.filename.split("/")[1] for p in libraries})
        if abis != ["arm64-v8a"]:
            raise ValueError(f"Unexpected ABI set {abis} in {path}")
        for lib in libraries:
            with package.open(lib) as stream:
                header = stream.read(20)
            # ELF64, little-endian, EM_AARCH64 (183).
            if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\xb7\x00":
                raise ValueError(f"Unexpected ELF architecture in {path}: {lib.filename}")
        return {
            "bytes": path.stat().st_size,
            "abis": abis,
            "jni_bytes": sum(p.file_size for p in libraries),
        }


def ios(path):
    # Compare uncompressed bundles for both frameworks, excluding the IPA
    # wrapper, Xcode's symbols and any support files outside the main .app.
    if path.is_dir():
        size = sum(p.stat().st_size for p in path.rglob("*") if p.is_file())
        info = plistlib.loads((path / "Info.plist").read_bytes())
        binary = (path / info["CFBundleExecutable"]).read_bytes()
    else:
        with zipfile.ZipFile(path) as package:
            (plist,) = [
                n for n in package.namelist()
                if re.fullmatch("Payload/[^/]+[.]app/Info[.]plist", n)
            ]
            prefix = plist.removesuffix("Info.plist")
            size = sum(p.file_size for p in package.infolist() if p.filename.startswith(prefix))
            info = plistlib.loads(package.read(plist))
            binary = package.read(prefix + info["CFBundleExecutable"])
    # A thin 64-bit Mach-O header followed by CPU_TYPE_ARM64.
    if info["DTPlatformName"] != "iphoneos" or binary[:8] != bytes.fromhex("cffaedfe0c000001"):
        raise ValueError(f"Expected thin arm64 iPhoneOS app at {path}")
    return dict(bytes=size, executable_bytes=len(binary))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--android", type=Path, help="root of Android release tree")
    parser.add_argument("--ios", type=Path, help="root of iOS release tree")
    args = parser.parse_args()
    result = {}
    for sample, config in SAMPLES.items():
        result[sample] = {}
        for variant in [config["reference"], "Day"]:
            entry = result[sample][variant] = {"lines": lines(sample, variant)}
            if args.android and variant != "SwiftUI":
                app = args.android / sample / variant
                if variant == "Day":
                    app /= "build/android"
                (package,) = app.glob("app/build/outputs/apk/release/*.apk")
                entry["android"] = apk(package)
            if args.ios and variant != "JetpackCompose":
                build = args.ios / sample / variant / "build"
                if variant == "Day":
                    (package,) = build.glob("day/dist/*.ipa")
                else:
                    package = build / "Build/Products/Release-iphoneos" / f"{sample}.app"
                entry["ios"] = ios(package)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
