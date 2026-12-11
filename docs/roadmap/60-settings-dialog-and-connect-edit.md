# 60 — Settings dialog and offline Connect editing.

Lane: lane-7-drivers-and-settings. Board: [../ROADMAP.md](../ROADMAP.md). This file is the entry until a spec absorbs it; the spec's PR deletes it.

**Settings dialog and offline Connect editing.** Spec: none yet → specify first. Agreed in design planning on 2026-12-11 (recorded in [../DESIGN.md](../DESIGN.md)), ahead of `0.1.0-alpha.1` (entry 55).

- Add **Settings** to the `Acter` / `File` menu, reusing the **Categories → Fields** component for **Drivers** (remove/add probed built-ins, add/edit/remove custom drivers, custom-path non-verification notice), **General** (`offer_to_save` and resetting `"Do not show this again"` confirmations), and **Defaults** (`Shell integration`, `Output and pagers`, `Keyboard and input`).
- Keep **Connect** as the fast alphabetical saved-connections list (`open → arrow → Enter`) and add an offline **Edit** button reusing the Categories UI to edit a saved connection directly on disk; keep saved connections whose driver or executable went missing marked `(not available)` with a spoken explanation.
- Update `Acter help`, and verify with `MockRuntime`, `vitest`, WebDriver/`axe-core`, and the manual NVDA checklist.
