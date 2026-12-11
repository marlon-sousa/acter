# Drivers and simplified probing

Roadmap entry 57, lane 7. Agreed in design planning on 2026-12-11 and implemented ahead of
`0.1.0-alpha.1` (entry 55). Replaces the `B5.7` registry, multi-root Program Files, Store-package,
and `.dotnet\tools` scanning heuristics with standard built-in probing backed by first-class
drivers, explicit protocols, and user-managed custom executables.

## Motivation

- Deep filesystem and registry scans added accidental complexity and fragile edge cases when
  detecting PowerShell installations across Store packages, global tools, and arbitrary directories.
- Built-in shells on the same OS share predictable defaults, while non-standard installs or third-party
  shells (such as Git Bash, Nix-installed shells, or BusyBox) are better served by explicit driver
  registration with a chosen communication protocol.
- Verification belongs to Acter's own auto-probed built-in executables rather than arbitrary paths a
  person explicitly chose to run.

## Decisions

1. **Built-in and custom drivers live in `acter-core`.**
   - `BuiltinDriver` models the known platform drivers: `Cmd`, `WindowsPowerShell`,
     `PowerShellSeven`, `GitBash`, `Wsl`, `Terminal`, and `Ssh`.
   - `CustomDriver` stores a trimmed unique `name`, an executable `program` path or command, and an
     explicit `ShellProtocol` (`Cmd`, `PowerShell`, `Bash`, `Zsh`, `Sh`, or `Plain`).
   - `DriverId` distinguishes built-in (`Builtin { builtin }`) from custom (`Custom { name }`) drivers.
   - `DriverCapabilities` declares static protocol capabilities: `markers` (`MarkerSupport`),
     `launch_env`, `probes_far_end_shell`, and `target_kind` (`DriverTargetKind`).
   - `offered_drivers(os)` selects Windows built-in drivers (`Cmd`, `WindowsPowerShell`,
     `PowerShellSeven`, `GitBash`, `Wsl`, `Ssh`) or Unix built-in drivers (`Terminal`, `Ssh`).

2. **Persistence via `DriverStore` and `StoredSettings`.**
   - `StoredSettings` gains three `#[serde(default)]` fields so existing `settings.json` files
     deserialize cleanly: `removed_drivers`, `custom_drivers`, and
     `warn_custom_driver_unverified` (defaulting to `true`).
   - Active built-ins can be removed (hidden from the active list and listed under `addable`) and
     restored later via `add_builtin_driver`.
   - Custom drivers can be added, updated, and removed with case-insensitive name uniqueness against
     built-in labels and other custom drivers.
   - `acknowledge_custom_driver_warning` persists `"Do not show this again"` consent for the dialog
     stating Acter does not verify custom executables.

3. **Standard probing and link-following trust.**
   - `WindowsMachine` drops `roots.rs` (registry, Store-package multi-root scanning, and
     `.dotnet\tools` scanning) and probes standard locations: `PATH` plus `%SystemRoot%\System32\cmd.exe`,
     `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`,
     `%ProgramFiles%\PowerShell\7\pwsh.exe`, `%SystemRoot%\System32\wsl.exe`, and Git Bash resolved
     from `git.exe` on `PATH` or `%ProgramFiles%\Git\bin\bash.exe`.
   - `ThisComputer` adds `git_bash()` and `file_exists(path)` so `ConnectService` can evaluate
     driver availability live without caching probe results.
   - `WindowsTrust` always follows execution-alias reparse points (`alias::target`) and filesystem
     symlinks (`std::fs::canonicalize`, stripping Win32 verbatim `\\?\` prefixes) before running
     `WinVerifyTrust` or reading/updating its cache.
   - Auto-probed built-in executables require signature verification (`Chosen.verify = true`), while
     `CustomDriver` targets skip `Signatures` verification (`Chosen.verify = false`) after checking
     that the executable exists.

4. **Protocol-driven shell selection and Tauri IPC.**
   - `ProfileId::Driver { id }` and `SavedTarget::Driver { id }` allow connecting and saving targets
     by driver identity while keeping existing saved `ProfileId::Shell`, `Install`, `Distribution`,
     `Program`, and `Ssh` targets working.
   - `acter_shells::adapter_for_protocol` and `UnixShell::for_protocol` select shell adapters and
     setup scripts by `ShellProtocol` rather than filename, allowing Git Bash (`bash.exe`) to use
     Acter's POSIX `bash` marker setup without matching Unix filenames.
   - `acter-app` exposes seven typed driver commands (`drivers`, `remove_builtin_driver`,
     `add_builtin_driver`, `add_custom_driver`, `update_custom_driver`, `remove_custom_driver`, and
     `acknowledge_custom_driver_warning`) and exports all driver and protocol types through
     `acter-bindings` into `ui/src/protocol.ts`.
