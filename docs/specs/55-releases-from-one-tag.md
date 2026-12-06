# Releases from one tag, a release file and a changelog written by commits

Roadmap entry 55, lane 6: the first Windows release. Agreed with the user on 2026-12-06. The
first release is `0.1.0-alpha.1`, not a beta, and it ships once the entries the user listed as
"should fix" are done. This spec is carried by three pull requests: the commit convention, the
release machinery, and the release of `0.1.0-alpha.1` itself.

## What existed

Read from the repository on 2026-09-23, when the entry was recorded, and again on 2026-12-06:

- `.github/workflows/release.yml` (spec 26, decision 21) builds a Windows installer (Tauri's NSIS
  target, `installMode: currentUser`) and a portable zip compiled with the `portable` feature. It
  runs on a tag shaped `windows-vX.Y.Z` and refuses a tag whose commit is not on main. PR #81 moved
  the portable build into `.github/actions/portable-build`, shared with the test build.
- The workflow has never run: there are no tags and no releases.
- It publishes with no notes and does not mark a pre-release, so a beta would have shown as the
  latest release.
- `tauri.conf.json`, `ui/package.json` and the workspace `Cargo.toml` say `0.1.0`. The workflow
  overrode the installer's version from the tag.
- Pull requests were squash-merged, and commit subjects followed no convention.
- The README says "Planning complete, implementation starting" and promises full terminal
  emulation for nano and ncurses, which does not exist.

Measured on 2026-12-06:

- A local `npm run tauri -- build` with the version set to `0.1.0-beta.1` succeeded with Tauri CLI
  2.11.4. The installer is named `Acter_0.1.0-beta.1_x64-setup.exe`, and its product and file
  versions read `0.1.0-beta.1`. It was not installed, so what Installed apps shows is unmeasured.
- About already reads a suffix after the three numbers as a release, with unit tests for
  `-alpha`, `-beta`, `-rc.1` and `-beta-2`.

## Decisions

1. **Commits follow Conventional Commits**, the convention snapfit-rs and compile-outcomes-rs
   use: `type(scope): description`, with types `build`, `chore`, `ci`, `docs`, `feat`, `fix`,
   `perf`, `refactor`, `revert` and `test`. A `feat`, a `fix` or a breaking change ends with at
   least one trailer, `Added:`, `Changed:`, `Fixed:` or `Removed:`, each one line of the changelog
   as a user reads it, or with `Changelog: none`. The `commit-messages` action of
   itinera-dev/actions checks every commit of a pull request, and its job is a required check.
   Commits pushed straight to main, such as roadmap and DESIGN changes, follow the same convention.
2. **Pull requests are merged with a merge commit**, never squashed, so each checked commit and its
   trailers reach main as written. Set on 2026-12-06: merge commits only, the merge message is
   GitHub's default with the pull request's title as its body.
3. **A scope names a platform only when the change runs on that platform alone**: `windows` or
   `macos`. Any other scope, or none, is shared code. Commits of type `docs`, `ci`, `test` and
   `chore` change no program.
4. **One version, one tag, one release.** The tag is `v` followed by the version, such as
   `v0.1.0-alpha.1`, and its GitHub release holds the files of every platform that version is
   released for. This replaces DESIGN's tag per platform, `windows-vX.Y.Z`, which was never used.
   About says "Version 0.1.0-alpha.1." on every platform.
5. **`release.json`, committed at the repository's root, says what the next release is**: its
   `version` and its `platforms`. A release pull request edits it, so the choice is reviewed. Each
   platform's build job runs only when the file lists its platform, and is skipped otherwise.
6. **A platform is left out of a release only when nothing it runs has changed.** The release is
   refused if a commit that changes a program has landed since the last release that included the
   left-out platform and is not scoped to a platform in this release. A platform never released
   before is not held to this, which is why `0.1.0-alpha.1` can be Windows only.
7. **The release check runs before anything is built**, and refuses the tag, naming every reason,
   unless: the tag is `v` and the version in `release.json`; that version is also the one in the
   workspace `Cargo.toml`, `tauri.conf.json` and `ui/package.json`; the tagged commit is on main;
   `CHANGELOG.md` has a section for the version; every listed platform is one a job can build,
   which today is `windows` alone; and decision 6 holds.
8. **The release's notes are the version's section of `CHANGELOG.md`.** A release pull request
   writes it, starting from what git-cliff prints from the trailers since the last release, and
   edits it by hand. The `create-release` action of itinera-dev/actions publishes the release with
   that section as its notes, as a pre-release when the version has a suffix, and with every built
   file attached. The release is published at once, never left as a draft.
9. **Every release carries a `release.json` asset**: the version, the platforms, and each file's
   platform, name, size and SHA-256, the shape screen-readers-mcp's spec 0062 gives its own. A site
   that lists the releases and an update check in the app will read it; both are later entries.
10. **The version is raised in the files by the release pull request**, not read from the tag at
    build time, so the installer takes its version from `tauri.conf.json` as it stands.
11. **The first section of the changelog is decided in the release pull request of
    `0.1.0-alpha.1`.** No commit before the convention carries a trailer, so git-cliff writes
    nothing for them.

## Pull requests

### 1. The commit convention

- CLAUDE.md: a "Commits" section under "Process" stating decisions 1 to 3.
- `.github/workflows/commits.yml`: the `commit-messages` job, then made a required check on main.
- This spec, the entry file deleted, and the board line pointing here.

### 2. The release machinery

- `release.json`, `cliff.toml` and `CHANGELOG.md` at the repository's root.
- `.github/release/gate.py`, the release check of decisions 6 and 7, and
  `.github/release/manifest.py`, the asset of decision 9, both Python's standard library only,
  with unit tests under `.github/release/tests/`.
- `.github/workflows/release.yml`: a release check job, a Windows job run only when `release.json`
  lists `windows`, and a release job that writes the asset and publishes.
- `.github/workflows/release-checks.yml`: the unit tests above, on a pull request that changes how
  releases are made.
- `crates/acter-app/src/container.rs`: a release tag is `v` and the version.
- DESIGN.md: the tag paragraph says decision 4.

### 3. The release of 0.1.0-alpha.1

- The version raised to `0.1.0-alpha.1` in every file decision 7 names.
- `CHANGELOG.md`: the first section, as decision 11 leaves open.
- README: the status, what works and what does not, and the known issues.
- The board line flipped to Done. The tag is pushed after the merge.

## Acceptance criteria

- A pull request with a commit whose subject is not `type(scope): description`, or a `fix` with no
  trailer, fails the commit check and cannot merge.
- `v0.1.0-alpha.1` pushed on a commit of main whose files all say `0.1.0-alpha.1`, with a changelog
  section and `release.json` listing `windows`, publishes a pre-release holding the installer, the
  portable zip and `release.json`, with the changelog section as its notes.
- The release check refuses, naming each reason: a tag that does not match `release.json`; a
  version that differs between the files; a commit not on main; a missing changelog section;
  `macos` listed; and a release leaving out a platform released before while a shared change has
  landed since.
- About on a build from `v0.1.0-alpha.1` says "Version 0.1.0-alpha.1."
