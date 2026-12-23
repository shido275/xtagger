# XTagger agent notes

## The codephrase "giv it"

When the user's message contains the codephrase **"giv it"**, cut and publish the next XTagger release without asking which number comes next. The version ladder follows the author's Flowstate project.

1. Run `node scripts/set-version.js next`. This uses `scripts/next-version.js`: three single digits, the last goes up by one, carry into the minor at ten, carry into the major after 9.9.9 (1.9.0 -> 1.9.1, 1.9.9 -> 2.0.0). It writes the version into `client/package.json`, `crates/onetagger/Cargo.toml`, `crates/onetagger-cli/Cargo.toml`, `crates/onetagger-shared/Cargo.toml`, `Cargo.lock`, `assets/installer.nsi` and the iOS project defaults.
2. Add a `CHANGELOG.md` section for the new version (`# X.Y.Z`, then the date) that describes the changes since the last release. Rename the `# Unreleased` heading if it is still there.
3. Check that the release workflow (`.github/workflows/release.yml`) is still in place.
4. Commit the version bump and changelog with the message `Release X.Y.Z` (no `v` in the message).
5. Push `master`, tag `vX.Y.Z`, and push the tag. The tag push runs the Release workflow, which creates the GitHub release titled `vX.Y.Z` and attaches every asset. In the cloud workspace: push the branch with `cloud_git`, fast-forward `master` and create the tag `refs/tags/vX.Y.Z` at the release commit with the GitHub integration tools. Tag pushes made with the integration tools start the workflow; if they do not, dispatch `.github/workflows/release.yml` at the tag.
6. Watch the Release workflow to the end. Verify the release has all of these assets:
   - `XTagger-Setup-X.Y.Z.exe`
   - `XTagger-X.Y.Z-windows-x64-portable.exe`
   - `XTagger-X.Y.Z-windows-x64-cli.exe`
   - `XTagger-X.Y.Z-universal.dmg`
   - `XTagger-X.Y.Z-macos-universal-cli.zip`
   - `XTagger-X.Y.Z-linux-x86_64.tar.gz`
   - `XTagger-X.Y.Z-amd64.deb`
   - `XTagger-X.Y.Z-x86_64.rpm`
   - `XTagger-X.Y.Z-x86_64.AppImage`
   - `XTagger-X.Y.Z-x86_64.flatpak`
   - `XTagger-X.Y.Z.apk`
   - `XTagger-X.Y.Z.aab`
   - `XTagger-X.Y.Z-unsigned.ipa`
   - `SHA256SUMS.txt`
7. If a job fails, fix the cause, re-run the failed jobs (or the workflow at the tag) and check the assets again. Report the release link and the asset list in the final message.
   - Both macOS builds use `macos-26-intel`. The arm64 `macos-latest` pool was full in December 2026 and cancelled jobs that queued for 15 minutes (`The job was not acquired by Runner of type hosted even after multiple attempts`). If an Intel macOS job is ever cancelled the same way, that is GitHub capacity, not a code fault: re-run the failed jobs until a macOS runner is handed out (the DMG and IPA jobs run one after the other on purpose).

A manual run of the Release workflow (`workflow_dispatch`) builds all jobs and keeps them as run artifacts without publishing or creating a release. Use it to test pipeline changes.
