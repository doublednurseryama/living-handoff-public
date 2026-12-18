# Validation and limitations

This source preview contains the integrated C4 implementation. The 21 source, manifest, license and test blobs were matched to the integrated source. Source equivalence and execution evidence are separate.

## Development evidence

Development hosted checks were independently reviewed for the integrated revision. The hosted workflow runs ordinary and offline Rust tests, strict Clippy, a debug build and CLI help. It does not use `--locked`. Separately, operator receipts reported 72/72 locked online and offline tests on Windows MSVC and 95/95 on Linux and WSL, including the 240-input state matrix and the three evidence-applicability regressions. Fixed execution checks require Linux and GNU timeout.

An archived legacy harness was reported to reproduce 119 comparisons across 11 fixtures. A further 11 comparisons from an unpreserved extension remain unconfirmed. The historical CLI harness is outside this source preview.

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

Use the built executable for CLI help and the [disposable walkthrough](own-project.md#disposable-lifecycle-walkthrough). Record the exact public candidate revision, toolchain, test results and platform exclusions separately from development receipts. Zero independent fresh-agent onboarding trials have been executed. Onboarding is deferred for this source preview. Independent contributors can use the [onboarding exercise](onboarding-acceptance.md) in chat-only, reduced, and CLI-backed modes and report redacted results in [GitHub Issues](https://github.com/samcovin/living-handoff-public/issues). Successful, failed, blocked, and inconclusive trials are welcome.

The journal chain checks stored history consistency. Authentication and detection of tail changes require other evidence. Earlier unchained history is outside the chain's coverage. A pending intent can be explicitly resolved as unknown, subject to operator confirmation. Use trusted local paths and known writers. See [CLI limits](cli.md#what-the-journal-does-and-does-not-do).

The project includes its [MIT license](../LICENSE). This source preview references dependencies in Cargo metadata. It includes no prebuilt executables or vendored dependencies. Review applicable dependency and runtime notices for actual target artifacts before distributing binaries.
