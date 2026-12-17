# Validation and limitations

The public repository is now a human-readable distribution of C3. Development C3 was integrated and owner-approved at `3c8433633944e5bbf720f1d3ea552e2c5534bd8d`; its merged tree matched the tested candidate. The development main CI recorded 77/77 online and offline. On December 17, 2026, all 19 public source, manifest, license and test file blob IDs were independently compared to that integrated revision and matched. This is a source-equivalence check, not a new execution of the regression suite. C4 remains a separate development review candidate and is not shipped here.

## Prior integrated C3 evidence

The source snapshot is drawn from the integrated C3 development revision. Earlier recorded review evidence includes:

| Scope | Recorded outcome |
| --- | --- |
| Rust regression suite | 77/77 online and offline on the later Debian candidate |
| CLI validation | 41/41 (after installing the missing system SQLite CLI used by the test harness) |
| Cross-version writer compatibility | Four compatibility groups passed |
| Platform review | Debian Linux, WSL and native Windows journal/compatibility validation |
| Bundled SQLite | 3.54.1 (Linux release binary inspection); rusqlite 0.41.0 and libsqlite3-sys 0.39.1 |

These are historical development results, not test results for this distribution commit. The initial CLI result was 36 pass / 5 fail with the external sqlite3 utility missing; the rerun after installing it was 41/41. Fixed-check execution is supported only under its documented Linux prerequisites; Windows journal compatibility is not evidence of native Windows execution support.

The chain checks stored history consistency, not authenticity. Legacy unchained events remain undetectable by the chain. A pending intent is neither pass nor fail; operator closure records unknown. Local file guards and locks assume trusted project directories. In particular, a separate symlink check and lock-file open are not an atomic no-follow operation. Do not use hostile or shared writable directories as a security boundary.

## Distribution verification

The distribution is a source-only public preview of the integrated C3 milestone. No C4 changes, internal development history, private operational data, binaries, dependency sources or active journal are included in the candidate tree. Prior validation does not replace independent build and test of this exact distribution.

For independent validation of this exact public distribution, use a clean checkout and run:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
git diff --check
git status --short
```

After dependencies have been fetched, repeat using `--offline --locked` where supported. Record revision, platform, toolchain, exact results, and any skipped tests or prerequisites. The historical standalone CLI harness is not distributed here; do not imply it ran against this snapshot. Before distributing binaries, independently review and include applicable dependency notices for the actual target artifacts. The source project is MIT licensed.

Do not use experimental research activities or owner reports as software release validation.

The [fresh-agent onboarding acceptance exercise](onboarding-acceptance.md) describes the desired cross-mode workflow. It has not yet been executed against this distribution. Documentation examples and previous exploratory observations are not proof of fresh-agent interoperability.
