#!/bin/sh
# SPDX-License-Identifier: MPL-2.0
set -eu

if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    printf 'Usage: %s NEW_DIRECTORY [FOREPLAY_GIT_URL]\n' "$0" >&2
    exit 2
fi

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
destination=$1
origin=${2:-https://github.com/xirtus/Foreplay.git}
base=$(cat "$root/integration/foreplay-base.txt")

# A fresh checkout prevents replacing local engine changes.
mkdir -- "$destination"
git -C "$destination" init --quiet
git -C "$destination" fetch --quiet --depth=1 --no-tags "$origin" "$base"
git -C "$destination" checkout --quiet --detach FETCH_HEAD
test "$(git -C "$destination" rev-parse HEAD)" = "$base"
git -C "$destination" apply --index "$root/integration/foreplay.patch"
cp -R "$root/source/." "$destination/"
git -C "$destination" add -A
printf 'RockForge and CaveForge assembled in %s\n' "$destination"
