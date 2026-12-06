"""Policy: whether a pushed tag may become a release, and which platforms it builds.

Run as `gate.py <tag> <commit>` at a tag, or as `gate.py --files` on a pull request, which checks
only what the files say.
"""

import json
import os
import pathlib
import re
import subprocess
import sys
import tomllib

PLATFORMS = ("windows", "macos")
BUILDABLE = ("windows",)
NO_PROGRAM = ("docs", "ci", "test", "chore")
SUBJECT = re.compile(r"(?P<type>[a-z]+)(?:\((?P<scope>[a-z0-9][a-z0-9-]*)\))?!?: \S")
HEADING = re.compile(r"## \[?([^\]\s]+)\]?(?:\s.*)?")


def release_file(text):
    """The version and platforms of a `release.json`, or the reason it cannot be read."""
    try:
        release = json.loads(text)
        version, platforms = release["version"], release["platforms"]
    except (ValueError, KeyError, TypeError) as error:
        return None, f"release.json cannot be read: {error}."
    if not isinstance(version, str) or not isinstance(platforms, list):
        return None, "release.json needs a version string and a list of platforms."
    return (version, platforms), None


def version_problems(version, versions):
    """Why the files that carry the version disagree with `release.json`'s."""
    return [
        f"{name} says {found}, but release.json says {version}."
        for name, found in versions.items()
        if found != version
    ]


def platform_problems(platforms):
    if not platforms:
        return ["release.json lists no platform."]
    found = []
    for platform in platforms:
        if platform not in PLATFORMS:
            found.append(f'"{platform}" is not a platform; the platforms are {", ".join(PLATFORMS)}.')
        elif platform not in BUILDABLE:
            found.append(f"No job builds {platform} yet.")
    if len(set(platforms)) != len(platforms):
        found.append("release.json lists a platform twice.")
    return found


def tag_problems(tag, version):
    if tag != f"v{version}":
        return [f'The tag {tag} does not match release.json; it must be "v{version}".']
    return []


def has_section(changelog, version):
    """Whether the changelog has a non-empty section headed with `version`."""
    lines = changelog.splitlines()
    start = next((i for i, line in enumerate(lines) if heading_version(line) == version), None)
    if start is None:
        return False
    rest = lines[start + 1:]
    end = next((i for i, line in enumerate(rest) if line.startswith(("# ", "## "))), len(rest))
    return any(line.strip() for line in rest[:end])


def heading_version(line):
    match = HEADING.fullmatch(line.rstrip())
    return match.group(1) if match else None


def changes_program_outside(subject, included):
    """Whether a commit changes a program that a release of only `included` platforms would not ship."""
    match = SUBJECT.match(subject)
    if match is None:
        return True
    return match["type"] not in NO_PROGRAM and match["scope"] not in included


def left_out_problems(platforms, earlier, subjects_since):
    """Why platforms left out of this release must be in it.

    `earlier` is the earlier releases, newest first, as (tag, platforms); `subjects_since(tag)` is the
    subjects of the commits since `tag`, merges excluded.
    """
    found = []
    for platform in PLATFORMS:
        if platform in platforms:
            continue
        last = next((tag for tag, listed in earlier if platform in listed), None)
        if last is None:
            continue
        shared = [s for s in subjects_since(last) if changes_program_outside(s, platforms)]
        if shared:
            found.append(
                f"{platform} was released in {last}, and {len(shared)} commits since change what it runs, "
                f'such as "{shared[0]}", so this release must include it.'
            )
    return found


def git(*arguments):
    return subprocess.run(["git", *arguments], capture_output=True, text=True, check=True).stdout


def file_versions(root):
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    tauri = json.loads((root / "crates/acter-app/tauri.conf.json").read_text(encoding="utf-8"))
    ui = json.loads((root / "ui/package.json").read_text(encoding="utf-8"))
    lock = json.loads((root / "package-lock.json").read_text(encoding="utf-8"))
    return {
        "Cargo.toml": cargo["workspace"]["package"]["version"],
        "crates/acter-app/tauri.conf.json": tauri["version"],
        "ui/package.json": ui["version"],
        "package-lock.json": lock["packages"]["ui"]["version"],
    }


def earlier_releases(tag, commit):
    found = []
    for earlier in git("tag", "--list", "v*", "--merged", commit, "--sort=-creatordate").split():
        if earlier == tag:
            continue
        try:
            read, _ = release_file(git("show", f"{earlier}:release.json"))
        except subprocess.CalledProcessError:
            continue
        if read is not None:
            found.append((earlier, read[1]))
    return found


def subjects_since(commit):
    def since(tag):
        return git("log", "--no-merges", "--format=%s", f"{tag}..{commit}").splitlines()

    return since


def main(arguments):
    root = pathlib.Path(".")
    read, problem = release_file((root / "release.json").read_text(encoding="utf-8"))
    if read is None:
        return [problem or "release.json cannot be read."], None
    version, platforms = read
    found = version_problems(version, file_versions(root)) + platform_problems(platforms)
    if arguments == ["--files"]:
        return found, read
    tag, commit = arguments
    found += tag_problems(tag, version)
    if subprocess.run(["git", "merge-base", "--is-ancestor", commit, "origin/main"]).returncode != 0:
        found.append(f"{tag} is not on main.")
    if not has_section((root / "CHANGELOG.md").read_text(encoding="utf-8"), version):
        found.append(f"CHANGELOG.md has no notes for {version}.")
    found += left_out_problems(platforms, earlier_releases(tag, commit), subjects_since(commit))
    return found, read


if __name__ == "__main__":
    problems, read = main(sys.argv[1:])
    if problems:
        for problem in problems:
            print(f"::error::{problem}")
        sys.exit(1)
    assert read is not None
    version, platforms = read
    print(f"{version} may be released for {', '.join(platforms)}.")
    if "GITHUB_OUTPUT" in os.environ:
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as output:
            for platform in PLATFORMS:
                output.write(f"{platform}={'true' if platform in platforms else 'false'}\n")
