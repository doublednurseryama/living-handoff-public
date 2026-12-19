# Validation and limitations

This source preview contains C4 plus C5-A from development main. All 23 source, manifest, license and test blobs match that source. Source equivalence and execution evidence are separate. The C5-A source preview is not a binary release or a claim that all C5 work is complete.

## Development evidence

Historical C4 development receipts reported 72/72 locked online and offline tests on Windows MSVC and 95/95 on Linux and WSL, including the 240-input state matrix and three evidence-applicability regressions. For C5-A, separate development receipts reported 110/110 locked offline on Debian for the corrected source; the frozen candidate, including the final test-only correction, reported 86/86 on native Windows MSVC and 110/110 on Ubuntu WSL2, locked online and offline, with focused portable tests 14/14 and 15/15 respectively. Both platform symlink assertions were reported executed. Formatting, strict Clippy, locked release builds and CLI smoke passed. Four matching portable JSON outputs and two matching refusal diagnostics were reported across Windows and WSL using identical synthetic subjects, journals and bindings; journal and binding bytes were preserved.

The source and test files in current development main match the frozen platform-tested candidate. The hosted main Core checks run completed successfully; its workflow runs ordinary and offline Rust tests, strict Clippy, a debug build and CLI help, without `--locked`. The private integration documentation has not yet been reconciled with the remote main state; this source transfer is not a claim of a completed standalone integration-host acceptance. Fixed execution checks require Linux and GNU timeout.

For C5-A, operator receipts report 119/119 archived legacy comparisons and 12/12 C4 state-v1 comparisons on Windows and WSL against independently built C4 executables. Debian also reported 119/119; the exact source revision of an older executable used in some Debian fixtures was unverified. A further 11 comparisons from an unpreserved extension remain unconfirmed. The historical CLI harness is outside this source preview.

## Verify this distribution

Use a clean checkout with Rust, Cargo, Git and compatible C build tools. After the online test has populated the cache, run the offline test and build.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --offline
cargo build --release --locked --offline
git diff --check
git status --short
```

Use the built executable for CLI help and the [disposable walkthrough](own-project.md#disposable-lifecycle-walkthrough). The December 19 source transfer verified Git blobs and preserved the existing public materials; it did not independently rebuild or rerun the updated public distribution. Record the exact public candidate revision, toolchain, test results and platform exclusions separately from development receipts. The Windows-specific symlink test can report a skip when symlink creation is unavailable; inspect and record its actual outcome. Zero independent fresh-agent onboarding trials have been executed. Onboarding is deferred for this source preview. Independent contributors can use the [onboarding exercise](onboarding-acceptance.md) in chat-only, reduced, and CLI-backed modes and report redacted results in [GitHub Issues](https://github.com/samcovin/living-handoff-public/issues). Successful, failed, blocked, and inconclusive trials are welcome.

The journal chain checks stored history consistency. Authentication and detection of tail changes require other evidence. Earlier unchained history is outside the chain's coverage. A pending intent can be explicitly resolved as unknown, subject to operator confirmation. Use trusted local paths and known writers. See [CLI limits](cli.md#what-the-journal-does-and-does-not-do).

The project includes its [MIT license](../LICENSE). This source preview references dependencies in Cargo metadata. It includes no prebuilt executables or vendored dependencies. Review applicable dependency and runtime notices for actual target artifacts before distributing binaries.
