# Releasing

Only the holder of Coldplate's release key can release the collector. The
[contract](contract.md) fixes the tag, the file names and the signature.

1. Finish the texts: `tools/extract-texts.py --sync`, then translate what is
   new or marked `fuzzy`.
2. If Coldplate's shared crates changed, [move the pin](../CONTRIBUTING.md#what-comes-from-coldplate).
3. Add the options of every Coldplate released since to
   [the contract test](../tests/contract.rs).
4. Set `version` in `Cargo.toml`. Run `tools/dev cargo update --workspace --offline`
   and `tools/third-party-notices.sh`.
5. Update `CHANGELOG.md` in [Common Changelog](https://common-changelog.org)
   form, with the day of the release.
6. Run `tools/check.sh`.
7. Build in a clean worktree at the release commit on `main`, with an empty
   `dist/`:

   ```sh
   packaging/linux/build.sh
   packaging/windows/build.sh
   ```

8. Compare both `--demo --cli` reports with their output in a pipe. Walk
   through the whole run in both windows with `--demo`, up to the made-up
   pull request.
9. Run `tools/sign-release.sh`.
10. Tag that commit and create the release. Published tags cannot move or be
    deleted. Rename no file by hand.

    ```sh
    git tag -a vVERSION -m "Coldplate Collector VERSION" && git push origin vVERSION
    gh release create vVERSION --verify-tag --title "Coldplate Collector VERSION" \
        --notes-file NOTES dist/Coldplate-Collect-VERSION-* dist/coldplate-collect-VERSION.exe
    ```

    Coldplate offers the newest release at once. Upload all four files in
    this one step, never as a draft or pre-release.

## Check the downloads

Publishing a stable release starts [Refresh collector downloads](../.github/workflows/collector-downloads.yml).
It checks that GitHub’s latest release has both programs, checksums and a
signature. It updates the two buttons and version in the README on `main`.
Check both downloads. If a file was missing or someone edited the README
during the run, resolve the problem and rerun the job in Actions.
It always reads the latest release, even on a rerun.

## Afterwards, in Coldplate

- When a page of the window changed, renew the three pictures in
  Coldplate's `docs/screenshots/collector/`, in light and dark. Its
  [contributing page](https://github.com/sknowledge1/Coldplate/blob/main/CONTRIBUTING.md#without-a-windows-vm)
  shows them.
- Check the links and the text of
  [issue #68](https://github.com/sknowledge1/Coldplate/issues/68) against the
  new version.
- Start the new collector from Coldplate's Collector page.
