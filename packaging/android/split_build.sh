#!/usr/bin/env bash
# Doge Client's APK as players get it: the game in libraries of its own, beside which native mods open, and the
# official mods, which are not in it: their repository, put or linked at official-mods/ (or DOGE_OFFICIAL_MODS).
#
#   packaging/android/split_build.sh WORK            # stages HEAD into WORK and builds everything
#   SKIP_GAME=1 packaging/android/split_build.sh WORK     # the APK again, for the game WORK already holds
#
# WORK is a folder of its own, kept between builds: Cargo builds again only what changed. It takes tens of GB.
#   WORK/game     the staged game (tools/prebuilt_game.py `stage`), where the catalog's mods build too
#   WORK/release  what the release `mods-<commit>` holds of the official mods, and official-mods.json
# The APK is WORK/game/target/android/doge-client-*.apk. Signing and DOGE_MSA_CLIENT_ID are as in build_apk.py.
set -euo pipefail
work=$(mkdir -p "$1" && cd "$1" && pwd)
source=$(cd "$(dirname "$0")/../.." && pwd)
game=$work/game
export DOGE_OFFICIAL_MODS=$(realpath "${DOGE_OFFICIAL_MODS:-$source/official-mods}")
build=$(git -C "$source" rev-parse HEAD)
[ -z "$(git -C "$source" status --porcelain)" ] || { echo "split_build: commit first: a build is named by its commit"; exit 1; }
# The build's name, which the game and every library of a mod carry: a mod opens in this very build alone.
export SUNRISE_GAME_BUILD_ID=$build SUNRISE_ANDROID_BUILD_COMMIT=$build

if [ -z "${SKIP_GAME:-}" ]; then
  mkdir -p "$game" "$work/staging"
  staged=$(cd "$source" && python3 tools/prebuilt_game.py stage "$work/staging" --widen | tail -1)
  rsync -a --checksum --delete --exclude target --exclude .unstaged --exclude .android-patch-home "$staged/" "$game/"
  # What a mixin's patch copies functions out of (tools/android_native_sdk.py).
  rm -rf "$game/.unstaged"
  mv "$work/staging/stage-in" "$game/.unstaged"
  (cd "$game" && python3 tools/android_native_sdk.py prepare)
fi

cd "$game"
export RUSTFLAGS="-C prefer-dynamic"
[ -n "${SKIP_GAME:-}" ] || python3 packaging/android/build_apk.py --profile fast --library-only
rm -rf "$work/packages" "$work/libraries" "$work/release"
python3 "$source/packaging/android/official_mods.py" pack "$work/packages" "$build"
python3 tools/android_native_sdk.py mods "$work/libraries" "$work"/packages/*.smod --profile fast --abi arm64-v8a
python3 packaging/android/official_mods.py list "$work/packages" "$work/libraries" arm64-v8a "$work/release"
OFFICIAL_MODS_JSON=$work/release/official-mods.json python3 packaging/android/build_apk.py --profile fast
