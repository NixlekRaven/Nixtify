# Nixtify

A native music desktop application built with Rust. The project is maintained independently
under the Nixtify name. Required third-party license and attribution notices must remain intact.

## Releases

Only make a release when the owner explicitly asks. Do not merge, publish, tag, or create a release
as an assumed next step.

When a release is explicitly approved:

1. Update the workspace version in `Cargo.toml` and regenerate `Cargo.lock` with Cargo.
2. Update `RELEASE_NOTES.md`; its first line must be `# Nixtify <version>`.
3. Keep installer and release asset names consistent with the Nixtify product name.
4. Run the Release workflow only from `main`, after the owner approves the release.
5. Verify the published assets and checksums before reporting completion.
