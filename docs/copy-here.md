# COPY HERE — terminal evidence return

When an assistant gives an operator a terminal command or script, it can arrange for that command to emit a small return receipt. The operator copies the **result**, not just the outgoing command, into the chat. This reduces the need to interpret a long log.

The convention is plain text, independent of color or a particular terminal.

Illustration (not an actual test result):

```text
=== COPY HERE — RESULTS ===
Task: Dependency validation
Result: PASS
Exit status: 0
Tests passed: 77/77
Failures: 0
Next step: Independent review
=== END COPY HERE ===
```

The script must derive status and exit code from actual commands. A useful receipt identifies the task and revision where applicable, meaningful results or failure diagnostics, unknowns and the next step. Retain detailed logs locally if appropriate; omit passwords, tokens, personal identifiers and unrelated paths. Combine already-authorized deterministic steps only when their prerequisites are met; stop on unmet prerequisites. Do not silently retry an uncertain operation.

A missing receipt is not success. Multiple blocks, conflicting results or output after the end marker need reconciliation; the marker ends a receipt, not necessarily a running process. Do not invent results if the assistant lacks terminal access.

Color may supplement explicit text but must not be the only status indicator. Keep the markers, PASS/FAIL/UNKNOWN words and meaningful diagnostics understandable in monochrome, grayscale and plain text. Accessibility treatments are a research topic, not a verified accessibility claim.

COPY HERE is a collaboration convention, not an implemented `handoff` shell subcommand or proof that the reported event occurred.

## Minimal POSIX shell example — read-only Git status

Run only in the intended authorized worktree. This illustrates how to derive a receipt from a real command. Review output for sensitive paths before pasting. No log upload or project mutation is requested.

```sh
(
  printf '%s\n' '=== COPY HERE — RESULTS ===' 'Task: Observe Git status'
  if git status --short; then
    rc=0
    result=PASS
  else
    rc=$?
    result=FAIL
  fi
  printf 'Result: %s\nExit status: %s\n' "$result" "$rc"
  printf '%s\n' '=== END COPY HERE ==='
  exit "$rc"
)
```

PASS here means the status command exited successfully, not that the worktree is clean or the project is ready. Non-empty output must be interpreted. If execution is interrupted or the receipt absent, report UNKNOWN; do not run it again automatically if an operation could have side effects. Adapt to the actual shell and task instead of requiring POSIX commands on every platform.
