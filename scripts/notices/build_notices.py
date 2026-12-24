#!/usr/bin/env python3
"""Rebuilds apps/desktop/src-tauri/resources/third-party-notices.zip.

Run after changing dependencies, with `npm ci` done and `cargo` on PATH:

    python scripts/notices/build_notices.py

It collects the licence files of every package in Cargo.lock and of every
installed npm package, plus the source of MPL-covered crates. Crates that were
published without a licence file use the copy from their repository in texts/.
"""
import csv
import hashlib
import io
import json
import re
import subprocess
import sys
import zipfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
DESKTOP = ROOT / "apps" / "desktop"
OUTPUT = DESKTOP / "src-tauri" / "resources" / "third-party-notices.zip"
LICENCE_FILE = re.compile(r"(licen[cs]e|copying|notices?|unlicense|copyright|authors)", re.I)

MPL_INTRO = """MPL dependency source availability

These upstream source archives are provided under MPL-2.0 with their original
notices. NekuLoader uses them unmodified. The licence text is in
dependency-license-texts/cargo-cssparser-*/LICENSE.
"""

# Crates without a licence file -> folder in texts/. A trailing * is a prefix.
UPSTREAM = {
    "alloc-stdlib": "rust-alloc-no-stdlib",
    "block2": "objc2",
    "clipboard-win": "clipboard-win",
    "dispatch2": "objc2",
    "dlopen2*": "dlopen2",
    "jni-sys-macros": "jni-sys",
    "jni*": "jni-rs",
    "libappindicator-sys": "libappindicator-rs",
    "lofty*": "lofty-rs",
    "mac-notification-sys": "mac-notification-sys",
    "ndk*": "ndk",
    "objc2*": "objc2",
    "ogg_pager": "lofty-rs",
    "r-efi": "r-efi",
    "rsqlite-vfs": "sqlite-wasm-rs",
    "rustls-platform-verifier-android": "rustls-platform-verifier",
    "tauri-plugin": "tauri",
    "unic-*": "rust-unic",
    "webview2-com*": "webview2-rs",
    "winapi-*": "winapi-rs",
}


BUNDLED = (
    ("rust-standard-library", "1.95.0", "MIT OR Apache-2.0"),
    ("webview2-loader", "1.0.3650.58", "BSD-3-Clause"),
    ("nsis", "3.11", "Zlib"),
)


def upstream(name: str) -> Path | None:
    for pattern, folder in UPSTREAM.items():
        if name == pattern or (pattern.endswith("*") and name.startswith(pattern[:-1])):
            return HERE / "texts" / folder
    return None


def licence_files(folder: Path) -> list[Path]:
    return sorted(
        path
        for path in folder.iterdir()
        if path.is_file() and LICENCE_FILE.match(path.name) and path.suffix not in {".rs", ".js", ".ts"}
    )


def cargo_packages():
    metadata = json.loads(
        subprocess.run(
            ["cargo", "metadata", "--locked", "--format-version", "1"],
            cwd=DESKTOP / "src-tauri",
            check=True,
            capture_output=True,
        ).stdout
    )
    for package in metadata["packages"]:
        if package["source"]:
            yield package["name"], package["version"], package["license"] or "", Path(package["manifest_path"]).parent


def npm_packages():
    lock = json.loads((DESKTOP / "package-lock.json").read_text(encoding="utf-8"))
    for path, entry in lock["packages"].items():
        folder = DESKTOP / path
        if path and (folder / "package.json").is_file():
            yield path.rpartition("node_modules/")[2], entry["version"], entry.get("license", ""), folder


def main() -> None:
    files: dict[str, bytes] = {}
    inventory = []
    sources = [MPL_INTRO]
    missing = []
    for ecosystem, packages in (("cargo", cargo_packages()), ("npm", npm_packages())):
        for name, version, licence, folder in packages:
            texts = licence_files(folder)
            if not texts and ecosystem == "cargo":
                extra = upstream(name)
                texts = licence_files(extra) if extra else []
            covered = "MPL-2.0" in licence
            if not texts and not covered:
                missing.append(f"{ecosystem} {name} {version} ({licence})")
            label = f"{ecosystem}-{name.replace('/', '_')}-{version}"
            for text in texts:
                files[f"dependency-license-texts/{label}/{text.name}"] = text.read_bytes()
            inventory.append((ecosystem, name, version, licence, len(texts)))
            if covered:
                registry = folder.parent
                archive = registry.parent.parent / "cache" / registry.name / f"{folder.name}.crate"
                files[f"mpl-source-archives/{archive.name}"] = archive.read_bytes()
                sources.append(
                    f"{name} {version}\n"
                    f"Source: mpl-source-archives/{archive.name}\n"
                    f"Upstream: https://crates.io/api/v1/crates/{name}/{version}/download\n"
                    f"SHA-256: {hashlib.sha256(archive.read_bytes()).hexdigest()}\n"
                )

    # Parts of the shipped programs that no package manager lists.
    for name, version, licence in BUNDLED:
        texts = sorted(path for path in (HERE / "texts" / name).iterdir() if path.is_file())
        for text in texts:
            files[f"dependency-license-texts/bundled-{name}-{version}/{text.name}"] = text.read_bytes()
        inventory.append(("bundled", name, version, licence, len(texts)))

    table = io.StringIO()
    writer = csv.writer(table, lineterminator="\n")
    writer.writerow(("ecosystem", "package", "version", "license", "license_files"))
    writer.writerows(sorted(set(inventory)))
    files["DEPENDENCY-LICENSE-INVENTORY.csv"] = table.getvalue().encode()
    files["MPL-SOURCE-AVAILABILITY.txt"] = "\n".join(sources).encode()
    for name in ("DEPENDENCY-NOTICE-README.txt", "COPYLEFT-REVIEW.md"):
        files[name] = (HERE / name).read_bytes()
    files["THIRD_PARTY_NOTICES.md"] = (ROOT / "THIRD_PARTY_NOTICES.md").read_bytes()

    with zipfile.ZipFile(OUTPUT, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in sorted(files):
            # A fixed date keeps the archive identical for identical inputs.
            info = zipfile.ZipInfo(name, (2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(info, files[name])
    print(f"{len(inventory)} packages, {len(files)} files, {OUTPUT.stat().st_size} bytes")
    if missing:
        print("No licence text found for:", *sorted(set(missing)), sep="\n  ", file=sys.stderr)


if __name__ == "__main__":
    main()
