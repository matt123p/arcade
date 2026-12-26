# Desktop builds

[Desktop Build](../.github/workflows/desktop.yml) runs the Rust tests and uploads packages as GitHub Actions artifacts. Open **Actions → Desktop Build**, select a run and download the desired artifact from **Artifacts**.

| Event | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Push to `main` or manual run on `main` | Setup EXE for x64 and ARM64 | Debian package for amd64 and arm64 | Apple silicon app ZIP |
| Manual run on `main` with `snap_only` selected | Skipped | Snap for amd64 and arm64 | Skipped |
| Push or merge to `production`, or manual `release-preview` | Setup EXE for x64 and ARM64 | Debian package for amd64 and arm64 | Apple silicon app ZIP |
| Manual `stores` run | Microsoft Store MSIX for x64 and ARM64 | Snap for amd64 and arm64 | Signed Mac App Store PKG for Apple silicon |

## Publish a GitHub Release

1. On `main`, set the release version in [Cargo.toml](../Cargo.toml), refresh `Cargo.lock` and add a matching `## vX.Y.Z` section to [changelog.md](../changelog.md). Include player-facing changes, download guidance and known limitations. Use third-level headings inside the section.
2. To rehearse, select **Actions → Desktop Build → Run workflow** on `main`, choose `release-preview` and leave both checkboxes clear. Review the summary and the five desktop packages. This run creates no tag or release.
3. Merge into `production` when ready. Creating that branch from the prepared commit also triggers the first release. Every push to this branch starts the desktop workflow and the independent [Pages deployment](../.github/workflows/pages.yml). Pages can deploy even if a desktop build fails.

After all five packages pass, the workflow checks their filenames, hashes each download and publishes a GitHub Release tagged at the tested commit. The release body includes the matching changelog section and SHA-256 checksums. Only the final job has repository write permission, using the built-in GitHub token. No store credentials are needed.

If a build fails before tagging, rerun the failed jobs. If publication is interrupted, check GitHub for a draft or tag before retrying. The workflow refuses to reuse an existing version tag. For the next release, increase the version and add a new changelog entry.

To update only the website, select **Actions → Publish Tiny Arcade to GitHub Pages → Run workflow** and choose `main` or `production`.

## Versioning

Regular desktop builds on `main` share GitVersion’s `FullSemVer` across platforms. The launcher and standalone filenames show the full value. Windows and macOS fields that require numeric versions use the major, minor and patch components.

Production builds use `[package].version` in [Cargo.toml](../Cargo.toml). For a new release, update that value, refresh the Tiny Arcade entry in `Cargo.lock` with `cargo metadata --format-version 1`, and add [release notes](../changelog.md). Use the matching tag, such as `v1.0.0` for `1.0.0`. The production launcher shows the version with the `v` prefix.

Use the Debian build for Linux VR. The confined Snap targets desktop play. For local installation of a downloaded Snap, use `sudo snap install --dangerous ./filename.snap` only for a build you trust.

## Windows installer

Choose the build for your processor and run the file ending in `-setup.exe`. Setup installs Tiny Arcade for the current user in `%LOCALAPPDATA%\Programs\Tiny Arcade` and adds a Start menu shortcut. No administrator access is needed. Run a newer installer to update, or use **Settings → Apps → Installed apps** to uninstall. Your saves and high scores are kept. The installer is unsigned, so Windows may show a publisher warning.

Both the installer and the Store MSIX include the OpenXR loader and Visual C++ runtime.

The Windows jobs use NSIS 3 and test installation and removal silently on each runner. To build locally, install NSIS 3 and the Windows SDK, then run `cargo build --release --locked` followed by `.\packaging\windows.ps1 -Arch x64` in PowerShell. Use `arm64` on a native ARM64 build. Find the packages in `target\packages`.

## Publish to stores

Open **Actions → [Publish to Stores](../.github/workflows/publish-stores.yml) → Run workflow** on `main`. Choose one or more of **Snap Store**, **Microsoft Store** and **Mac App Store**. Leave the tag blank for the latest published GitHub Release or enter a tag such as `v1.0.0`. All checkboxes start unchecked.

Select **Build and verify only** to test the selected builds without submitting packages. Leave it unchecked to publish. Start a fresh run after a workflow fix because rerunning an old job uses the original workflow revision.

The workflow verifies the release is public, is not a prerelease, matches the Cargo version and belongs to the history of `production`. It builds the game from that exact tagged commit. The Snap summary and description come from the `main` commit used to start the run. Only a manual dispatch can publish to stores. Pushing a branch or publishing a GitHub Release cannot trigger store submissions.

Each store runs independently. Check each job before retrying and select only the stores still needed. A successful submission can still be waiting for certification or review. Set credentials under **Settings → Secrets and variables → Actions** for the stores you use.

### Snap Store publishing

From the repository root in WSL or Linux, run `bash packaging/setup-snap-login.sh`. Sign in to Ubuntu One when prompted. The helper requires Snapcraft and a signed-in GitHub CLI with access to repository secrets. It creates a one-year stable-channel login for `tiny-arcade`, checks it with `snapcraft whoami`, replaces `SNAPCRAFT_STORE_CREDENTIALS` in `matt123p/tiny-arcade` and removes the temporary file. Start a fresh publish run after changing the secret. Build-only runs skip authentication.

For manual setup, use a future expiry date and keep the export outside the repository. The secret must contain the complete file exactly as exported, without quotes, log messages or another layer of Base64 encoding.

```sh
snapcraft export-login --snaps=tiny-arcade --channels=stable \
  --acls=package_access,package_push,package_update,package_release \
  --expires=YYYY-MM-DD "$HOME/tiny-arcade-login"
```

The workflow uploads amd64 and arm64 sequentially to `stable`, then replaces the Store summary, description and icon with the packaged metadata. Upload the banner and screenshots separately. If a job stops partway through, check both architectures and the listing in the dashboard before retrying.

### Microsoft Store publishing

Complete the first submission in Partner Center and configure the Microsoft Store packaging settings below. Link a Microsoft Entra application with submission access to Partner Center. Add repository variable `MS_STORE_PRODUCT_ID` (the Store product ID, distinct from the package identity) and secrets `MS_TENANT_ID`, `MS_CLIENT_ID` and `MS_CLIENT_SECRET`.

The workflow updates the last published submission with both MSIX files and requests immediate public release after certification. It stops if a pending submission already exists. If an upload fails after a draft was created, inspect that draft before running again. See the [Partner Center submission API](https://learn.microsoft.com/en-us/windows/uwp/monetize/manage-app-submissions).

### Mac App Store publishing

Configure the Mac signing settings below and set `ASC_API_KEY_JSON` to a [fastlane App Store Connect API key JSON file](https://docs.fastlane.tools/app-store-connect-api/#using-fastlane-api-key-json-file) with `key_id`, `issuer_id` and the private `key` in PEM format. Use a team key with permission to submit the app for review. Keep this secret outside the repository.

Prepare the app record, listing, screenshots, release notes, privacy and compliance information in App Store Connect before running. The workflow uploads the signed Apple silicon PKG, submits it for review and requests automatic release on approval. It does not submit to TestFlight or replace screenshots.

## Build store packages without publishing

Configure **Settings → Secrets and variables → Actions** for the relevant stores. Select **Actions → Desktop Build → Run workflow**, choose `production` or `main`, select `stores` and leave both checkboxes clear. To build only Snaps, select `snap_only`. Store packages remain separate Actions artifacts and never appear on the GitHub Release.

Missing credentials fail the relevant packaging step. The workflow builds the packages for submission and leaves store uploads to the maintainer.

### Microsoft Store

Copy Tiny Arcade’s product identity from Partner Center into the following settings.

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `APPX_IDENTITY_NAME` | Package/Identity/Name |
| Variable | `APPX_PUBLISHER_DISPLAY_NAME` | Package/Properties/PublisherDisplayName |
| Secret | `APPX_PUBLISHER` | Complete Package/Identity/Publisher value, including the CN prefix |

For a local submission, put those three settings in `.env.local` in the repository root, one `NAME=value` per line. Git ignores this file. Environment variables take precedence. In PowerShell on x64, run the following commands.

```powershell
$env:TINYARCADE_PRODUCTION = '1'
cargo build --locked --release
if ($LASTEXITCODE -eq 0) { .\packaging\windows.ps1 -Store }
Remove-Item Env:TINYARCADE_PRODUCTION
```

Use both `-store.msix` files for the same submission. The packages are unsigned for Store ingestion. The MSIX version appends a reserved zero to the configured release version, so `1.0.0` becomes `1.0.0.0`. Increase the configured version before submitting an update.

#### Generate Microsoft Store artwork

The [licence and brand policy](../LICENSE) covers the generators and the [separate Store copyright notice](../packaging/COPYRIGHT.txt) covers the official media. Each generator copies the notice into its output folder and embeds copyright information in the exported files. Include `COPYRIGHT.txt` when archiving the assets. Upload only the requested media files to Partner Center.

Run `cargo run --locked --release --example store-art` from the repository root. The generator writes nine PNGs to `store/windows`. Re-running replaces the matching files. To try a design in a separate folder, append `-- target/art-preview`. On Windows you can also run `.\target\release\examples\store-art.exe target/art-preview` directly after building.

| Partner Center slot | PNG sizes in pixels |
| --- | --- |
| Windows and Xbox super hero art (title-free) | 3840 × 2160 or 1920 × 1080 |
| Poster art | 1440 × 2160 or 720 × 1080 |
| Box art | 2160 × 2160 or 1080 × 1080 |
| Store display images | 300 × 300, 150 × 150 and 71 × 71 |

Upload one resolution per cover slot and all three tiles. The poster uses the pixel dimensions listed by Partner Center despite its 9:16 label. Edit [the generator](../examples/store-art.rs) to change the background, sprites and layout. [The cabinet, palette and marquee](../src/brand.rs) are shared with the launcher. Rebuild after editing Rust code.

#### Generate Microsoft Store trailers

Run `.\packaging\generate-trailers.ps1` from PowerShell. This builds the Windows generator, restores the standard GUI game executable and exports both trailers to `target/packages/trailers`. Double-click `target/TinyARCADE-Trailers.exe` to repeat the export without recompiling. Keep it in this checkout so it can locate the music. Subsequent runs replace files with matching names.

The generator needs a graphics adapter and FFmpeg with libx264 and AAC. No headset or running VR session is needed. Set `FFMPEG` to the full encoder path, place a portable build under `target/ffmpeg/<version>/bin/ffmpeg.exe`, or put FFmpeg on PATH. For a single run you can pass `-FFmpegPath` to the script.

For a quick layout check, use `.\packaging\generate-trailers.ps1 -Proof`. This saves one frame per shot to `target/trailer-proof` without running FFmpeg. On Linux, use `cargo run --locked --release --features trailers -- --trailers` and optionally append `--proof`.

| Suggested Store title | Files | Duration | Local soundtrack |
| --- | --- | --- | --- |
| TinyARCADE – Ten games in action | `TinyARCADE-Gameplay.*` | 36 seconds | Darkness Road by MintoDog |
| TinyARCADE – Seated VR | `TinyARCADE-VR.*` | 40 seconds | Vintage Menu by iamoneabe |

For each [Partner Center trailer](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images#trailers), upload the MP4, its matching 1920 × 1080 PNG thumbnail and the English WebVTT closed captions. Both videos include on-screen text and stereo music. Both use excerpts with fades from the [credited CC0 recordings](../CREDITS.md).

Edit the shot lists, text, timing, music and camera moves in [src/trailers.rs](../src/trailers.rs), then rerun the script. The exporter advances [the launcher demos](../src/demo.rs) at 120 simulation steps per second and records 30 frames per second. VR uses the headset renderer with a scripted single-eye view. The Solitaire shot accelerates the weather cycle to show rain.

#### Test the MSIX locally

Use the same Partner Center values and production Cargo build as above. Set `TEST_APPX_THUMBPRINT` in `.env.local` to the thumbprint of a trusted test code-signing certificate in `Cert:\CurrentUser\My` with a private key and a subject matching `APPX_PUBLISHER`. TinyCAD's local test certificate works when both apps share the publisher.

Run `.\packaging\windows.ps1 -LocalMsix`. The script signs with the Windows certificate store and verifies the signature with the Windows SDK before copying the package to `target\packages`. Double-click the file ending in `-local.msix` to install. It shares the Store app's identity, so you may need to uninstall the test build before installing the Store release. Keep using the unsigned `-store.msix` files for Partner Center.

### Mac App Store

Use the registered Tiny Arcade bundle ID and a matching Mac App Store distribution profile. The installer and standalone app are signed separately.

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `MAS_APP_ID` | Registered bundle ID |
| Variable | `MAS_TEAM_ID` | Apple team ID |
| Secret | `MAS_PROVISIONING_PROFILE` | Base64-encoded distribution provisioning profile |
| Secret | `MAS_CSC_LINK` | Base64-encoded PKCS#12 export containing both the Apple Distribution and Mac Installer Distribution identities, including private keys |
| Secret | `MAS_CSC_KEY_PASSWORD` | Password for that export |

The release version comes from `Cargo.toml`. Store build numbers count minutes since 1 January 2025 UTC, shared across both workflows. Allow a minute between builds of the same version.

### Standalone Mac distribution

The standalone app is ad hoc signed by default. For a manual run on `main`, enable `notarize_mac` to sign the standalone app with Developer ID, submit it to Apple’s notary service and staple the ticket before archiving. Set the secrets `MAC_CSC_LINK` (Base64 PKCS#12 Developer ID Application export), `MAC_CSC_KEY_PASSWORD`, `APPLE_ID`, `APPLE_TEAM_ID` and `APPLE_APP_SPECIFIC_PASSWORD`.

### Snap Store

The Linux jobs build each Snap on a native Ubuntu 24.04 runner. Run **Desktop Build** on `main` or `production` with `snap_only` selected. Both Snaps use the numeric version from `Cargo.toml`. For example, tag `v1.0.0` produces `tiny-arcade_1.0.0_amd64.snap` and `tiny-arcade_1.0.0_arm64.snap`. Download `tinyarcade-linux-amd64` and `tinyarcade-linux-arm64` from the workflow artifacts.

The Snap Store name and launch command are both `tiny-arcade`. No Snap Store credentials are used during the build.

Download the separate `tiny-arcade-snap-media` artifact for the Store dashboard. Snapcraft uses the listing text and icon from the recipe. Upload `banner.png` and the five numbered screenshots separately. Both packages include the images and copyright notice in `usr/share/doc/tinyarcade/store`.

To prepare the images locally on Linux, use a Vulkan driver (Mesa software rendering works on headless runners) and run the following before packaging. Build the normal executable last to keep the capture tools out of the shipped app.

```sh
export TINYARCADE_PRODUCTION=1
cargo run --locked --release --example store-art -- --snap
cargo run --locked --release --features trailers -- --trailers --snap
cargo build --locked --release
bash packaging/linux.sh --snap
```

## Store media

Generated media stays in the ignored `store/` directory. Keep [the source notice](../packaging/COPYRIGHT.txt) with the generators. Each export includes a copy as `COPYRIGHT.txt`.

### Snap Store and Mac App Store

Run `.\packaging\generate-trailers.ps1 -Listings` on Windows with a graphics adapter and FFmpeg. On Linux run `cargo run --locked --release --example store-art -- --listings` followed by `TINYARCADE_PRODUCTION=1 cargo run --locked --release --features trailers -- --trailers --listings`. Both commands run from the repository root.

* `store/snap` contains a 512 × 512 icon, a 1920 × 640 banner and five 1500 × 1000 screenshots. For the [Snap Store listing](https://snapcraft.io/about/listing), host the MP4 on YouTube or Vimeo and add its URL.
* `store/mac` contains ten 2560 × 1600 [screenshots](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/) and a reference copy of the 1024 × 1024 icon. The Mac build supplies the application icon. Upload the MP4 as the [app preview](https://developer.apple.com/help/app-store-connect/reference/app-information/app-preview-specifications/).

Both sets use the same 30-second desktop gameplay cut with the local CC0 recording of Darkness Road. The preview PNG and English WebVTT are companion files. Only the numbered PNGs are screenshots.
