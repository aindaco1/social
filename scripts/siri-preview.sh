#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
platform="${PLATFORM:-$PWD/shared/dust-wave-platform}"
stage="$(node "$platform/scripts/build-mac-intent-object.mjs" SocialSchedule 11.0 \
    src-tauri/siri/ScheduledPostsIntent.swift src-tauri/siri/Host.h ScheduledPostCountIntent WeekendPostReviewIntent TodayPostReviewIntent)"
echo "Siri development stage $stage"
export CARGO_TARGET_DIR="${SIRI_PREVIEW_CACHE:-$stage/cargo}"
export MACOSX_DEPLOYMENT_TARGET=11.0
export TAURI_CONFIG='{"productName":"SocialPilot","identifier":"com.dustwave.social.siripilot","bundle":{"externalBin":["binaries/social-litert","binaries/ffmpeg","binaries/ffprobe"]}}'
cargo rustc --locked --manifest-path src-tauri/Cargo.toml --bin dust-wave-social \
    --features tauri/custom-protocol,siri-preview -- \
    -C "link-arg=$stage/Intents.o" -L "native=$(cat "$stage/swift-library-path.txt")" \
    -L native=/usr/lib/swift -C link-arg=-Wl,-rpath,/usr/lib/swift
./node_modules/.bin/tauri bundle --debug --bundles app --no-sign --config "$TAURI_CONFIG"
app="$CARGO_TARGET_DIR/debug/bundle/macos/SocialPilot.app"
ditto --norsrc --noextattr "$stage/Metadata.appintents" "$app/Contents/Resources/Metadata.appintents"
node "$platform/scripts/check-siri-preview.mjs" --new "$app" 11.0 ScheduledPostCountIntent WeekendPostReviewIntent TodayPostReviewIntent
echo "$app"
