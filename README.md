# Living Handoff

**AI development disclosure:** Living Handoff is AI-generated and AI-assisted software under human direction. We openly record the models, configured reasoning effort when known, contributions and verification evidence in [AI Development Provenance](AI-PROVENANCE.md). This record is maintained going forward; historical gaps are explicitly marked, not guessed.

**Continuity management for people and AI development assistants.**

Living Handoff helps preserve the knowledge, decisions, progress and purpose necessary for work to continue across interruptions, changing personnel, technology and time. It is an offline-first, Git-backed toolkit for software projects.

## Development preview

This is an early development snapshot, not a production-ready release. The source package version is 0.1.0; no public release has been approved. Do not use this preview as the sole copy of important project records.

The CLI provides a local SQLite event journal, Git revision observations, lifecycle checkpoints, structural audit, deterministic documentation, export and resume packets. It also includes experimental task contract selection, readiness observation and opt-in synthetic format-2 execution intent/result records.

Journal audit checks structural consistency; it does not authenticate history, prove factual assertions or prevent malicious database modification. An unfinished execution intent blocks further checks; recovery is not implemented in this snapshot. Task contract selection does not grant authority. Automatic synchronization, encrypted backups, remote orchestration, and independently verified cold-start completion are not established.

## Build and try locally

Requirements: Rust/Cargo, Git, a C toolchain for bundled SQLite, and GNU timeout for the Linux fixed test runner. Initial dependency retrieval requires network access or a prepared local Cargo cache.

```sh
cargo build --locked
cargo test --locked
cargo test --offline --locked
cargo run --locked -- --help
```

In a disposable Git project with an initial commit, use the built binary or install with `cargo install --path . --locked`:

```sh
handoff init "Synthetic project"
handoff start "Review example" "Inspect example files"
handoff checkpoint "Recorded example decision" "Review next task"
handoff status
handoff audit
handoff verify
handoff docs
handoff packet
handoff export
```

Keep the project-local .handoff directory private and backed up. Export and packet output may contain private notes; inspect before sharing. The scripts directory contains optional development helpers that can install software or send a strictly formatted receipt to a verified private repository; read them before using them. They are not needed for normal CLI use.

## Direction

Documentation integrity, offline portability and recoverable project context are foundational. Future work includes authenticated journal protection, backup/restore, synchronization, session governance, human-readable manuals and optional interfaces. Planned capabilities are not claims of implementation.

## License

MIT; see LICENSE. Dependency-license review and independent release validation remain pending.
