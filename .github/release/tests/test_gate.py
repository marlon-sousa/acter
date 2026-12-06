import json
import os
import pathlib
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

import gate  # noqa: E402

VERSIONS = {"Cargo.toml": "0.1.0", "ui/package.json": "0.1.0"}


class ReleaseFile(unittest.TestCase):
    def test_a_version_and_a_list_of_platforms_are_read(self):
        read, problem = gate.release_file('{"version": "0.1.0", "platforms": ["windows"]}')
        self.assertEqual(read, ("0.1.0", ["windows"]))
        self.assertIsNone(problem)

    def test_a_file_without_platforms_is_refused(self):
        read, problem = gate.release_file('{"version": "0.1.0"}')
        self.assertIsNone(read)
        self.assertIn("cannot be read", problem or "")

    def test_platforms_that_are_not_a_list_are_refused(self):
        read, _ = gate.release_file('{"version": "0.1.0", "platforms": "windows"}')
        self.assertIsNone(read)


class Versions(unittest.TestCase):
    def test_files_that_agree_have_no_problem(self):
        self.assertEqual(gate.version_problems("0.1.0", VERSIONS), [])

    def test_each_file_that_disagrees_is_named(self):
        found = gate.version_problems("0.1.0-alpha.1", VERSIONS)
        self.assertEqual(len(found), 2)
        self.assertIn("Cargo.toml says 0.1.0", found[0])

    def test_the_tag_is_v_and_the_version(self):
        self.assertEqual(gate.tag_problems("v0.1.0-alpha.1", "0.1.0-alpha.1"), [])
        self.assertEqual(len(gate.tag_problems("windows-v0.1.0", "0.1.0")), 1)
        self.assertEqual(len(gate.tag_problems("v0.1.1", "0.1.0")), 1)


class Platforms(unittest.TestCase):
    def test_windows_is_buildable(self):
        self.assertEqual(gate.platform_problems(["windows"]), [])

    def test_macos_has_no_job_yet(self):
        self.assertEqual(gate.platform_problems(["windows", "macos"]), ["No job builds macos yet."])

    def test_an_unknown_platform_an_empty_list_and_a_repeat_are_refused(self):
        self.assertEqual(len(gate.platform_problems(["linux"])), 1)
        self.assertEqual(len(gate.platform_problems([])), 1)
        self.assertEqual(len(gate.platform_problems(["windows", "windows"])), 1)


class Changelog(unittest.TestCase):
    TEXT = "# Changelog\n\nIntro.\n\n## [0.2.0]\n\n### Fixed\n\n- A thing.\n\n## [0.1.0]\n\n## 0.0.1 - 2026-01-01\n\nOld.\n"

    def test_a_section_with_notes_is_found(self):
        self.assertTrue(gate.has_section(self.TEXT, "0.2.0"))
        self.assertTrue(gate.has_section(self.TEXT, "0.0.1"))

    def test_an_empty_or_missing_section_is_not(self):
        self.assertFalse(gate.has_section(self.TEXT, "0.1.0"))
        self.assertFalse(gate.has_section(self.TEXT, "0.3.0"))


class LeftOut(unittest.TestCase):
    EARLIER = [("v0.2.0", ["windows"]), ("v0.1.0", ["windows", "macos"])]

    def since(self, subjects):
        return lambda tag: subjects if tag == "v0.1.0" else []

    def test_a_platform_never_released_is_not_held_to_it(self):
        found = gate.left_out_problems(["windows"], [], self.since(["fix(core): shared"]))
        self.assertEqual(found, [])

    def test_a_shared_change_since_its_last_release_refuses_leaving_it_out(self):
        found = gate.left_out_problems(["windows"], self.EARLIER, self.since(["fix(core): shared"]))
        self.assertEqual(len(found), 1)
        self.assertIn("macos was released in v0.1.0", found[0])

    def test_a_change_of_its_own_also_refuses_leaving_it_out(self):
        found = gate.left_out_problems(["windows"], self.EARLIER, self.since(["fix(macos): menu"]))
        self.assertEqual(len(found), 1)

    def test_changes_to_included_platforms_and_to_no_program_do_not(self):
        subjects = ["fix(windows): installer", "docs: readme", "ci: cache", "test(core): more", "chore(release): x"]
        self.assertEqual(gate.left_out_problems(["windows"], self.EARLIER, self.since(subjects)), [])

    def test_a_subject_outside_the_convention_counts_as_shared(self):
        self.assertTrue(gate.changes_program_outside("Fix a thing", ["windows"]))


class AtATag(unittest.TestCase):
    """The whole check, run against a repository with real tags."""

    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.folder.name)
        self.cwd = os.getcwd()
        os.chdir(self.root)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "test@example.com")
        self.git("config", "user.name", "Test")

    def tearDown(self):
        os.chdir(self.cwd)
        self.folder.cleanup()

    def git(self, *arguments):
        subprocess.run(["git", *arguments], check=True, capture_output=True)

    def release(self, version, platforms, subject):
        files = {
            "release.json": json.dumps({"version": version, "platforms": platforms}),
            "Cargo.toml": f'[workspace.package]\nversion = "{version}"\n',
            "crates/acter-app/tauri.conf.json": json.dumps({"version": version}),
            "ui/package.json": json.dumps({"version": version}),
            "package-lock.json": json.dumps({"packages": {"ui": {"version": version}}}),
            "CHANGELOG.md": f"# Changelog\n\n## [{version}]\n\n- Notes.\n",
        }
        for name, text in files.items():
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        self.commit(subject)

    def commit(self, subject):
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", subject)
        self.git("update-ref", "refs/remotes/origin/main", "HEAD")

    def check(self, tag):
        self.git("tag", tag)
        commit = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
        return gate.main([tag, commit])[0]

    def test_a_first_windows_release_passes(self):
        self.release("0.1.0-alpha.1", ["windows"], "chore(release): release 0.1.0-alpha.1")
        self.assertEqual(self.check("v0.1.0-alpha.1"), [])

    def test_a_tag_that_does_not_match_and_a_commit_off_main_are_both_named(self):
        self.release("0.1.0", ["windows"], "chore(release): release 0.1.0")
        self.git("checkout", "-q", "-b", "side")
        self.git("commit", "-q", "--allow-empty", "-m", "fix(core): off main")
        found = self.check("v0.1.1")
        self.assertEqual(len(found), 2, found)

    def test_leaving_out_a_platform_released_before_is_refused_after_a_shared_change(self):
        self.release("0.0.9", ["windows", "macos"], "chore(release): release 0.0.9")
        self.git("tag", "v0.0.9")
        self.commit("fix(core): shared")
        self.release("0.1.0", ["windows"], "chore(release): release 0.1.0")
        found = self.check("v0.1.0")
        self.assertEqual(len(found), 1, found)
        self.assertIn("macos was released in v0.0.9", found[0])

    def test_leaving_it_out_after_changes_to_windows_alone_passes(self):
        self.release("0.0.9", ["windows", "macos"], "chore(release): release 0.0.9")
        self.git("tag", "v0.0.9")
        self.commit("fix(windows): installer")
        self.release("0.1.0", ["windows"], "chore(release): release 0.1.0")
        self.assertEqual(self.check("v0.1.0"), [])

if __name__ == "__main__":
    unittest.main()
