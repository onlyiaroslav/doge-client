#!/usr/bin/env python3
"""Doge Client's official mods, which are no part of the game: their packages, and the list of them the app carries.
Their source is in a repository of its own, put or linked at `official-mods/` (or named by DOGE_OFFICIAL_MODS).

    python3 packaging/android/official_mods.py pack OUT BUILD    # OUT/<id>.smod, for the game build BUILD (a commit)
    python3 packaging/android/official_mods.py list PACKAGES LIBRARIES ABI RESULT

`pack` first, then the libraries with tools/android_native_sdk.py `mods LIBRARIES PACKAGES/*.smod`, then `list`,
which leaves in RESULT what a release of the build (`mods-<BUILD>`) holds of them: each package, each library under
its store name (`<job>.so`), and `official-mods.json`, which build_apk.py puts in the APK (OFFICIAL_MODS_JSON). The app
takes no file whose SHA-256 is not in it (crates/sunrise-client/src/doge_mods.rs).
"""
import hashlib
import json
import os
import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
MODS = Path(os.environ.get("DOGE_OFFICIAL_MODS") or ROOT / "official-mods")
NO_BUILD = "0" * 40


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def pack(out, build):
    """Each mod's folder as a package: the same source and build make the same bytes."""
    if len(build) != 40 or set(build) - set("0123456789abcdef"):
        sys.exit(f"official_mods: not a full commit: {build}")
    out.mkdir(parents=True, exist_ok=True)
    for folder in sorted(p for p in MODS.iterdir() if (p / "sunrise-mod.toml").is_file()):
        with zipfile.ZipFile(out / f"{folder.name}.smod", "w", zipfile.ZIP_DEFLATED) as package:
            names = ["sunrise-mod.toml", "Cargo.toml",
                     *sorted(p.relative_to(folder).as_posix() for p in (folder / "src").rglob("*") if p.is_file())]
            for name in names:
                data = (folder / name).read_bytes()
                if name == "sunrise-mod.toml":
                    if data.count(NO_BUILD.encode()) != 1:
                        sys.exit(f"official_mods: {folder.name}'s manifest pins a build already")
                    data = data.replace(NO_BUILD.encode(), build.encode())
                info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                package.writestr(info, data)
        print(f"official_mods: {folder.name}.smod")


def listed(packages, libraries, abi, result):
    result.mkdir(parents=True, exist_ok=True)
    rows = []
    for built in json.loads((libraries / "native-mods.json").read_text())["libraries"]:
        mod_id, package = built["mod"], packages / f"{built['mod']}.smod"
        source, version = sha256(package), built["identity"].split(" ")[2]
        library = libraries / built["file"]
        if sha256(library) != built["sha256"]:
            sys.exit(f"official_mods: {library} is not the library its record names")
        job = f"{source[:32]}.{abi}"
        shutil.copyfile(package, result / package.name)
        shutil.copyfile(library, result / f"{job}.so")
        rows.append({
            "id": mod_id, "version": version, **json.loads((MODS / mod_id / "launcher.json").read_text()),
            "package": {"sha256": source, "size": package.stat().st_size},
            "library": {"id": mod_id, "version": version, "source": source, "abi": abi, "job": job,
                        "file": f"{job}.so", "library": built["file"], "sha256": built["sha256"],
                        "size": library.stat().st_size, "identity": built["identity"]},
        })
    rows.sort(key=lambda row: row["id"])
    (result / "official-mods.json").write_text(json.dumps(rows, indent=1) + "\n")
    print(f"official_mods: {', '.join(row['id'] for row in rows)} in {result}")


def main():
    if len(sys.argv) == 4 and sys.argv[1] == "pack":
        pack(Path(sys.argv[2]), sys.argv[3])
    elif len(sys.argv) == 6 and sys.argv[1] == "list":
        listed(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4], Path(sys.argv[5]))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
