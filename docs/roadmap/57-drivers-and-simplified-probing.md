# 57 — Drivers and simplified probing.

Lane: lane-7-drivers-and-settings. Board: [../ROADMAP.md](../ROADMAP.md). This file is the entry until a spec absorbs it; the spec's PR deletes it.

**Drivers and simplified probing.** Spec: none yet → specify first. Agreed in design planning on 2026-12-11 (recorded in [../DESIGN.md](../DESIGN.md) under "Drivers, categories, and Settings"), ahead of `0.1.0-alpha.1` (entry 55).

- Replace `B5.7`'s multi-root, Store-package, registry, and execution-alias PowerShell discovery heuristics with standard probing (`cmd.exe`, Windows `powershell.exe`, standard `PATH` / `%ProgramFiles%` `pwsh.exe`, `wsl.exe`, and built-in `russh` SSH).
- Introduce `Driver` entities in `acter-core` and persistence in `StoredSettings` (`#[serde(default)]`): active probed built-ins can be removed and re-added via **Add**, alongside **Custom** drivers (name, executable path, and communication type: `PowerShell`, `Bash / POSIX sh`, `Command Prompt`, or `Plain`).
- Each communication type declares its capabilities statically (launch markers, exit codes, launch environment variables, or post-connect shell probing for `WSL` and `SSH`).
- Scope `WinVerifyTrust` verification to auto-probed executables, and add the acknowledge-once state (`"Do not show this again"`) for custom driver paths stating Acter does not verify files added by the user.
