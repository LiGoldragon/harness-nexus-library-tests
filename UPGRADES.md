# Upgrades

## 0.1.0 — the tests of the harness library 1.0.x, in a repository of their own

The tests move here from harness-nexus-library (audit N6), which removes them
in 1.0.1, and gain tests for the strict diagram of vision harness-nexus 1.2.0:
Ended stays Ended under every event; Dry stays Dry under TurnEnded, ToolUsed,
PermissionAsked and WorkEnded; Rested stays Rested under PermissionAsked and
ToolUsed; Waiting goes to Working on PromptSubmitted; down() rests Working,
Waiting and Blocked and drops the work, and leaves Dry and Ended.

They test the library at its 1.0.1 commit; the pin in `Cargo.toml` is
repinned to it when that commit exists (see the README).
