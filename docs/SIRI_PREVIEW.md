# Scheduled post count in Siri

The opt-in arm64 Debug build uses a separate identifier, database and
Keychain namespace. Count Scheduled Posts requires local authentication and
reads only a count with the dashboard's scheduled filter. A missing or busy
database reports unavailable. Deleted posts do not count. No publishing
commands, credentials, account names, post text or media enter the result.

Ask “How many of this weekend’s posts have problems in Social?” or
“Check today’s posts in Social.” Both count scheduled posts failing the
existing local publishing validator. Saturday and Sunday use the configured
Social timezone. On Sunday this includes Saturday. These checks read a
single local snapshot. They never publish, reschedule or contact a provider.
A busy or incomplete schedule, over 5,000 scheduled records or over 250
posts in the selected period returns unavailable. An error-free local
check cannot establish whether a provider will accept a post.

On Apple silicon with Xcode 27.3, prepare the normal desktop frontend,
model assets and native sidecars. Set `PLATFORM` to a local Dust Wave Platform
checkout containing the Mac intent tools and run the following.

```sh
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib --features siri-preview siri_count
./scripts/siri-preview.sh
```

The script builds an unsigned local preview with the existing macOS 11
arm64 executable minimum. The App Intents framework loads conditionally.
All three tools require macOS 27.3. Use the existing sidecar signing order
and Platform's Mac development checks before live tests. Compare counts
with a synthetic dashboard. Verify missing data, contention, deletions,
and repeat calls. Keep the preview out of releases. Removing the preview
build leaves the standard app and its data untouched.
