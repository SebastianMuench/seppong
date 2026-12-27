# Desktop releases

The Desktop release workflow packages Linux x64, Linux ARMv7, Windows x64, Intel macOS and Apple Silicon macOS. Each archive contains the executable and game assets.

The release matrix and packager share `scripts/desktop-targets.json`. When adding a platform, also specify its expected executable format in `scripts/verify-desktop.py`. CI tests the Linux x64 package. Every release mode verifies the complete archive set, executable formats, Unix permissions, README and tracked assets. Draft and publish compare the downloaded files with the verified checksums before creating a release.

For 32-bit Raspberry Pi OS (Bookworm or newer) on a Pi 2 or later or a Zero 2 W, choose `Seppong-<tag>-linux-armv7.tar.gz`. The original Pi and Zero models use ARMv6 and cannot run this build.

1. Create a release branch from an up-to-date `master`. Set `package.version` in `Cargo.toml` to a new `MAJOR.MINOR.PATCH` version. While the game is at `0.x`, use a patch increment for fixes and a minor increment for new features. Run `cargo check` to update `Cargo.lock` and commit both files.
2. Open a pull request into `master`, wait for CI and merge it after review. Use a clear PR title because GitHub includes merged pull requests in its generated release notes.
3. Open **Actions → Desktop release → Run workflow**, select `master` and choose **draft**. The workflow runs CI, builds the desktop archives and creates a draft GitHub release. The version determines the tag and archive names, for example `0.2.0` becomes `v0.2.0`. The tag and release must not already exist.
4. Open the draft in **Releases**, check the notes and all desktop archives, edit the notes as needed, and publish the existing draft. Do not rerun the workflow to publish that draft because it rejects an existing tag or release.

The **artifacts** mode builds downloadable workflow artifacts without creating a release and can run from a branch. **publish** creates a public release after checks pass. Draft and publish require `master`.

GitHub's generated notes describe merged pull requests and can be categorized by PR labels. Review them for direct commits or other changes that may need a manual entry. The workflow does not currently generate notes from conventional commit types.
