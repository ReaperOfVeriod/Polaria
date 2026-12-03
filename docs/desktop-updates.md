# Desktop releases and updates

Polaria uses Tauri's signed updater with GitHub Releases as its public feed.
The app checks the stable manifest URL on startup and the header button can
check again or install an available update:

`https://github.com/ReaperOfVeriod/Polaria/releases/download/manifest/latest.json`

The `manifest` release is a stable pointer. Versioned releases hold the
NSIS installer and AppImage with their Tauri signatures. The release workflow
builds Windows and Linux concurrently, fetches and verifies the pinned
Polaria-data release on each runner, then publishes the installers and updates
the manifest after both builds succeed.

## Signing

The updater public key is embedded in `desktop/src-tauri/tauri.conf.json`.
The matching private key is stored in the repository's GitHub Actions secret
`TAURI_SIGNING_PRIVATE_KEY`; builds use an empty key password. Never commit or
print the private key. The local backup is kept at
`~/.config/polaria/updater.key`.

## Releasing

1. Update the version in `desktop/src-tauri/tauri.conf.json` and
   `desktop/package.json`, then commit and push to `main`.
2. Push a matching `v<version>` tag, such as `v0.1.1`.
3. The workflow builds NSIS and AppImage in parallel, uploads the signed
   artifacts to that versioned release, and republishes `latest.json` on the
   stable `manifest` release.

Manual workflow runs build both installers but do not publish them. Only a
version tag publishes releases and updates.
