#!/usr/bin/env bash
# Sets the package version from a release tag.
#
# The repository keeps a placeholder version (`0.0.0`). Release CI calls this
# with the pushed tag so release binaries report their actual version while
# ordinary CI builds remain `svg2font v0.0.0`.
#
# Usage: scripts/set-version.sh v1.2.3

set -euo pipefail

raw="${1:-}"
if [ -z "${raw}" ]; then
  echo "usage: $(basename "$0") <version|tag>" >&2
  exit 2
fi

version="${raw#v}"
if ! printf '%s' "${version}" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$'; then
  echo "error: '${raw}' is not a semver version (expected like v1.2.3)" >&2
  exit 2
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if command -v python3 >/dev/null 2>&1; then
  py=python3
elif command -v python >/dev/null 2>&1; then
  py=python
else
  echo "error: python is required to patch versions" >&2
  exit 1
fi

"${py}" - "${root}" "${version}" <<'PY'
import re
import sys

root, version = sys.argv[1], sys.argv[2]

cargo_path = f"{root}/Cargo.toml"
with open(cargo_path, encoding="utf-8") as handle:
    lines = handle.readlines()

in_package = False
patched_cargo = False
for index, line in enumerate(lines):
    stripped = line.strip()
    if stripped.startswith("[") and stripped.endswith("]"):
        in_package = stripped == "[package]"
        continue
    if in_package and re.match(r"^version\s*=", stripped):
        indent = line[: len(line) - len(line.lstrip())]
        newline = "\r\n" if line.endswith("\r\n") else "\n"
        lines[index] = f'{indent}version = "{version}"{newline}'
        patched_cargo = True
        break

if not patched_cargo:
    sys.exit("error: could not find version in [package] of Cargo.toml")

with open(cargo_path, "w", encoding="utf-8") as handle:
    handle.writelines(lines)

lock_path = f"{root}/Cargo.lock"
with open(lock_path, encoding="utf-8") as handle:
    lock = handle.read()

lock, count = re.subn(
    r'(?m)(\[\[package\]\]\r?\nname = "svg2font"\r?\nversion = ")[^"]+(")',
    rf'\g<1>{version}\g<2>',
    lock,
    count=1,
)
if count != 1:
    sys.exit("error: could not find svg2font package in Cargo.lock")

with open(lock_path, "w", encoding="utf-8") as handle:
    handle.write(lock)

print(f"set svg2font version to {version}")
PY
