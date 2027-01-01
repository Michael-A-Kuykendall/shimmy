#!/usr/bin/env bash
# Check every version need, including weak imports that can still block startup.
set -euo pipefail
export LC_ALL=C
binary=${1:?expected a Linux release binary}
versions=$(objdump -T "$binary" | awk '/\*UND\*/' |
  grep -oE 'GLIBC_[0-9]+(\.[0-9]+)+' | sort -Vu) || {
  echo "Cannot determine required GLIBC versions for $binary" >&2
  exit 1
}
maximum=$(tail -n 1 <<< "$versions")
echo "$binary requires at most $maximum (ceiling GLIBC_2.36)"
if [[ $(printf '%s\n' "$maximum" GLIBC_2.36 | sort -V | tail -n 1) != GLIBC_2.36 ]]; then
  echo "GLIBC ceiling exceeded" >&2
  exit 1
fi
