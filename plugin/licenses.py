"""Prints the licenses of everything in the plugin: pack.sh puts them into the archive.

Fails if a library has no license file, so that a new one cannot be forgotten.
"""

import json
import pathlib
import subprocess
import sys

FOLDER = pathlib.Path(__file__).parent
TARGET = "wasm32-wasip1"
# Their packages have no license file. The text is from their repository.
MISSING = {"lyon_geom": "licenses/lyon.txt", "lyon_path": "licenses/lyon.txt"}
# Many libraries offer more than one license. The plugin uses the first one here for which there is a file.
NAMES = ["license-mit", "license.mit", "license-zlib", "license-bsd", "license", "licence", "copying"]


def run(*command):
    return subprocess.run(command, cwd=FOLDER, check=True, capture_output=True, text=True).stdout


def license_file(folder):
    files = sorted(path for path in folder.iterdir() if path.is_file())
    for name in NAMES:
        for path in files:
            if path.name.lower().startswith(name):
                return path
    sys.exit(f"error: no license file in {folder}")


def main():
    # Only what is in the program: no tools for the build, and nothing for other systems.
    tree = run("cargo", "tree", "--locked", "-e", "normal,no-proc-macro", "--target", TARGET, "--prefix", "none", "-f", "{p}")
    used = {tuple(line.split()[:2]) for line in tree.splitlines() if line.strip()}
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", TARGET))
    texts = {}
    for package in metadata["packages"]:
        if package["source"] and (package["name"], "v" + package["version"]) in used:
            path = MISSING.get(package["name"])
            path = FOLDER / path if path else license_file(pathlib.Path(package["manifest_path"]).parent)
            text = path.read_text(encoding="utf-8").replace("\r\n", "\n").strip()
            texts.setdefault(text, []).append(f'{package["name"]} {package["version"]}')

    def part(title, text):
        print(f"{'=' * 80}\n{title}\n{'=' * 80}\n\n{text.strip()}\n")

    part("accent-paintr", (FOLDER / "../license.md").read_text(encoding="utf-8"))
    part("The font Instrument Sans", (FOLDER / "../examples/docs_text/OFL.txt").read_text(encoding="utf-8"))
    for text, names in sorted(texts.items(), key=lambda item: sorted(item[1])):
        if text.startswith("Mozilla Public License"):
            # This license asks for the place of the source. The plugin uses it without a change.
            links = [f"https://crates.io/crates/{name.replace(' ', '/')}" for name in sorted(names)]
            text = f"The source is at {', '.join(links)}\n\n{text}"
        part(", ".join(sorted(names)), text)


main()
