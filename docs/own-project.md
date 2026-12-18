# Use or fork Living Handoff

The repository is intended to be independently usable. Fork, clone or download it, read [START HERE](../START-HERE.md), and follow [AGENTS.md](../AGENTS.md). You may modify the documents, code or vocabulary in your copy under the [MIT license](../LICENSE); preserve the applicable copyright and license notice when redistributing. No original project service is required.

## Chat only

Copy START HERE into an assistant, tell it which project you are working on and provide the task or existing handoff. Use `lh checkpoint` when you want a transferable note, then paste that note plus START HERE into the next agent and say `lh resume`. You do not need to create a repository or install a program.

## Reduced (Git or documents)

In your own authorized project, copy the [handoff template](../templates/HANDOFF.md) as a short current record, and optionally the [project index](../templates/PROJECTS.md) in an appropriately private location. Decide where decisions/evidence live and who may edit. Give the assistant START HERE, the operating protocol and the record location. Say `lh reduced` to choose this method; it can work even if the assistant has no shell.

At checkpoints ask the assistant to update and read back the authorized record. If it can only inspect it, ask it to return a proposed replacement or portable note. If you use Git, commit and push only within your chosen authority; preserve actual receipt/revision. Later sessions should recover the appropriate record rather than reread the entire conversation. No mandatory public hosting, account linkage, synchronization or indexing service is involved.

## CLI (optional)

The source can be built with the Rust toolchain, Cargo, Git and compatible C build tools. See [CLI documentation](cli.md) and [validation](validation.md). Build the distribution in its own checkout. On a POSIX shell, after reviewing the source and prerequisites and obtaining permission to fetch dependencies if needed:

```sh
cargo build --release --locked
./target/release/handoff --help
```

With cached dependencies, `cargo build --release --locked --offline` is an alternative. Windows uses target/release/handoff.exe; journal commands are portable subject to prerequisites, but fixed execution checks have Linux-specific requirements.

### Disposable lifecycle walkthrough

The example below is POSIX shell, run from the distribution root after building. It creates a **new** temporary Git worktree solely for a fictional project. It deliberately uses format 1 and no execution commands. It does not alter an existing project, install globally or delete the example afterwards. Review it before running.

```sh
(
  set -eu
  binary="$(pwd)/target/release/handoff"
  test -x "$binary"
  root="$(mktemp -d)"
  git -C "$root" init --quiet
  printf '.handoff/\n' > "$root/.gitignore"
  git -C "$root" add .gitignore
  git -C "$root" -c user.name=Fixture -c user.email=fixture@example.invalid commit --quiet -m "Synthetic baseline"

  "$binary" --project "$root" init "Fictional example"
  "$binary" --project "$root" start "Draft a sample" "Draft only"
  "$binary" --project "$root" checkpoint "Draft prepared; not sent; owner approval required" "Review draft"
  "$binary" --project "$root" audit
  "$binary" --project "$root" verify
  "$binary" --project "$root" status --json
  "$binary" --project "$root" verify --state-version 1
  "$binary" --project "$root" docs --state-version 1
  "$binary" --project "$root" packet
  "$binary" --project "$root" park
  "$binary" --project "$root" packet --state-version 1
  "$binary" --project "$root" resume
  "$binary" --project "$root" packet --state-version 1
  printf 'Synthetic project retained at %s\n' "$root"
)
```

The commands should record lifecycle state, not carry out the fictional drafting or sending task. The written notes are example assertions, not a verified real-world draft. Inspect the versioned views. `project_state` should show the parked blocker, then retain the next action after resume. The bare packet keeps its legacy shape. Format 1 reports execution as untracked, and the exercise grants no authority to send anything.

For your own worktree, verify the correct root and existing journal first. Ensure the local journal is excluded from Git without inadvertently modifying an unapproved project. Have an existing commit. Use the operating protocol to select the appropriate lifecycle command; do not copy the initialization step over an existing journal. Maintain supporting decisions and evidence in an authorized location, and use packet/docs to carry state forward. Format 2 and task execution are experimental and for synthetic projects; do not treat the journal as a production security boundary.

## Next agent

Give it your fork or this distribution's START HERE and operating protocol, and the actual project checkpoint (or its authorized location). Say:

> Use Living Handoff. Project: [my project]. Recover its current state, use the highest verified capability available, and continue within the recorded limits.

Pointing to a fork teaches the method; it does not magically identify your separate project or provide access to its records. Try the [onboarding acceptance exercise](onboarding-acceptance.md) before relying on automatic interpretation in real work.
