"""Guards over the release workflows: what phases A, C and D must do and must never do.

Run from the root of the repository:

    python3 -m unittest discover -s .github/scripts -p "test_release_ritual.py"

Every one of these is about a failure that is quiet. A workflow that publishes an
unsigned program for a quarter of an hour, builds from a cache another run left
behind, builds both programs with each other's features, or asks whether "the
checks" were green rather than which ones, still runs and still looks finished.

The workflow is read as text, without a YAML library, because the job that runs
these tests has none. Each check reads the narrowest piece that carries the
property: the block of one job, the lines of one step, the commands of one run,
so that a word standing somewhere else in the file cannot answer for it.
"""
import os
import re
import unittest

import build_msi
import release
import sign_release
import verify_release

WORKFLOWS = os.path.join(release.ROOT, ".github", "workflows")
RELEASE = os.path.join(WORKFLOWS, "release.yml")
SCRIPT = os.path.join(release.ROOT, ".github", "scripts", "release.py")


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def block(text, heading, indent):
    """The lines under `heading` at this indent, up to the next line at the same
    indent or less."""
    lines = text.splitlines()
    pattern = re.compile(r"^%s%s\s*$" % (" " * indent, re.escape(heading)))
    for start, line in enumerate(lines):
        if pattern.match(line):
            body = []
            for following in lines[start + 1:]:
                if following.strip() and len(following) - len(following.lstrip()) <= indent:
                    break
                body.append(following)
            return "\n".join(body)
    raise AssertionError("no %r at indent %d" % (heading, indent))


def jobs(text):
    names = re.findall(r"^  ([a-z][a-z0-9_-]*):\s*$", block(text, "jobs:", 0), re.MULTILINE)
    return {name: block(text, name + ":", 2) for name in names}


def steps(job):
    """Each step of a job as its own text, starting at its `- ` line."""
    parts = re.split(r"(?m)^      - ", job)
    return ["- " + part for part in parts[1:]]


def runs(text):
    """The shell of every `run:` in the text, block or single line."""
    found = []
    lines = text.splitlines()
    for index, line in enumerate(lines):
        match = re.match(r"^(\s*)run: ?(.*)$", line)
        if not match:
            continue
        indent, rest = len(match.group(1)), match.group(2)
        if rest.strip() in ("|", ">", "|-", ">-"):
            body = []
            for following in lines[index + 1:]:
                if following.strip() and len(following) - len(following.lstrip()) <= indent:
                    break
                body.append(following)
            found.append("\n".join(body))
        else:
            found.append(rest)
    return found


def code_of(path):
    """A Python file without its comments and docstrings, so that a sentence
    about a command cannot stand in for the command."""
    text = read(path)
    text = re.sub(r'(?s)"""(.*?)"""', '""', text)
    return "\n".join(line.split("#", 1)[0] if not line.lstrip().startswith(("'", '"')) else line
                     for line in text.splitlines())


class Triggers(unittest.TestCase):
    def setUp(self):
        self.text = read(RELEASE)
        self.on = block(self.text, "on:", 0)

    def test_a_tag_starts_a_release_and_a_person_can_start_a_rehearsal(self):
        self.assertIn('tags: ["v*"]', block(self.on, "push:", 2))
        self.assertIn("workflow_dispatch:", self.on)

    def test_a_pull_request_runs_it_only_when_it_changes_the_release(self):
        pull = block(self.on, "pull_request:", 2)
        self.assertIn("paths:", pull)
        for path in (".github/workflows/release.yml", ".github/scripts/release.py", ".cargo/**"):
            self.assertIn('"%s"' % path, pull)
        self.assertNotIn("pull_request_target", self.text)


class Permissions(unittest.TestCase):
    def setUp(self):
        self.text = read(RELEASE)
        self.jobs = jobs(self.text)

    def test_the_workflow_reads_and_only_the_named_jobs_may_write(self):
        self.assertEqual(block(self.text, "permissions:", 0).strip(), "contents: read")
        writers = {name for name, job in self.jobs.items() if ": write" in job}
        self.assertEqual(writers, {"handover", "draft"})
        self.assertNotIn("contents: write", self.jobs["handover"])
        draft = block(self.jobs["draft"], "permissions:", 4)
        granted = [line.split("#")[0].strip() for line in draft.splitlines()]
        self.assertEqual([line for line in granted if line], ["contents: write"])

    def test_a_pull_request_never_signs_a_statement_and_only_a_tag_opens_a_draft(self):
        # The condition of the job itself, at its indent, and not one of a step.
        self.assertEqual(re.findall(r"(?m)^    if: (.*)$", self.jobs["handover"]),
                         ["github.event_name != 'pull_request'"])
        self.assertEqual(re.findall(r"(?m)^    if: (.*)$", self.jobs["draft"]),
                         ["needs.check.outputs.release == 'true'"])
        self.assertEqual(re.findall(r"(?m)^    needs: (.*)$", self.jobs["draft"]), ["[check, handover]"])


class Commands(unittest.TestCase):
    def setUp(self):
        self.text = read(RELEASE)
        self.jobs = jobs(self.text)

    def test_no_expression_is_pasted_into_a_shell(self):
        # Template expansion happens before the shell reads the script, so a tag
        # with a quote in it would become code, in a job that can sign.
        for script in runs(self.text):
            self.assertNotIn("${{", script)

    def test_every_action_is_pinned_to_a_commit_and_every_checkout_forgets_its_token(self):
        for line in re.findall(r"uses: (\S+)", self.text):
            if not line.startswith("./"):
                self.assertRegex(line, r"@[0-9a-f]{40}$")
        for step in (s for job in self.jobs.values() for s in steps(job)):
            if "uses: actions/checkout@" in step:
                self.assertIn("persist-credentials: false", step)

    def test_nothing_is_built_from_a_cache_or_with_flags_from_the_environment(self):
        self.assertNotIn("RUSTFLAGS", self.text)
        self.assertNotRegex(self.text, r"uses: (Swatinem/rust-cache|actions/cache)")
        for step in (s for job in self.jobs.values() for s in steps(job)):
            if "uses: ./.github/actions/setup-rust" in step:
                self.assertIn('cache: "false"', step)

    def test_the_platforms_come_from_archives_toml_and_not_from_this_file(self):
        build = self.jobs["build"]
        self.assertIn("include: ${{ fromJSON(needs.check.outputs.platforms) }}", build)
        self.assertIn("runs-on: ${{ matrix.runner }}", build)
        self.assertIn("fail-fast: false", build)
        for runner in ("windows-latest", "macos-latest", "macos-26-intel", "ubuntu-22.04"):
            self.assertNotIn(runner, build)

    def test_the_commit_is_checked_before_anything_is_built(self):
        check = self.jobs["check"]
        for command in ("release.py released", "release.py changelog", "release.py green"):
            step = next(s for s in steps(check) if command in s)
            self.assertIn("if: steps.plan.outputs.release == 'true'", step)
        advisories = next(s for s in steps(check) if "cargo-deny-action" in s)
        self.assertIn("command: check advisories", advisories)
        self.assertIn("if: steps.plan.outputs.release == 'true'", advisories)
        self.assertIn("check", re.search(r"needs: \[?([^\]\n]*)", self.jobs["contents"]).group(1))

    def test_the_build_is_run_from_its_archives_after_unpacking_with_system_tools(self):
        build = self.jobs["build"]
        order = [build.index(marker) for marker in
                 ("release.py build", "release.py pack", "Expand-Archive", "tar -xzf", "release.py try",
                  "name: build-${{ matrix.os }}")]
        self.assertEqual(order, sorted(order))


class Handover(unittest.TestCase):
    def setUp(self):
        self.jobs = jobs(read(RELEASE))
        self.handover = self.jobs["handover"]

    def test_it_lists_what_the_build_produced_and_never_the_checksums_a_person_reads(self):
        shell = "\n".join(runs(self.handover))
        self.assertIn("sha256sum -- * > build.sha256", shell)
        self.assertNotRegex(read(RELEASE), r">\s*verify-")

    def test_the_statement_is_provenance_of_that_list(self):
        attest = next(s for s in steps(self.handover) if "uses: actions/attest@" in s)
        self.assertIn("subject-checksums: incoming/build.sha256", attest)
        for other in ("sbom-path", "predicate", "subject-path"):
            self.assertNotIn(other, attest)
        shell = "\n".join(runs(self.handover))
        self.assertIn("incoming/build.provenance.sigstore.json", shell)
        self.assertLess(self.handover.index("release.py handover"), self.handover.index("sha256sum -- *"))
        self.assertLess(self.handover.index("sha256sum -- *"), self.handover.index("uses: actions/attest@"))

    def test_the_build_is_handed_over_under_the_name_phase_b_asks_for(self):
        upload = next(s for s in steps(self.handover) if "unsigned-build-" in s)
        self.assertIn("name: unsigned-build-${{ needs.check.outputs.tag }}", upload)
        self.assertIn("path: incoming/*", upload)
        self.assertIn("retention-days: 14", upload)
        # The name phase A gives is the name phase B asks for, and the statement
        # and the list travel under the names phase B checks.
        script = read(os.path.join(release.ROOT, ".github", "scripts", "sign_release.py"))
        self.assertIn('"unsigned-build-%s" % tag', script)
        self.assertIn('BUILD_BUNDLE = "build.provenance.sigstore.json"', script)
        self.assertIn("incoming/build.provenance.sigstore.json", "\n".join(runs(self.handover)))

    def test_the_end_of_phase_a_says_how_phase_b_is_run(self):
        last = steps(self.jobs["draft"])[-1]
        self.assertIn("python .github/scripts/sign_release.py $TAG --macos-host user@mac", last)


class NothingIsPublished(unittest.TestCase):
    def test_no_file_reaches_a_release_and_nothing_is_published(self):
        # An unsigned program on a release page is a program somebody downloads.
        for path in (RELEASE, SCRIPT):
            text = read(path) if path == RELEASE else code_of(path)
            for forbidden in ("release upload", "release edit", "gh release publish", "--draft=false",
                              "--generate-notes", "softprops/action-gh-release"):
                with self.subTest(path=os.path.basename(path), forbidden=forbidden):
                    self.assertNotIn(forbidden, text)

    def test_the_draft_is_opened_by_the_script_and_by_no_shell(self):
        for script in runs(read(RELEASE)):
            self.assertNotIn("gh release", script)
        self.assertIn('"--draft"', code_of(SCRIPT))


ATTEST = os.path.join(WORKFLOWS, "attest-release.yml")
VERIFY = os.path.join(WORKFLOWS, "verify-release.yml")
ATTEST_SCRIPT = os.path.join(release.ROOT, ".github", "scripts", "attest_release.py")
VERIFY_SCRIPT = os.path.join(release.ROOT, ".github", "scripts", "verify_release.py")
SIGN_SCRIPT = os.path.join(release.ROOT, ".github", "scripts", "sign_release.py")


def pinned_actions(text):
    return dict(re.findall(r"uses: ([^@\s]+)@([0-9a-f]{40})", text))


class PhaseC(unittest.TestCase):
    def setUp(self):
        self.text = read(ATTEST)
        self.jobs = jobs(self.text)
        self.attest = self.jobs["attest"]

    def test_only_a_person_starts_it_with_a_tag_and_a_digest(self):
        on = block(self.text, "on:", 0)
        self.assertEqual(re.findall(r"(?m)^  ([a-z_]+):", on), ["workflow_dispatch"])
        inputs = block(on, "inputs:", 4)
        self.assertEqual(re.findall(r"(?m)^      ([a-z_]+):", inputs), ["tag", "digest"])

    def test_phase_b_starts_it_by_its_name_from_the_tag_with_those_inputs(self):
        sign = code_of(SIGN_SCRIPT)
        self.assertEqual(os.path.basename(ATTEST), sign_release.ATTEST_WORKFLOW)
        for word in ('"--ref", tag', '"tag=" + tag', '"digest=" + digest'):
            self.assertIn(word, sign)

    def test_the_one_job_may_sign_and_write_to_the_releases_and_nothing_else(self):
        self.assertEqual(block(self.text, "permissions:", 0).strip(), "contents: read")
        self.assertEqual(list(self.jobs), ["attest"])
        granted = [line.split("#")[0].strip() for line in block(self.attest, "permissions:", 4).splitlines()]
        self.assertEqual(sorted(g for g in granted if g),
                         ["attestations: write", "contents: write", "id-token: write"])

    def test_the_statement_is_the_bill_of_materials_over_the_checked_archives_and_never_provenance(self):
        attest = next(s for s in steps(self.attest) if "uses: actions/attest@" in s)
        self.assertIn("subject-checksums: ${{ runner.temp }}/subjects.sha256", attest)
        self.assertIn("sbom-path: ${{ steps.fetch.outputs.sbom }}", attest)
        for other in ("subject-path", "predicate-type", "predicate-path"):
            self.assertNotIn(other, attest)
        # The same action at the same commit as the statement of the build.
        self.assertEqual(pinned_actions(self.text)["actions/attest"], pinned_actions(read(RELEASE))["actions/attest"])

    def test_the_draft_is_checked_before_the_statement_and_the_statement_before_it_is_uploaded(self):
        order = [self.attest.index(marker) for marker in
                 ("attest_release.py fetch", "sha256sum -c verify-SHA256SUMS.txt", "uses: actions/attest@",
                  "attest_release.py publish")]
        self.assertEqual(order, sorted(order))

    def test_no_shell_writes_to_a_release_and_nothing_is_published(self):
        for script in runs(self.text):
            self.assertNotIn("${{", script)
            self.assertNotIn("gh release", script)
        code = code_of(ATTEST_SCRIPT)
        for forbidden in ("release edit", "release create", "release delete", "gh release publish",
                          "--draft=false", '"edit"', '"delete"', '"create"'):
            self.assertNotIn(forbidden, code)
        self.assertIn('"upload"', code)
        for step in (s for s in steps(self.attest) if "uses: actions/checkout@" in s):
            self.assertIn("persist-credentials: false", step)


class PhaseD(unittest.TestCase):
    def setUp(self):
        self.text = read(VERIFY)
        self.jobs = jobs(self.text)

    def test_a_published_release_starts_it_and_a_person_can_ask_about_any_tag(self):
        on = block(self.text, "on:", 0)
        self.assertEqual(re.findall(r"(?m)^  ([a-z_]+):", on), ["release", "workflow_dispatch"])
        self.assertIn("types: [published]", block(on, "release:", 2))
        self.assertIn("tag:", block(on, "workflow_dispatch:", 2))

    def test_it_only_reads(self):
        # A verifier that can publish is not a verifier any more.
        self.assertEqual(block(self.text, "permissions:", 0).strip(), "contents: read")
        self.assertNotIn(": write", self.text)
        code = code_of(VERIFY_SCRIPT)
        for forbidden in ('"upload"', '"edit"', '"delete"', '"create"', "workflow run", "--clobber"):
            self.assertNotIn(forbidden, code)
        for script in runs(self.text):
            self.assertNotIn("${{", script)
            self.assertNotIn("gh ", script)

    def test_everything_is_read_out_of_the_tag_of_the_release(self):
        checkouts = [s for job in self.jobs.values() for s in steps(job) if "uses: actions/checkout@" in s]
        self.assertEqual(len(checkouts), 4)
        for step in checkouts:
            self.assertIn("ref: refs/tags/${{ ", step)
            self.assertIn("persist-credentials: false", step)

    def test_the_systems_come_from_archives_toml_and_each_is_checked_where_it_runs(self):
        programs = self.jobs["programs"]
        self.assertIn("include: ${{ fromJSON(needs.which.outputs.platforms) }}", programs)
        self.assertIn("runs-on: ${{ matrix.tried-on }}", programs)
        self.assertIn("fail-fast: false", programs)
        for runner in ("windows-latest", "macos-latest", "macos-26-intel", "ubuntu-22.04"):
            self.assertNotIn(runner, programs)
        order = [programs.index(marker) for marker in
                 ("verify_release.py fetch", "Expand-Archive", "tar -xzf", "verify_release.py programs")]
        self.assertEqual(order, sorted(order))

    def test_the_page_is_checked_and_one_verdict_reads_every_job(self):
        self.assertIn("verify_release.py page", self.jobs["page"])
        verdict = self.jobs["verdict"]
        self.assertEqual(re.findall(r"(?m)^    if: (.*)$", verdict), ["always()"])
        self.assertEqual(re.findall(r"(?m)^    needs: (.*)$", verdict), ["[which, page, programs, extension]"])
        for job in ("which", "page", "programs", "extension"):
            self.assertIn("${{ needs.%s.result }}" % job, verdict)

    def test_the_extension_is_built_again_from_the_published_source_where_the_release_built_it(self):
        job = self.jobs["extension"]
        self.assertIn("runs-on: ${{ needs.which.outputs.extension-runner }}", job)
        self.assertIn("extension-runner: ${{ steps.plan.outputs.extension-runner }}", self.jobs["which"])
        self.assertIn("PYTHON: /usr/bin/python3", job)
        order = [job.index(marker) for marker in
                 ("./.github/actions/setup-rust", "./.github/actions/setup-wasm-bindgen",
                  "verify_release.py fetch-extension", "release.py extension-from-source")]
        self.assertEqual(order, sorted(order))
        compare = next(s for s in steps(job) if "release.py extension-from-source" in s)
        self.assertIn('--dir "$RUNNER_TEMP/published" --compare', compare)

    def test_the_statements_are_held_to_the_workflows_that_make_them(self):
        self.assertTrue(os.path.isfile(os.path.join(WORKFLOWS, verify_release.BUILT_BY)))
        self.assertTrue(os.path.isfile(os.path.join(WORKFLOWS, verify_release.ATTESTED_BY)))

    def test_the_installer_is_checked_from_where_the_archives_were_downloaded(self):
        programs = self.jobs["programs"]
        fetch = next(s for s in steps(programs) if "verify_release.py fetch" in s)
        check = next(s for s in steps(programs) if "verify_release.py programs" in s)
        self.assertIn('--dir "$RUNNER_TEMP/published"', fetch)
        self.assertIn('--published "$RUNNER_TEMP/published"', check)


class TheInstaller(unittest.TestCase):
    """The job of phase A that asks a clean Windows machine what the installer does."""

    def setUp(self):
        self.text = read(RELEASE)
        self.jobs = jobs(self.text)
        self.job = self.jobs["installer"]

    def test_it_runs_after_the_build_where_the_installers_platform_is_built(self):
        self.assertEqual(re.findall(r"(?m)^    needs: (.*)$", self.job), ["[check, build]"])
        self.assertIn("runs-on: ${{ needs.check.outputs.installer-runner }}", self.job)
        fetch = next(s for s in steps(self.job) if "uses: actions/download-artifact@" in s)
        self.assertIn("name: build-${{ needs.check.outputs.installer-os }}", fetch)
        for output in ("installer-os", "installer-runner"):
            self.assertIn("%s: ${{ steps.plan.outputs.%s }}" % (output, output), self.jobs["check"])
        for runner in ("windows-latest", "macos-latest", "macos-26-intel", "ubuntu-22.04"):
            self.assertNotIn(runner, self.job)

    def test_it_installs_the_wix_build_msi_builds_with_and_asks_the_machine_with_try_installer(self):
        shell = "\n".join(runs(self.job))
        self.assertIn("dotnet tool install --global wix --version %s" % build_msi.WIX_VERSION, shell)
        self.assertIn("python .github/scripts/try_installer.py --tag", shell)
        # A run that says FAILED has to fail the job, and nothing may say that it
        # passed when it did not.
        for forbidden in ("continue-on-error", "|| true", "$LASTEXITCODE = 0", "permissions:"):
            self.assertNotIn(forbidden, self.job)

    def test_nothing_is_attested_or_handed_over_before_the_installer_installed(self):
        self.assertEqual(re.findall(r"(?m)^    needs: (.*)$", self.jobs["handover"]),
                         ["[check, build, installer, extension]"])

    def test_a_change_to_the_installer_runs_the_release_on_its_pull_request(self):
        pull = block(block(self.text, "on:", 0), "pull_request:", 2)
        for path in (".github/scripts/build_msi.py", ".github/scripts/try_installer.py", ".github/release/**"):
            self.assertIn('"%s"' % path, pull)
        self.assertTrue(os.path.relpath(build_msi.TEMPLATE, release.ROOT).replace(os.sep, "/")
                        .startswith(".github/release/"))


class TheExtension(unittest.TestCase):
    """The job of phase A that builds the browser extension from the source
    file it publishes, the way a store's review builds it again."""

    def setUp(self):
        self.text = read(RELEASE)
        self.jobs = jobs(self.text)
        self.job = self.jobs["extension"]

    def test_it_runs_on_the_machine_archives_toml_names_with_the_python_of_the_system(self):
        self.assertEqual(re.findall(r"(?m)^    needs: (.*)$", self.job), ["check"])
        self.assertIn("runs-on: ${{ needs.check.outputs.extension-runner }}", self.job)
        self.assertIn("extension-runner: ${{ steps.plan.outputs.extension-runner }}", self.jobs["check"])
        self.assertNotIn("ubuntu-24.04-arm", self.text)
        # The Python a review on the same Ubuntu has: another zlib packs other
        # bytes, so a Python set up for the job would build archives a review
        # could not build again.
        self.assertIn("PYTHON: /usr/bin/python3", self.job)
        self.assertNotIn("actions/setup-python@", self.job)
        for script in runs(self.job):
            if ".github/scripts/" in script:
                self.assertIn('"$PYTHON" .github/scripts/', script)

    def test_the_archives_come_from_the_source_and_are_built_twice(self):
        order = [self.job.index(marker) for marker in
                 ("release.py extension-source", "release.py extension-from-source --tag \"$TAG\" --dir dist'",
                  "--dir dist --compare", "name: build-extension")]
        self.assertEqual(order, sorted(order))
        self.assertNotIn("release.py extension --tag", self.job)

    def test_every_pull_request_builds_the_archives_from_the_source_twice(self):
        # Not by starting this workflow, which builds both programs for every
        # system: the job of CI that has the tools already asks the same question.
        job = jobs(read(os.path.join(WORKFLOWS, "ci.yml")))["extension"]
        order = [job.index(marker) for marker in
                 ("release.py extension-source", 'release.py extension-from-source --tag "$TAG" --dir "$DIST"\n',
                  '--dir "$DIST" --compare')]
        self.assertEqual(order, sorted(order))
        self.assertNotIn("continue-on-error", job)
        pull = block(block(self.text, "on:", 0), "pull_request:", 2)
        for path in ("extension/build.py", ".github/actions/setup-wasm-bindgen/**"):
            self.assertNotIn(path, pull)


class RequiredWorkflows(unittest.TestCase):
    def test_every_workflow_a_release_waits_for_runs_on_every_push_to_main(self):
        # A workflow that does not run on a push to main never has a run on the
        # commit a tag points at, and a release would wait for it for good.
        self.assertEqual(release.REQUIRED_WORKFLOWS, ("ci.yml", "checks.yml"))
        for name in release.REQUIRED_WORKFLOWS:
            with self.subTest(workflow=name):
                on = block(read(os.path.join(WORKFLOWS, name)), "on:", 0)
                self.assertIn("branches: [main]", block(on, "push:", 2))

    def test_no_workflow_that_runs_on_main_is_left_out(self):
        # The reverse: a new workflow that checks every push to main is one the
        # release has to wait for too, or the release does not hear it.
        for name in sorted(os.listdir(WORKFLOWS)):
            if name == "release.yml" or not name.endswith(".yml"):
                continue
            on = block(read(os.path.join(WORKFLOWS, name)), "on:", 0)
            pushes = re.search(r"(?m)^  push:\s*$", on) and "branches: [main]" in block(on, "push:", 2)
            with self.subTest(workflow=name):
                self.assertEqual(bool(pushes), name in release.REQUIRED_WORKFLOWS)

    def test_the_gate_waits_as_long_as_the_tests_may_run_and_its_job_lets_it(self):
        # A gate that gives up before the tests may end fails a release with nothing
        # wrong in it, and a job that ends before its gate gives no reason at all.
        def minutes(workflow, job):
            text = jobs(read(os.path.join(WORKFLOWS, workflow)))[job]
            return int(re.search(r"(?m)^    timeout-minutes: ([0-9]+)$", text).group(1))

        waits = release.WAIT_SECONDS / 60
        self.assertGreaterEqual(waits, minutes("ci.yml", "test"))
        self.assertGreaterEqual(waits, minutes("checks.yml", "checks"))
        self.assertLess(waits, minutes("release.yml", "check"))
        self.assertLess(waits, minutes("test-build.yml", "tested"))

    def test_ci_builds_for_the_oldest_macos_a_release_builds_for(self):
        # What a program links depends on it, so under another one the tests would
        # read a program nobody gets.
        oldest = re.findall(r'(?m)^minimum-os = "([0-9.]+)"$',
                            read(os.path.join(release.ROOT, ".github", "release", "archives.toml")))
        self.assertEqual(len(oldest), 1, oldest)
        self.assertIn('MACOSX_DEPLOYMENT_TARGET: "%s"' % oldest[0],
                      block(read(os.path.join(WORKFLOWS, "ci.yml")), "env:", 0))


if __name__ == "__main__":
    unittest.main()
