"""Writes the update manifest for a folder of signed packages.

Usage: latest_json.py <packages folder> <version> <download URL of the release>
"""

import json
import sys
from datetime import datetime, timezone
from pathlib import Path

# Versions up to 0.6.0 look for the names ending in a package type first, then for the plain ones, and
# ignore `format`. Later versions refuse the whole manifest if an entry is missing it.
#
# Windows only has the plain name, so copies installed from the MSI update with the setup executable
# too. It replaces them and keeps their folder.
PACKAGES = [
    ("*-setup.exe", "nsis", ["windows-x86_64"]),
    ("*_aarch64-apple-darwin.app.tar.gz", "app", ["darwin-aarch64", "darwin-aarch64-app"]),
    ("*_x86_64-apple-darwin.app.tar.gz", "app", ["darwin-x86_64", "darwin-x86_64-app"]),
    ("*.AppImage", "appimage", ["linux-x86_64", "linux-x86_64-appimage"]),
]


def main():
    folder, version, base_url = Path(sys.argv[1]), sys.argv[2], sys.argv[3]

    platforms = {}
    for pattern, package_format, keys in PACKAGES:
        matches = list(folder.glob(pattern))
        if len(matches) != 1:
            sys.exit(f"Expected one package matching {pattern}, found {len(matches)}")

        package = matches[0]
        signature = package.with_name(f"{package.name}.sig").read_text().strip()
        for key in keys:
            platforms[key] = {
                "url": f"{base_url}/{package.name}",
                "signature": signature,
                "format": package_format,
            }

    manifest = {
        "version": version,
        "pub_date": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": platforms,
    }
    (folder / "latest.json").write_text(json.dumps(manifest, indent=4) + "\n")


if __name__ == "__main__":
    main()
