# acter-core starts no task

Roadmap entry 56, lane 2. Found on 2026-12-06 while moving the protocol-binding generator into
a crate of its own (PR #83), and agreed with the user the same day. It is recorded here directly,
so no entry file was written.

## What was observed

- `cargo build -p acter-core` failed on main: `services/session.rs` called `tokio::spawn`, and
  acter-core declared tokio without the `rt` feature that `spawn` needs. PR #80 had seen the same
  through `cargo test -p acter-shells`. Every crate that depends on acter-core alone failed with
  it, which is how the new `acter-bindings` crate found it.
- The workspace build hid it. Cargo builds a workspace with the union of every crate's features,
  and acter-app and acter-transports turn `rt` on.
- B1.5's decision 2 says acter-core "structurally cannot spawn a task or build a runtime", with
  the session actor exposing `run()` as a future for the composition root to spawn. B6's session
  service then started two tasks itself, in `SessionService::start`: the session actor's loop and
  the pump's loop. `start` carried the condition in a doc comment ("Must be called from within a
  tokio runtime"), and it panicked otherwise.
- Those two calls were acter-core's only tie to a runtime. Everything else it takes from tokio is
  `sync` (`mpsc`, `oneshot`) and `macros` (`select!`), which run on any executor, and time already
  goes through the `Clock` port. A `thread::spawn` in `conversation.rs` is in its tests only.
- PR #83 gave acter-core `rt` so that every crate builds alone, as a stopgap.

## Decisions

1. **`SessionService::start` starts nothing.** It returns a `SessionStart`, which holds the service
   and its two loops, each a `SessionLoop` (a boxed `Send` future). B1.5's rule, that the composition
   root spawns what acter-core runs, applies to the session service as it already did to the actor.
2. **The service is handed over only when the loops are.** `SessionStart::run_on(spawn)` gives each
   loop to `spawn` and returns the service. There is no other way to reach the service, so a
   session whose loops never run cannot be built by mistake. `SessionStart` is `#[must_use]`.
3. **The loops stay two tasks.** They are not joined into one future, so they keep running in
   parallel on a multi-threaded runtime, as they did.
4. **acter-core drops `rt` again.** Its tests still get it from its dev-dependencies.
5. **CI checks each crate on its own**, libraries and programs only, with `cargo check -p` for every
   workspace member. Tests are left out because their dev-dependencies turn features on too, which
   would hide the same gap. A `tokio::spawn` put back into acter-core fails this step while the
   workspace build still passes; that was checked by hand for this PR.
6. The composition root spawns the loops with `tauri::async_runtime::spawn`. Tests spawn them with
   `tokio::spawn` on their own runtime.

No port was added for spawning. A `Spawner` port with an adapter was weighed and set aside: it
would be one abstraction for one call site, where returning the loops needs none.

## Files touched

- `crates/acter-core/src/services/session.rs`: `SessionLoop`, `SessionStart`, and `start` returning it;
  the test harness runs the loops with `run_on`.
- `crates/acter-core/src/services.rs` and `crates/acter-core/src/lib.rs`: the two new names exported.
- `crates/acter-core/Cargo.toml`: tokio without `rt`.
- `crates/acter-app/src/container.rs`: spawns the loops on Tauri's runtime.
- `crates/acter-transports/tests/pipeline.rs`, `real_session.rs` and `ssh_rig.rs`: the six other
  callers, found with `findReferences`.
- `.github/workflows/ci.yml`: the per-crate step, in the Windows job.
- `docs/ARCHITECTURE.md`: the container spawns each session's loops.
- `docs/ROADMAP.md`: entry 56.

## Acceptance criteria

- `cargo check -p` passes for every workspace member, and acter-core's manifest has no `rt`.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` and
  `cargo test --workspace` pass, and the ignored real-shell and SSH rig tests pass as they did.
- Nothing a listener hears changes, so there is no manual accessibility checklist. The app is
  launched once to confirm that a session still connects and answers.
