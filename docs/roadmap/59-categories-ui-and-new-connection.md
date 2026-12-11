# 59 — Shared Categories UI and refactored New connection.

Lane: lane-7-drivers-and-settings. Board: [../ROADMAP.md](../ROADMAP.md). This file is the entry until a spec absorbs it; the spec's PR deletes it.

**Shared Categories UI and refactored New connection.** Spec: none yet → specify first. Agreed in design planning on 2026-12-11 (recorded in [../DESIGN.md](../DESIGN.md)), ahead of `0.1.0-alpha.1` (entry 55) and revising [../specs/a11-powershell-is-one-kind.md](../specs/a11-powershell-is-one-kind.md).

- Build a reusable **Categories → Fields** component (`Connection / Target`, `Shell integration`, `Output and pagers`, `Keyboard and input`) complying with all 13 dialog rules in [../ARCHITECTURE.md](../ARCHITECTURE.md).
- Refactor **New connection** to list one row per enabled driver (instead of grouping PowerShell editions under one row, while `WSL` keeps its distribution picker inside **Connection / Target**).
- Pre-populate behavioral categories from `Settings → Defaults` (`"Use default (<value>)"`), offer **Save connection** once on success (persisting overrides only), and verify with `MockRuntime`, `vitest`, WebDriver/`axe-core`, and the manual NVDA checklist.
