# 58 — Merged Defaults + Overrides, 22.7 pagers, and capability mismatch prompt.

Lane: lane-7-drivers-and-settings. Board: [../ROADMAP.md](../ROADMAP.md). This file is the entry until a spec absorbs it; the spec's PR deletes it.

**Merged Defaults + Overrides, 22.7 pagers, and capability mismatch prompt.** Spec: none yet → specify first. Agreed in design planning on 2026-12-11 (recorded in [../DESIGN.md](../DESIGN.md)), ahead of `0.1.0-alpha.1` (entry 55) and carrying the settings-driven implementation of [22.7-b4-7-results-buffer-pager.md](22.7-b4-7-results-buffer-pager.md).

- Add `Defaults` to `StoredSettings` (`#[serde(default)]`) holding baseline behavioral settings (shell integration/markers, `22.7` pager disabling, initial `line_owner`), while `SavedConnection` stores only explicit overrides over `Defaults`.
- Add the pure `profile_inheritance` resolution policy (`Defaults + Overrides`) and regenerate `ui/src/protocol.ts`.
- Wire `22.7` (`PAGER`, `GIT_PAGER`, `LESS`) from the resolved pager setting: at launch in `ShellLaunch::environment` for local shells, and inside the post-connect command for `WSL` and `SSH`, with configurable setup commands and disclosure keyed by command and enabled features rather than shell name alone.
- When a probed far end (such as `fish`) does not support an enabled capability, ask in the connect conversation with **Connect without it** and **Cancel** rather than degrading silently or dropping the authenticated session.
