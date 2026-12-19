# Upgrades

## 0.1.1 — the tests of the harness library 1.0.2

The tests follow the diagram of vision harness-nexus 1.3.0 and gain tests for
its new edges: Blocked with TurnEnded, Interrupted or Failed rests with nothing
in flight and waits with work in flight; Waiting with Interrupted stays
Waiting. They test the library at 1.0.2; the pin in `Cargo.toml` is repinned
to its commit when that commit exists.

## 0.1.0 — the tests of the harness library 1.0.x, in a repository of their own

The tests move here from harness-nexus-library (audit N6), which removes them
in 1.0.1, and gain tests for the strict diagram of vision harness-nexus 1.2.0:
Ended stays Ended under every event; Dry stays Dry under TurnEnded, ToolUsed,
PermissionAsked and WorkEnded; Rested stays Rested under PermissionAsked and
ToolUsed; Waiting goes to Working on PromptSubmitted; down() rests Working,
Waiting and Blocked and drops the work, and leaves Dry and Ended.

They test the library at its 1.0.1 commit; the pin in `Cargo.toml` is
repinned to it when that commit exists (see the README).
