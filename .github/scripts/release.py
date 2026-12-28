#!/usr/bin/env python3
"""Phase A of the release: what .github/workflows/release.yml asks of this
repository, step by step, so that each step is code a test can run.

    python3 .github/scripts/release.py plan --event push --ref-type tag --ref-name v0.1.0 --run-number 7
    python3 .github/scripts/release.py released --tag v0.1.0
    python3 .github/scripts/release.py green --sha <commit>
    python3 .github/scripts/release.py changelog --version 0.1.0 --notes notes.md
    python3 .github/scripts/release.py contents --tag v0.1.0 --out contents
    python3 .github/scripts/release.py build --os windows
    python3 .github/scripts/release.py pack --tag v0.1.0 --os windows --notices contents/notices --out dist
    python3 .github/scripts/release.py try --tag v0.1.0 --os windows --unpacked unpacked
    python3 .github/scripts/release.py handover --tag v0.1.0 --dir incoming
    python3 .github/scripts/release.py draft --tag v0.1.0 --notes notes.md

The four phases
---------------
A  release.yml, on a tag: check the tree, build, run what was built, describe
   it, attest how the UNSIGNED build was made, open an empty draft, and hand
   the build over as a workflow artifact. Nothing is published.
B  sign_release.py, on the machines that hold the signing keys: verify A's
   statement before touching anything, sign, write the checksums over what
   will be downloaded, upload to the draft, ask C for its statement and wait
   until the draft is complete.
C  attest-release.yml, attest_release.py: attest the bill of materials against
   the signed bytes, fetched from the draft.
D  verify-release.yml, verify_release.py: when a person publishes the draft,
   check the page the way a user would, with the commands README.md gives.

Run by hand or on a pull request that changes the release, A builds and runs
everything and writes nothing to the releases of the repository. The version
of such a build is the workspace version with `-dev.<run number>`, so its files
can never be taken for a release.

Why a script and not shell in the workflow: every refusal here is a decision,
and a decision written as shell in YAML is tested only on the day of a
release. Here each one has a test, and the workflow only calls them.
"""
import argparse
import calendar
import dataclasses
import gzip
import io
import json
import os
import plistlib
import re
import shlex
import struct
import subprocess
import sys
import tarfile
import tempfile
import time
import zipfile

import contents
from contents import ROOT, Refused

# The workflows that run on every push to main and have to be green on the
# commit a release is built from. By file, not "every check of the commit": a
# question about every check is answered by whatever happened to report, so a
# workflow that never ran reads exactly like one that passed.
REQUIRED_WORKFLOWS = ("ci.yml", "checks.yml")
MAIN = "main"
# A tag is often pushed right after a merge, while CI on that commit still runs.
# As long as ci.yml gives its slowest job: the tests on macOS took 30 minutes on
# 2026-12-23. A red verdict is not waited for, it refuses as soon as nothing runs.
WAIT_SECONDS = 60 * 60
POLL_SECONDS = 30

# The bill of materials describes both programs, so it carries the name of the
# project and not of one program. `verify-` sorts it after the archives, because
# a release page lists its files by name and nothing else: the files a person
# checks a download against sit together at the end.
SBOM_STEM = "verify-naughty-keyboard"
BUILD_SUMS = "build.sha256"
BESIDE = ("LICENSE", "README.md")
# The list a person checks a download against, written by phase B over the
# signed files.
SUMS = "verify-SHA256SUMS.txt"
# What signing and stapling add to a macOS bundle: the seal of its resources and
# the notarisation ticket.
SIGNED_FILES = ("Contents/CodeResources", "Contents/_CodeSignature/CodeResources")

# README.md holds the commands a person runs on a download, in one block, and
# every release page repeats them for its version. Phase C reads from them the
# kind of statement it has to make, and phase D runs them word for word. One
# copy, so the page, the readme and the checks cannot drift apart.
README = os.path.join(ROOT, "README.md")
NOTES_FOOTER = os.path.join(ROOT, ".github", "release", "notes.md")
COMMANDS_MARK = "<!-- verify-commands -->"
COMMANDS_BLOCK = re.compile(r"<!-- verify-commands -->\n```\n(.*?)```\n<!-- /verify-commands -->", re.DOTALL)
COMMANDS_ALLOWED = (("gh", "attestation", "verify"), ("gh", "release", "verify-asset"))
# Stands for the version in those commands. A plain word, because a person
# pastes them into a shell, and there <version> would be a redirection.
VERSION_SLOT = "VERSION"

# The C runtime of Microsoft's compiler. .cargo/config.toml links it into the
# programs, because Windows does not ship it and a program that imports it does
# not start on a machine without the Visual C++ Redistributable. Asked of the
# released file, because a RUSTFLAGS variable would replace that setting without
# a word.
C_RUNTIME = re.compile(r"^((vcruntime|msvcp|concrt|vccorlib|vcomp)\d+d?(_[a-z0-9_]+)?|ucrtbased?|"
                       r"api-ms-win-crt-[a-z0-9-]+)\.dll$", re.IGNORECASE)
# Every variable Cargo reads compiler flags from. Any of them, even set to an
# empty string, replaces the flags in .cargo/config.toml.
FLAG_VARIABLES = re.compile(r"^(RUSTFLAGS|CARGO_ENCODED_RUSTFLAGS|CARGO_BUILD_RUSTFLAGS|"
                            r"CARGO_TARGET_[A-Z0-9_]+_RUSTFLAGS)$")

CHANGELOG = os.path.join(ROOT, "CHANGELOG.md")
VERSION_HEADING = re.compile(r"^## \[([^\]]+)\](.*)$")
DATED = re.compile(r"^ - \d{4}-\d{2}-\d{2}$")
LINK_DEFINITION = re.compile(r"^\[[^\]]+\]: \S+")


def say(text):
    print(text, flush=True)


# --------------------------------------------------------------------------- #
# what is being built
# --------------------------------------------------------------------------- #

@dataclasses.dataclass(frozen=True)
class Plan:
    release: bool        # a tag was pushed: the build is attested and a draft is opened
    tag: str
    version: str         # the tag without its v
    base: str            # the version of the workspace, the one the programs print
    prerelease: bool

    def sbom(self):
        return sbom_name(self.version)


def sbom_name(version):
    return "%s_%s.spdx.json" % (SBOM_STEM, version)


def is_candidate(tag):
    """A tag with a hyphen is a release candidate.

    The one rule, in every place that asks it: release.yml opens such a release
    as a pre-release, build_msi.py builds it no installer, phase B neither builds
    one nor uploads one, and phases C and D expect none on its page. Windows
    Installer reads only the three numbers of a version, so a candidate's
    installer would carry the release's own version."""
    return "-" in tag


def plan_of(event, ref_type, ref_name, run_number, workspace):
    """A pushed tag is a release. Anything else builds the same files under a
    version no release can carry."""
    release = event == "push" and ref_type == "tag"
    if release:
        tag = ref_name
    else:
        if not re.fullmatch(r"\d+", str(run_number)):
            raise Refused(["the run number %r is not a number" % run_number])
        tag = "v%s-dev.%s" % (workspace.version, run_number)
    version = contents.version_of_tag(tag, workspace)
    return Plan(release, tag, version, workspace.version, is_candidate(tag))


def platforms_of(archives):
    """One entry per platform, in the order archives.toml lists them."""
    seen = []
    for archive in archives:
        entry = {"os": archive.os, "arch": archive.arch, "target": archive.target,
                 "runner": archive.runner, "tried-on": archive.tried_on}
        if entry not in seen:
            seen.append(entry)
    return seen


def write_outputs(values, path):
    """Step outputs, one per line. A value with a line break would end the file
    format GitHub reads, so it is refused instead of written."""
    lines = []
    for key, value in values.items():
        text = str(value)
        if "\n" in text or "\r" in text:
            raise Refused(["the output %s has a line break in it" % key])
        lines.append("%s=%s" % (key, text))
    with open(path, "a", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(lines) + "\n")


def installer_platform(archives, installer):
    """The platform the installer is built for, as platforms_of gives it: the
    job that tries the installer runs where that platform's archives are built."""
    found = [p for p in platforms_of(archives) if (p["os"], p["arch"]) == (installer.os, installer.arch)]
    if len(found) != 1:
        raise Refused(["the installer is for %s %s, and archives.toml has %d such platforms"
                       % (installer.os, installer.arch, len(found))])
    return found[0]


def command_plan(args):
    plan = plan_of(args.event, args.ref_type, args.ref_name, args.run_number, contents.load_workspace())
    archives = contents.load_archives()
    installer = installer_platform(archives, contents.load_installer())
    outputs = {
        "release": "true" if plan.release else "false",
        "tag": plan.tag,
        "version": plan.version,
        "base": plan.base,
        "prerelease": "true" if plan.prerelease else "false",
        "sbom": plan.sbom(),
        "platforms": json.dumps(platforms_of(archives), separators=(",", ":")),
        "installer-os": installer["os"],
        "installer-runner": installer["runner"],
        "extension-runner": contents.load_extension().runner,
    }
    for key, value in outputs.items():
        say("%s = %s" % (key, value))
    if args.output:
        write_outputs(outputs, args.output)
    return 0


# --------------------------------------------------------------------------- #
# what has to be true before anything is built
# --------------------------------------------------------------------------- #

def capture(command, run=subprocess.run, cwd=None, **options):
    """A command's exit code and what it printed, read as UTF-8 on every system.
    A program that cannot be started answers 127 rather than raising, and one
    stopped after the `timeout` it was given answers 124."""
    try:
        return run(command, cwd=cwd, capture_output=True, text=True, encoding="utf-8", errors="replace", **options)
    except OSError as error:
        return subprocess.CompletedProcess(command, 127, "", str(error))
    except subprocess.TimeoutExpired as error:
        return subprocess.CompletedProcess(command, 124, "", str(error))


def gh(arguments, run=subprocess.run):
    """gh, with what it said kept whatever the exit code."""
    return capture(["gh"] + list(arguments), run)


def release_state(tag, run=subprocess.run):
    """missing, draft or published. A draft is visible only to a token that can
    write, so a read-only token answers missing for one."""
    done = gh(["release", "view", tag, "--json", "isDraft", "--jq", ".isDraft"], run)
    if done.returncode == 0:
        return "draft" if done.stdout.strip() == "true" else "published"
    if "release not found" in done.stderr.lower():
        return "missing"
    raise Refused(["gh could not say whether %s has a release:\n%s" % (tag, done.stderr.strip())])


def command_released(args):
    if release_state(args.tag) == "published":
        raise Refused(["%s is already a published release, and a published release cannot "
                       "change. Release the fix under a new version." % args.tag])
    say("%s has no published release" % args.tag)
    return 0


def verdict(runs):
    """What the runs of one workflow on one commit say: (done, answer).

    Only runs on main count, so a tag on a commit that never reached main has
    nothing to show. The newest of them decides, because a re-run replaces the
    answer of the run it repeats and a later scheduled run is a newer answer."""
    on_main = [r for r in runs if r.get("headBranch") == MAIN and r.get("event") in ("push", "schedule")]
    if not on_main:
        return True, "never ran on %s for this commit" % MAIN
    newest = max(on_main, key=lambda r: r.get("createdAt", ""))
    if newest.get("status") != "completed":
        return False, "still %s: %s" % (newest.get("status"), newest.get("url", ""))
    return True, newest.get("conclusion") or "no conclusion"


def runs_of(workflow, sha, run=subprocess.run):
    done = gh(["run", "list", "--workflow", workflow, "--commit", sha, "--limit", "50",
               "--json", "status,conclusion,event,headBranch,createdAt,url"], run)
    if done.returncode != 0:
        raise Refused(["gh could not list the runs of %s:\n%s" % (workflow, done.stderr.strip())])
    return json.loads(done.stdout or "[]")


def wait_for_green(sha, run=subprocess.run, sleep=time.sleep, clock=time.monotonic,
                   workflows=REQUIRED_WORKFLOWS, limit=WAIT_SECONDS):
    """Every required workflow concluded success on this commit, waiting while
    one of them still runs."""
    started = clock()
    while True:
        answers = {w: verdict(runs_of(w, sha, run)) for w in workflows}
        waiting = [w for w, (done, _) in answers.items() if not done]
        for workflow, (done, answer) in answers.items():
            say("  %-20s %s" % (workflow, answer))
        if not waiting:
            break
        if clock() - started > limit:
            raise Refused(["%s still running after %d minutes. Re-run this job when it ends."
                           % (", ".join(waiting), limit // 60)])
        say("waiting for %s" % ", ".join(waiting))
        sleep(POLL_SECONDS)
    red = ["%s: %s" % (w, a) for w, (_, a) in answers.items() if a != "success"]
    if red:
        raise Refused(["a release is built from a commit every required workflow passed on %s, "
                       "and on %s:" % (MAIN, sha)] + red)
    return answers


def command_green(args):
    wait_for_green(args.sha)
    say("every required workflow passed on %s" % args.sha)
    return 0


def changelog_section(text, version):
    """The problems with closing the changelog for this version, and the text
    of its section."""
    lines = text.splitlines()
    headings = [(i, VERSION_HEADING.match(line)) for i, line in enumerate(lines)]
    headings = [(i, m) for i, m in headings if m]
    problems = []
    unreleased = [i for i, m in headings if m.group(1) == "Unreleased"]
    if len(unreleased) != 1:
        problems.append("CHANGELOG.md needs exactly one ## [Unreleased] heading, and has %d" % len(unreleased))
    found = [(i, m) for i, m in headings if m.group(1) == version]
    if not found:
        problems.append("CHANGELOG.md has no section for %s. Move what is under [Unreleased] into "
                        "## [%s] - YYYY-MM-DD first." % (version, version))
    elif len(found) > 1:
        problems.append("CHANGELOG.md has %d sections for %s" % (len(found), version))
    elif not DATED.match(found[0][1].group(2)):
        problems.append("the section for %s has no date: it has to read ## [%s] - YYYY-MM-DD"
                        % (version, version))

    def body(start):
        after = [i for i, _ in headings if i > start]
        end = after[0] if after else len(lines)
        return [line for line in lines[start + 1:end] if not LINK_DEFINITION.match(line)]

    if len(unreleased) == 1:
        left = [line for line in body(unreleased[0]) if line.strip()]
        if left:
            problems.append("CHANGELOG.md still has %d line(s) under [Unreleased]. They would go out "
                            "undescribed. Move them into %s." % (len(left), version))
    section = ""
    if len(found) == 1:
        section = "\n".join(body(found[0][0])).strip("\n")
        if not section.strip():
            problems.append("the section for %s is empty" % version)
    return problems, section


def command_changelog(args):
    with open(args.changelog, encoding="utf-8") as handle:
        problems, section = changelog_section(handle.read(), args.version)
    if problems:
        raise Refused(problems)
    if args.notes:
        with open(NOTES_FOOTER, encoding="utf-8") as handle:
            footer = handle.read()
        contents.write(args.notes, release_notes(section, "v" + args.version, load_promise(), footer))
        say("wrote %s from the section for %s and %s" % (args.notes, args.version,
                                                         os.path.relpath(NOTES_FOOTER, ROOT)))
    say("CHANGELOG.md is closed for %s" % args.version)
    return 0


# --------------------------------------------------------------------------- #
# the bill of materials and the notices
# --------------------------------------------------------------------------- #

def notices_path(directory, archive, version):
    return os.path.join(directory, archive.name(version), contents.NOTICES_NAME)


def command_contents(args):
    """The SBOM and the notices of every archive, in one job, so that every
    archive carries notices written by the same code on the same system."""
    workspace = contents.load_workspace()
    plan_version = contents.version_of_tag(args.tag, workspace)
    sbom = os.path.join(args.out, "sbom", sbom_name(plan_version))
    if contents.main(["sbom", "--tag", args.tag, "--out", sbom]) != 0:
        return 1
    for archive in contents.load_archives():
        out = notices_path(os.path.join(args.out, "notices"), archive, plan_version)
        if contents.main(["notices", "--tag", args.tag, "--program", archive.program,
                          "--os", archive.os, "--out", out]) != 0:
            return 1
    return 0


# --------------------------------------------------------------------------- #
# building
# --------------------------------------------------------------------------- #

def archives_for(os_name, archives=None):
    found = [a for a in (archives or contents.load_archives()) if a.os == os_name]
    if not found:
        raise Refused(["archives.toml has no platform %r" % os_name])
    return found


def build_commands(archives):
    """One cargo build per program. One invocation naming both packages would
    build each with the features of both, and the bill of materials, which asks
    Cargo about each program alone, would describe a different program."""
    return [["cargo", "build", "--release", "--locked", "--target", a.target, "-p", a.package]
            for a in archives]


def build_environment(archives, environ):
    """The environment cargo is given: refused when it carries compiler flags,
    and told the oldest macOS where there is one."""
    flags = sorted(name for name in environ if FLAG_VARIABLES.match(name))
    if flags:
        raise Refused(["%s is set. Cargo would read it in place of the flags in .cargo/config.toml, "
                       "and on Windows the programs would then need the Visual C++ runtime to "
                       "start." % ", ".join(flags)])
    built = dict(environ)
    minimum = {a.minimum_os for a in archives if a.minimum_os}
    if len(minimum) > 1:
        raise Refused(["one platform with two minimum versions: %s" % ", ".join(sorted(minimum))])
    if minimum:
        built["MACOSX_DEPLOYMENT_TARGET"] = minimum.pop()
    return built


def command_build(args):
    archives = archives_for(args.os)
    environment = build_environment(archives, os.environ)
    for command in build_commands(archives):
        say("+ " + " ".join(command))
        if subprocess.run(command, cwd=ROOT, env=environment).returncode != 0:
            raise Refused(["%s failed" % " ".join(command)])
    return 0


# --------------------------------------------------------------------------- #
# packing
# --------------------------------------------------------------------------- #

@dataclasses.dataclass(frozen=True)
class Entry:
    name: str            # the path inside the archive, with forward slashes
    kind: str            # file, directory or link
    mode: int
    data: bytes = b""
    target: str = ""     # what a link points at, relative to where it stands


def program_file(archive):
    return archive.program + (".exe" if archive.os == "windows" else "")


def info_plist(archive, base, icon):
    """The bundle's description. Version strings are the version of the
    workspace: macOS reads them as up to three numbers, and a suffix such as
    -rc.1 is not one."""
    return plistlib.dumps({
        "CFBundleDevelopmentRegion": "en",
        "CFBundleExecutable": archive.program,
        "CFBundleIconFile": os.path.splitext(os.path.basename(icon))[0],
        "CFBundleIdentifier": archive.bundle_id,
        "CFBundleInfoDictionaryVersion": "6.0",
        "CFBundleName": archive.program,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": base,
        "CFBundleVersion": base,
        "LSMinimumSystemVersion": archive.minimum_os,
        "NSHighResolutionCapable": True,
    }, fmt=plistlib.FMT_XML, sort_keys=True)


def entries_of(archive, base, program, notices, root=ROOT):
    """Everything an archive holds, in the order it is written."""
    entries = []
    name = program_file(archive)
    if archive.os == contents.MACOS:
        # The program inside a bundle, and a link to it beside the bundle so
        # that a person still types ./nkb. A copy in place of the link would be
        # refused by macOS, because the signature covers the bundle and not the
        # file, so only a real link is ever written.
        app = name + ".app"
        icon = archive.packaged[0]
        icon_bytes = read_bytes(os.path.join(root, icon))
        entries += [
            Entry(app, "directory", 0o755),
            Entry(app + "/Contents", "directory", 0o755),
            Entry(app + "/Contents/Info.plist", "file", 0o644, info_plist(archive, base, icon)),
            Entry(app + "/Contents/MacOS", "directory", 0o755),
            Entry(app + "/Contents/MacOS/" + name, "file", 0o755, program),
            Entry(app + "/Contents/Resources", "directory", 0o755),
            Entry(app + "/Contents/Resources/" + os.path.basename(icon), "file", 0o644, icon_bytes),
            Entry(name, "link", 0o755, target=app + "/Contents/MacOS/" + name),
        ]
    else:
        entries.append(Entry(name, "file", 0o755, program))
    for beside in BESIDE:
        entries.append(Entry(beside, "file", 0o644, read_bytes(os.path.join(root, beside))))
    entries.append(Entry(contents.NOTICES_NAME, "file", 0o644, notices))
    return sorted(entries, key=lambda e: e.name)


def expected_names(archive, signed=False):
    """What a person finds after unpacking: every file and link, no directories.
    A signed macOS bundle also holds the seal of its resources and the
    notarisation ticket, and nothing else that the unsigned one does not."""
    name = program_file(archive)
    names = [name] + list(BESIDE) + [contents.NOTICES_NAME]
    if archive.os == contents.MACOS:
        app = name + ".app/Contents/"
        names += [app + "Info.plist", app + "MacOS/" + name,
                  app + "Resources/" + os.path.basename(archive.packaged[0])]
        if signed:
            names += [name + ".app/" + added for added in SIGNED_FILES]
    return sorted(names)


def read_bytes(path):
    with open(path, "rb") as handle:
        return handle.read()


def write_archive(path, archive_format, entries, epoch):
    """The same entries and the same time give the same archive: entries in name
    order, no owner, every time the commit's. Written whole or not at all.

    The same CONTENT on any system, and the same BYTES from the same Python.
    Measured on 2026-10-09: a tar.gz packed on a Linux or a macOS runner and
    packed again here from what it holds is the same tar with the same gzip
    header, and a different deflate stream, because the Python for Windows
    compresses with zlib-ng and the others with zlib. A zip packed on the
    Windows runner came out byte for byte the same."""
    temporary = path + ".partial"
    try:
        write_entries(temporary, archive_format, entries, epoch)
    except BaseException:
        if os.path.exists(temporary):
            os.remove(temporary)
        raise
    os.replace(temporary, path)


def write_entries(temporary, archive_format, entries, epoch):
    if archive_format == "zip":
        stamp = time.gmtime(max(epoch, 315532800))[:6]   # a zip cannot say a time before 1980
        with zipfile.ZipFile(temporary, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as out:
            for entry in entries:
                if entry.kind != "file":
                    raise Refused(["a zip here holds files only, and %s is a %s" % (entry.name, entry.kind)])
                info = zipfile.ZipInfo(entry.name, date_time=stamp)
                info.compress_type = zipfile.ZIP_DEFLATED
                info.create_system = 3
                info.external_attr = (0o100000 | entry.mode) << 16
                out.writestr(info, entry.data)
    elif archive_format == "tar.gz":
        with open(temporary, "wb") as raw:
            with gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=epoch, compresslevel=9) as packed:
                with tarfile.open(fileobj=packed, mode="w", format=tarfile.USTAR_FORMAT) as out:
                    for entry in entries:
                        info = tarfile.TarInfo(entry.name)
                        info.mtime = epoch
                        info.mode = entry.mode
                        info.uid = info.gid = 0
                        info.uname = info.gname = ""
                        if entry.kind == "directory":
                            info.type = tarfile.DIRTYPE
                            out.addfile(info)
                        elif entry.kind == "link":
                            info.type = tarfile.SYMTYPE
                            info.linkname = entry.target
                            out.addfile(info)
                        else:
                            info.size = len(entry.data)
                            out.addfile(info, io.BytesIO(entry.data))
    else:
        raise Refused(["no archive format %r" % archive_format])


def format_of(path):
    for archive_format in ("zip", "tar.gz"):
        if path.endswith("." + archive_format):
            return archive_format
    raise Refused(["%s is neither a zip nor a tar.gz" % os.path.basename(path)])


def zip_entries(path):
    """The entries of a zip this script packed, and the times they carry."""
    entries, times = [], set()
    with zipfile.ZipFile(path) as packed:
        for info in packed.infolist():
            mode = (info.external_attr >> 16) & 0o7777
            if info.is_dir() or not mode:
                raise Refused(["%s holds %s, which is not a file with a mode" % (os.path.basename(path), info.filename)])
            entries.append(Entry(info.filename, "file", mode, packed.read(info)))
            times.add(calendar.timegm(info.date_time + (0, 0, 0)))
    return entries, times


def tar_entries(path):
    """The entries of a tar.gz this script packed, and the times they carry."""
    entries, times = [], set()
    with tarfile.open(path, "r:gz") as packed:
        for member in packed.getmembers():
            times.add(member.mtime)
            mode = member.mode & 0o7777
            if member.isdir():
                entries.append(Entry(member.name, "directory", mode))
            elif member.issym():
                entries.append(Entry(member.name, "link", mode, target=member.linkname))
            elif member.isreg():
                entries.append(Entry(member.name, "file", mode, packed.extractfile(member).read()))
            else:
                raise Refused(["%s holds %s, which is neither a file, a directory nor a link"
                               % (os.path.basename(path), member.name)])
    return entries, times


def read_archive(path):
    """What an archive this script packed holds, and the time its entries carry.

    The reverse of write_archive. An archive read and written again unchanged
    holds the same entries, and by the same Python is the same bytes, so a
    signed program can go back into its archive and nothing else in it moves.
    An archive this script would not have written is refused rather than read
    loosely: a stray kind of entry, or entries of different times, is not ours."""
    archive_format = format_of(path)
    entries, times = zip_entries(path) if archive_format == "zip" else tar_entries(path)
    if len(times) != 1:
        raise Refused(["%s holds entries of %d different times, and this script writes one"
                       % (os.path.basename(path), len(times))])
    return archive_format, sorted(entries, key=lambda e: e.name), times.pop()


def commit_epoch(root=ROOT, environ=os.environ):
    """The time every entry of an archive carries: when the commit was made.
    SOURCE_DATE_EPOCH, the convention of reproducible builds, says it where
    there is no repository to ask, such as a machine that repacks a signed
    program."""
    given = environ.get("SOURCE_DATE_EPOCH")
    if given is not None:
        if not given.isdigit():
            raise Refused(["SOURCE_DATE_EPOCH is %r, and it has to be seconds since 1970" % given])
        return int(given)
    done = capture(["git", "log", "-1", "--format=%ct"], cwd=root)
    if done.returncode != 0 or not done.stdout.strip().isdigit():
        raise Refused(["git cannot say when HEAD was committed:\n%s" % done.stderr.strip()])
    return int(done.stdout.strip())


def built_program(archive, root=ROOT, environ=os.environ):
    """Where cargo put the program: under target/ unless CARGO_TARGET_DIR moved it."""
    target_dir = os.path.join(root, environ.get("CARGO_TARGET_DIR") or "target")
    return os.path.join(target_dir, archive.target, "release", program_file(archive))


def command_pack(args):
    workspace = contents.load_workspace()
    version = contents.version_of_tag(args.tag, workspace)
    epoch = commit_epoch()
    os.makedirs(args.out, exist_ok=True)
    for archive in archives_for(args.os):
        program = built_program(archive)
        notices = notices_path(args.notices, archive, version)
        missing = [p for p in (program, notices) if not os.path.isfile(p)]
        if missing:
            raise Refused(["%s cannot be packed without %s" % (archive.name(version), ", ".join(missing))])
        entries = entries_of(archive, workspace.version, read_bytes(program), read_bytes(notices))
        path = os.path.join(args.out, archive.name(version))
        write_archive(path, archive.format, entries, epoch)
        say("packed %s: %s" % (archive.name(version), ", ".join(e.name for e in entries if e.kind != "directory")))
    return 0


# --------------------------------------------------------------------------- #
# running what was built, from where an archive puts it
# --------------------------------------------------------------------------- #

def unpacked_names(directory):
    """Every file and link under a directory, as the archive names them."""
    names = []
    for base, dirs, files in os.walk(directory):
        for name in files + [d for d in dirs if os.path.islink(os.path.join(base, d))]:
            names.append(os.path.relpath(os.path.join(base, name), directory).replace(os.sep, "/"))
    return sorted(names)


def dlls_imported_by(path):
    """The libraries a Windows program asks the loader for, read out of its
    import table and its delay-load table."""
    data = read_bytes(path)

    def u16(at):
        return struct.unpack_from("<H", data, at)[0]

    def u32(at):
        return struct.unpack_from("<I", data, at)[0]

    if data[:2] != b"MZ" or data[u32(0x3C):u32(0x3C) + 4] != b"PE\0\0":
        raise Refused(["%s is not a Windows program" % path])
    header = u32(0x3C) + 4
    count, optional_size = u16(header + 2), u16(header + 16)
    optional = header + 20
    magic = u16(optional)
    if magic not in (0x10B, 0x20B):
        raise Refused(["%s has an optional header this does not read: %#x" % (path, magic)])
    directories = optional + (96 if magic == 0x10B else 112)
    entries = u32(directories - 4)
    sections = []
    for index in range(count):
        at = optional + optional_size + 40 * index
        sections.append((u32(at + 12), max(u32(at + 8), u32(at + 16)), u32(at + 20)))

    def offset(rva):
        for start, size, raw in sections:
            if start <= rva < start + size:
                return raw + rva - start
        raise Refused(["%s points at %#x, which no section holds" % (path, rva)])

    def text_at(rva):
        at = offset(rva)
        return data[at:data.index(b"\0", at)].decode("ascii")

    names = []
    for index, size, name_at in ((1, 20, 12), (13, 32, 4)):
        if index >= entries or not u32(directories + 8 * index):
            continue
        at = offset(u32(directories + 8 * index))
        while any(data[at:at + size]):
            names.append(text_at(u32(at + name_at)))
            at += size
    return names


def c_runtime_in(names):
    return sorted(n for n in names if C_RUNTIME.match(n))


def tried_programs(archive, base, directory, packs, run=subprocess.run, signed=False, start=True):
    """Problems found by running what an archive holds, from where it holds it.
    Phase A asks it of the build, and phase D of the signed files on the page.
    Without `start` everything but the program itself is asked, for a machine
    that cannot start it."""
    problems = []
    found = unpacked_names(directory)
    wanted = expected_names(archive, signed)
    if found != wanted:
        problems.append("%s holds %s, and should hold %s" % (archive.program, found, wanted))
        return problems
    program = os.path.join(directory, program_file(archive))
    if archive.os == contents.MACOS:
        target = os.readlink(program) if os.path.islink(program) else ""
        if not target or os.path.isabs(target) or not target.startswith(program_file(archive) + ".app/"):
            problems.append("%s beside the bundle is not a relative link into it: %r" % (archive.program, target))
        plist = os.path.join(directory, program_file(archive) + ".app", "Contents", "Info.plist")
        lint = capture(["plutil", "-lint", plist], run)
        if lint.returncode != 0:
            problems.append("plutil does not accept the Info.plist of %s: %s" % (archive.program, lint.stdout + lint.stderr))
    if archive.os != "windows" and not os.access(program, os.X_OK):
        problems.append("%s is not executable after unpacking" % archive.program)
    if archive.os == "windows":
        runtime = c_runtime_in(dlls_imported_by(program))
        if runtime:
            problems.append("%s imports %s, so it would not start on a Windows without the Visual C++ "
                            "Redistributable. Something replaced the flags in .cargo/config.toml."
                            % (archive.program, ", ".join(runtime)))
    if archive.package == "nkb-cli" and start:
        problems += tried_command_line(program, base, packs, run)
    return problems


def tried_command_line(program, base, packs, run):
    """The contract other people's pipelines depend on, asked of the shipped file."""
    problems = []

    def ask(*arguments):
        return capture([program] + list(arguments), run)

    version = ask("--version")
    if version.returncode != 0 or version.stdout.strip() != "nkb %s" % base:
        problems.append("nkb --version printed %r, and the workspace is %s" % (version.stdout.strip(), base))
    if ask("packs").returncode != 0:
        problems.append("nkb packs failed")
    for pack in packs:
        name = os.path.splitext(os.path.basename(pack))[0]
        if ask("lint", pack).returncode != 0:
            problems.append("%s does not pass nkb lint" % pack)
        emitted = ask("emit", name, "--format", "json")
        if emitted.returncode != 0 or not emitted.stdout.strip():
            problems.append("nkb emit %s printed nothing" % name)
    return problems + tried_assistant_server(program, base, run)


#: The conversations the tests of `nkb mcp` keep. crates/nkb-cli/tests/mcp_conversations.rs says how they are written.
CONVERSATIONS = os.path.join("crates", "nkb-cli", "tests", "mcp")
#: The first line of a conversation with a person who has not allowed assistants.
NOT_ALLOWED = "# assistants: not allowed"
#: Where the program looks for its settings, one name for each system.
SETTINGS_PLACES = ("APPDATA", "HOME", "XDG_CONFIG_HOME")
#: The server ends with its input, in well under a second. One that does not would hold the job until it is cut off.
SERVER_SECONDS = 60


def kept_conversations(base, root=ROOT):
    """(file, whether assistants are allowed in it, what is sent, the answers) of every conversation, with the version
    the program says."""
    kept = []
    for name in sorted(os.listdir(os.path.join(root, CONVERSATIONS))):
        with open(os.path.join(root, CONVERSATIONS, name), encoding="utf-8") as handle:
            lines = handle.read().replace("@VERSION@", base).split("\n")
        kept.append((name, NOT_ALLOWED not in lines, "".join(line[2:] + "\n" for line in lines if line.startswith("> ")),
                     [line[2:] for line in lines if line.startswith("< ")]))
    return kept


def tried_assistant_server(program, base, run, root=ROOT):
    """`nkb mcp` as an assistant app starts it: the shipped file has to answer the kept conversations word for word,
    and end when its input does."""
    problems = []
    kept = kept_conversations(base, root)
    if not any(answers for _, _, _, answers in kept):
        problems.append("%s keeps no conversation, so nkb mcp was not asked anything" % CONVERSATIONS)
    for name, allowed, sent, answers in kept:
        # From a file, because a text given to `run` on Windows gets the line ends of Windows, and the server counts bytes.
        with tempfile.TemporaryDirectory() as settings, tempfile.TemporaryFile() as conversation:
            person = {**os.environ, **dict.fromkeys(SETTINGS_PLACES, settings)}
            if allowed and capture([program, "mcp", "allow"], run, env=person).returncode != 0:
                problems.append("nkb mcp allow failed, so %s was not held" % name)
                continue
            conversation.write(sent.encode("utf-8"))
            conversation.seek(0)
            server = capture([program, "mcp"], run, stdin=conversation, timeout=SERVER_SECONDS, env=person)
        said = server.stdout.split("\n")[:-1]
        if server.returncode != 0:
            problems.append("nkb mcp ended with %d after %s: %s" % (server.returncode, name, server.stderr.strip()[-300:]))
        elif said != answers:
            at = next((n for n, (one, other) in enumerate(zip(said, answers)) if one != other), min(len(said), len(answers)))
            problems.append("nkb mcp gave %d answers to %s and the tests keep %d. Answer %d is not the kept one: %s"
                            % (len(said), name, len(answers), at + 1, "".join(said[at:at + 1])[:300]))
    return problems


def glibc_needed(program, run=subprocess.run):
    """The newest glibc a Linux program asks for, which is the oldest glibc it
    starts on. Built on Ubuntu 24.04 the palette asked for 2.39, measured on
    2026-10-09, which is why Linux is built on the oldest image GitHub offers."""
    symbols = capture(["objdump", "-T", program], run)
    if symbols.returncode != 0:
        return None
    versions = re.findall(r"GLIBC_(\d+(?:\.\d+)+)", symbols.stdout)
    if not versions:
        return None
    return max(versions, key=lambda v: tuple(int(n) for n in v.split(".")))


def command_try(args):
    workspace = contents.load_workspace()
    version = contents.version_of_tag(args.tag, workspace)
    packs = sorted(os.path.join(ROOT, "packs", n) for n in os.listdir(os.path.join(ROOT, "packs"))
                   if n.endswith(".toml"))
    problems = []
    for archive in archives_for(args.os):
        directory = os.path.join(args.unpacked, archive.name(version))
        if not os.path.isdir(directory):
            problems.append("%s was not unpacked into %s" % (archive.name(version), directory))
            continue
        start = archive.tried_on == archive.runner
        found = tried_programs(archive, workspace.version, directory, packs, start=start)
        problems += found
        if not found:
            say("ran %s from the unpacked archive" % archive.name(version) if start else
                "%s holds what it should. This machine cannot start it, so phase B starts it on the "
                "Mac that signs it" % archive.name(version))
        if not found and archive.os == "linux":
            needed = glibc_needed(os.path.join(directory, program_file(archive)))
            say("  %s starts on glibc %s or newer" % (archive.program, needed) if needed else
                "  objdump could not say which glibc %s needs" % archive.program)
    if problems:
        raise Refused(problems)
    return 0


# --------------------------------------------------------------------------- #
# the browser extension
# --------------------------------------------------------------------------- #
#
# The release builds the extension's archives FROM the source file it
# publishes beside them, in a folder of its own, and then once more in another
# folder, and refuses archives that differ. So the source is what a store's
# review needs to build the same archives, and nothing of the repository the
# release ran in slips into them unseen. addons.mozilla.org builds the Firefox
# archive again from that source and refuses it when anything differs.

EXTENSION_BUILD = os.path.join("extension", "build.py")
EXTENSION_GUIDE = "EXTENSION-BUILD.md"
TOOLCHAIN_FILE = "rust-toolchain.toml"
EXTENSION_BESIDE = ("LICENSE", contents.NOTICES_NAME)


def locked_version(crate, root=ROOT):
    """The one version Cargo.lock holds of a crate."""
    lock = contents.read_toml(os.path.join(root, "Cargo.lock"))
    versions = {p["version"] for p in lock.get("package", []) if p.get("name") == crate}
    if len(versions) != 1:
        raise Refused(["Cargo.lock holds %d versions of %s, not one" % (len(versions), crate)])
    return versions.pop()


def rust_release(run=subprocess.run, cwd=None):
    """The release of the Rust in use, which the source pins. Only a stable
    release has a number a person can install again years later."""
    done = capture(["rustc", "-vV"], run=run, cwd=cwd)
    found = re.search(r"^release: (\S+)$", done.stdout, re.MULTILINE)
    if done.returncode != 0 or not found:
        raise Refused(["rustc -vV did not say its release:\n%s" % (done.stderr or done.stdout).strip()])
    if not re.fullmatch(r"\d+\.\d+\.\d+", found.group(1)):
        raise Refused(["the Rust in use is %s, and the extension is released from a stable Rust, "
                       "whose number a store's review can install" % found.group(1)])
    return found.group(1)


def extension_entries(folder, notices, root=ROOT):
    """Everything a browser's archive holds: the folder extension/build.py
    wrote, with the program's licence and the notices beside it, as in the
    programs' archives."""
    entries = []
    for directory, folders, files in os.walk(folder):
        folders.sort()
        for file in sorted(files):
            path = os.path.join(directory, file)
            name = os.path.relpath(path, folder).replace(os.sep, "/")
            entries.append(Entry(name, "file", 0o644, read_bytes(path)))
    names = {e.name for e in entries}
    if "manifest.json" not in names:
        raise Refused(["%s holds no manifest.json, so it is no extension" % folder])
    taken = sorted(names & set(EXTENSION_BESIDE))
    if taken:
        raise Refused(["%s already holds %s, which the archive puts beside the extension"
                       % (folder, ", ".join(taken))])
    entries.append(Entry("LICENSE", "file", 0o644, read_bytes(os.path.join(root, "LICENSE"))))
    entries.append(Entry(contents.NOTICES_NAME, "file", 0o644, notices))
    return sorted(entries, key=lambda e: e.name)


def command_extension(args):
    """The two browsers' archives, built from the tree this script stands in:
    a checkout, or the source file of a release unpacked."""
    workspace = contents.load_workspace()
    version = contents.version_of_tag(args.tag, workspace)
    epoch = commit_epoch()
    extension = contents.load_extension()
    say("Rust %s, wasm-bindgen %s, every file dated %s"
        % (rust_release(cwd=ROOT), locked_version("wasm-bindgen"),
           time.strftime("%Y-%m-%d %H:%M:%S UTC", time.gmtime(epoch))))
    os.makedirs(args.out, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="nkb-extension-build-") as work:
        notices = {}
        for archive in extension.archives():
            path = notices_path(os.path.join(work, "notices"), archive, version)
            if contents.main(["notices", "--tag", args.tag, "--program", archive.program,
                              "--os", archive.os, "--out", path]) != 0:
                return 1
            notices[archive.os] = read_bytes(path)
        built = os.path.join(work, "build")
        sys.stdout.flush()   # what was said so far comes before what the build says
        done = subprocess.run([sys.executable, os.path.join(ROOT, EXTENSION_BUILD), "--out", built], cwd=ROOT)
        if done.returncode != 0:
            raise Refused(["%s stopped with %d" % (EXTENSION_BUILD, done.returncode)])
        for archive in extension.archives():
            entries = extension_entries(os.path.join(built, archive.os), notices[archive.os])
            write_archive(os.path.join(args.out, archive.name(version)), archive.format, entries, epoch)
            say("packed %s: %d files" % (archive.name(version), len(entries)))
    return 0


def tree_entries(root=ROOT, run=subprocess.run):
    """The files of the commit checked out, as git holds them: the bytes of
    the commit, not of a working tree that may have moved on."""
    try:
        done = run(["git", "archive", "--format=tar", "HEAD"], cwd=root, capture_output=True)
    except OSError as error:
        raise Refused(["git could not be started: %s" % error]) from None
    if done.returncode != 0:
        raise Refused(["git archive failed:\n%s" % done.stderr.decode("utf-8", "replace").strip()])
    entries = []
    with tarfile.open(fileobj=io.BytesIO(done.stdout), mode="r:") as packed:
        for member in packed.getmembers():
            if member.isdir() or member.type == tarfile.XGLTYPE:
                continue
            if not member.isreg():
                raise Refused(["the commit holds %s, which is not a plain file. The source of the "
                               "extension holds files alone" % member.name])
            mode = 0o755 if member.mode & 0o111 else 0o644
            entries.append(Entry(member.name, "file", mode, packed.extractfile(member).read()))
    return entries


def toolchain_text(release):
    return ('# Written into the source of the extension by release.py: the Rust the\n'
            '# release built it with, which rustup then uses in this folder.\n'
            '[toolchain]\n'
            'channel = "%s"\n'
            'profile = "minimal"\n'
            'targets = ["wasm32-unknown-unknown"]\n' % release)


def extension_guide(extension, tag, version, commit, epoch, release, bindgen):
    """What a store's review reads first in the source: how to build the
    extension from it and get the archives it was sent."""
    firefox, chrome = ("%s_%s_%s.zip" % (extension.name, version, browser) for browser in ("firefox", "chrome"))
    return "\n".join([
        "# Building the browser extension from this source",
        "",
        "This is the source of the Naughty Keyboard browser extension %s: the files of" % version,
        "the repository at %s, commit %s." % (tag, commit),
        "The commands below build the two archives the release holds from it:",
        "",
        "- `%s`, the one addons.mozilla.org gets," % firefox,
        "- `%s`, the one the Chrome Web Store and Microsoft Edge Add-ons get." % chrome,
        "",
        "## The machine",
        "",
        "The release builds them on Ubuntu 24.04 on ARM64, the machine addons.mozilla.org",
        "builds on unless told otherwise. On another processor the same commands build",
        "an extension that works the same and differs in its bytes, because the compiler",
        "names the processor it ran on inside what it writes.",
        "",
        "## The tools",
        "",
        "Python 3, a linker for the build scripts of some crates, Rust %s with its" % release,
        "WebAssembly target, and wasm-bindgen %s:" % bindgen,
        "",
        "    sudo apt-get install --yes build-essential curl python3",
        "    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none",
        "    . \"$HOME/.cargo/env\"",
        "    rustup toolchain install %s --profile minimal --target wasm32-unknown-unknown" % release,
        "    cargo install wasm-bindgen-cli --version %s --locked" % bindgen,
        "",
        "`%s` in this folder makes Cargo use that Rust here." % TOOLCHAIN_FILE,
        "",
        "## The build",
        "",
        "In this folder:",
        "",
        "    SOURCE_DATE_EPOCH=%d python3 .github/scripts/release.py extension --tag %s --out dist" % (epoch, tag),
        "",
        "It downloads the crates `Cargo.lock` names from crates.io, builds the WebAssembly",
        "module, writes the folder of each browser, checks both and packs them into `dist/`,",
        "with the program's licence and the notices of what it contains beside them.",
        "SOURCE_DATE_EPOCH is the time of the commit, which every file in an archive",
        "carries. `extension/README.md` says what the extension is made of.",
        "",
    ])


def source_entries(tree, prefix, guide, toolchain):
    """The source file of the extension: the whole commit in one folder, and
    the two files written for it."""
    names = {e.name for e in tree}
    taken = sorted(names & {EXTENSION_GUIDE, TOOLCHAIN_FILE})
    if taken:
        raise Refused(["the commit already holds %s, which the source of the extension writes itself"
                       % ", ".join(taken)])
    entries = [Entry("%s/%s" % (prefix, e.name), e.kind, e.mode, e.data) for e in tree]
    entries.append(Entry("%s/%s" % (prefix, EXTENSION_GUIDE), "file", 0o644, guide.encode("utf-8")))
    entries.append(Entry("%s/%s" % (prefix, TOOLCHAIN_FILE), "file", 0o644, toolchain.encode("utf-8")))
    return sorted(entries, key=lambda e: e.name)


def command_extension_source(args):
    workspace = contents.load_workspace()
    version = contents.version_of_tag(args.tag, workspace)
    extension = contents.load_extension()
    epoch = commit_epoch()
    release = rust_release(cwd=ROOT)
    guide = extension_guide(extension, args.tag, version, contents.commit_of(), epoch, release,
                            locked_version("wasm-bindgen"))
    entries = source_entries(tree_entries(), "%s-%s" % (extension.name, version), guide, toolchain_text(release))
    os.makedirs(args.out, exist_ok=True)
    path = os.path.join(args.out, extension.source_name(version))
    write_archive(path, "tar.gz", entries, epoch)
    say("packed %s: %d files, %d KB, with Rust %s" % (os.path.basename(path), len(entries),
                                                      os.path.getsize(path) // 1024, release))
    return 0


def unpack_source(entries, prefix, into):
    """Writes the source's files under `into` and returns the folder of the
    tree. A name outside the one folder is refused before anything is written."""
    problems = []
    for entry in entries:
        parts = entry.name.split("/")
        if parts[0] != prefix or len(parts) < 2 or any(p in ("", ".", "..") for p in parts) or entry.kind != "file":
            problems.append("the source holds %s %s, outside the one folder %s or not a file"
                            % (entry.kind, entry.name, prefix))
    if problems:
        raise Refused(problems)
    for entry in entries:
        path = os.path.join(into, *entry.name.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as handle:
            handle.write(entry.data)
        os.chmod(path, entry.mode)
    return os.path.join(into, prefix)


def archive_differences(one, two):
    """What two archives of the same name hold differently, by file."""
    _, first, _ = read_archive(one)
    _, second, _ = read_archive(two)
    a = {e.name: e.data for e in first}
    b = {e.name: e.data for e in second}
    found = ["only in one: %s" % n for n in sorted(set(a) ^ set(b))]
    found += ["differs: %s" % n for n in sorted(set(a) & set(b)) if a[n] != b[n]]
    return found or ["the same files, packed into different bytes"]


def command_extension_from_source(args):
    """Builds the browsers' archives from the source file in --dir, in a
    folder of their own, and puts them beside it, or with --compare holds them
    to the archives already there."""
    version = contents.version_of_tag(args.tag, contents.load_workspace())
    extension = contents.load_extension()
    prefix = "%s-%s" % (extension.name, version)
    source = os.path.join(args.dir, extension.source_name(version))
    if not os.path.isfile(source):
        raise Refused(["%s holds no %s to build from" % (args.dir, extension.source_name(version))])
    _, entries, epoch = read_archive(source)
    with tempfile.TemporaryDirectory(prefix="nkb-extension-source-") as work:
        tree = unpack_source(entries, prefix, os.path.join(work, "unpacked"))
        toolchain = contents.read_toml(os.path.join(tree, TOOLCHAIN_FILE))["toolchain"]
        installed = capture(["rustup", "toolchain", "install", toolchain["channel"], "--profile", "minimal",
                             "--target", "wasm32-unknown-unknown"], cwd=tree)
        if installed.returncode != 0:
            raise Refused(["rustup could not install Rust %s:\n%s" % (toolchain["channel"], installed.stderr.strip())])
        environment = {k: v for k, v in os.environ.items() if k not in ("CARGO_TARGET_DIR", "RUSTUP_TOOLCHAIN")}
        environment["SOURCE_DATE_EPOCH"] = str(epoch)
        built = os.path.join(work, "dist")
        say("Rust %s installed. Building in %s" % (toolchain["channel"], tree))
        done = subprocess.run([sys.executable, os.path.join(tree, ".github", "scripts", "release.py"), "extension",
                               "--tag", args.tag, "--out", built], cwd=tree, env=environment)
        if done.returncode != 0:
            raise Refused(["the extension did not build from %s" % os.path.basename(source)])
        names = [a.name(version) for a in extension.archives()]
        if sorted(os.listdir(built)) != sorted(names):
            raise Refused(["the build from the source wrote %s, and not %s" % (sorted(os.listdir(built)), names)])
        problems = []
        for name in names:
            beside = os.path.join(args.dir, name)
            if not args.compare:
                if os.path.exists(beside):
                    problems.append("%s already holds %s, and a build from the source does not replace it"
                                    % (args.dir, name))
                else:
                    write_bytes_whole(beside, read_bytes(os.path.join(built, name)))
            elif not os.path.isfile(beside):
                problems.append("%s holds no %s to compare with" % (args.dir, name))
            elif read_bytes(beside) != read_bytes(os.path.join(built, name)):
                problems.append("%s built from %s is not the one in %s: %s" % (
                    name, os.path.basename(source), args.dir,
                    ", ".join(archive_differences(beside, os.path.join(built, name)))))
        if problems:
            raise Refused(problems)
        say("built %s %sfrom %s" % (" and ".join(names), "again, byte for byte the same, " if args.compare else "",
                                     os.path.basename(source)))
    return 0


def write_bytes_whole(path, data):
    temporary = path + ".partial"
    with open(temporary, "wb") as handle:
        handle.write(data)
    os.replace(temporary, path)


# --------------------------------------------------------------------------- #
# handing the build over, and the draft
# --------------------------------------------------------------------------- #

def handover_names(tag, archives=None):
    version = contents.version_of_tag(tag, contents.load_workspace())
    programs = [a.name(version) for a in (archives or contents.load_archives())]
    return sorted(programs + contents.load_extension().file_names(version) + [sbom_name(version)])


def command_handover(args):
    wanted = handover_names(args.tag)
    found = sorted(os.listdir(args.dir))
    missing = sorted(set(wanted) - set(found))
    extra = sorted(set(found) - set(wanted))
    if missing or extra:
        raise Refused(["the build to hand over is not what archives.toml lists"] +
                      ["missing: %s" % n for n in missing] + ["not listed: %s" % n for n in extra])
    say("the build holds the %d files archives.toml lists" % len(wanted))
    return 0


def draft_command(tag, notes, prerelease):
    """An EMPTY draft. The archives are signed after this and uploaded then, and
    an unsigned program on a release page is a program somebody downloads."""
    command = ["release", "create", tag, "--draft", "--verify-tag", "--title", tag, "--notes-file", notes]
    if prerelease:
        command.append("--prerelease")
    return command


def open_draft(tag, notes, run=subprocess.run):
    state = release_state(tag, run)
    if state == "published":
        raise Refused(["%s is already published, and this run built it again. Nothing was "
                       "opened." % tag])
    if state == "draft":
        say("the draft of %s is already open and is left as it is" % tag)
        return state
    done = gh(draft_command(tag, notes, is_candidate(tag)), run)
    if done.returncode != 0:
        raise Refused(["gh could not open the draft of %s:\n%s" % (tag, done.stderr.strip())])
    say("opened %s as an empty draft" % tag)
    return state


def command_draft(args):
    open_draft(args.tag, args.notes)
    return 0


# --------------------------------------------------------------------------- #
# what a release page holds, and what it tells a person to run
# --------------------------------------------------------------------------- #

def provenance_bundle_name(version):
    """The statement phase A made about the unsigned build. It still describes,
    byte for byte, every file nothing signed."""
    return "%s_%s.provenance.sigstore.json" % (SBOM_STEM, version)


def sbom_bundle_name(version):
    """The statement phase C made about what the signed files hold."""
    return "%s_%s.sbom.sigstore.json" % (SBOM_STEM, version)


def installer_name(tag):
    """The Windows installer a release carries, or None for a release candidate,
    which carries none."""
    version = contents.version_of_tag(tag, contents.load_workspace())
    return None if is_candidate(tag) else contents.load_installer().file_name(version)


def published_files(tag):
    """What phase B puts on the draft: the signed build, the installer built
    from it unless the tag is a candidate, the statement of the unsigned build
    under a name a person can use, and the checksums."""
    version = contents.version_of_tag(tag, contents.load_workspace())
    installer = installer_name(tag)
    return sorted(handover_names(tag) + [provenance_bundle_name(version), SUMS] + ([installer] if installer else []))


def page_files(tag):
    """Everything a finished release holds, and nothing else: what phase B
    uploaded and the statement phase C added."""
    version = contents.version_of_tag(tag, contents.load_workspace())
    return sorted(published_files(tag) + [sbom_bundle_name(version)])


def repository_name(workspace):
    """owner/name, out of the address Cargo.toml gives."""
    return workspace.repository.split("github.com/")[-1]


def listed_digests(text, what):
    """name -> SHA-256 of a list in the form sha256sum writes, refused on any
    line that is not a digest, two spaces and a name."""
    found = {}
    for line in text.splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (\S+)", line)
        if not match:
            raise Refused(["%s has a line that is not a digest and a name: %r" % (what, line)])
        if match.group(2) in found:
            raise Refused(["%s lists %s twice" % (what, match.group(2))])
        found[match.group(2)] = match.group(1)
    return found


def attestation_check(path, repository, predicate=None, bundle=None, workflow=None, ref=None):
    """gh attestation verify for one file. Without a predicate it asks for build
    provenance, which is what gh asks for unless told otherwise. With a workflow
    it also asks who made the statement, from which ref, and on a runner
    GitHub hosts."""
    command = ["gh", "attestation", "verify", path, "-R", repository]
    if predicate:
        command += ["--predicate-type", predicate]
    if bundle:
        command += ["--bundle", bundle]
    if workflow:
        command += ["--signer-workflow", "%s/.github/workflows/%s" % (repository, workflow),
                    "--source-ref", ref, "--deny-self-hosted-runners"]
    return command


@dataclasses.dataclass(frozen=True)
class Promise:
    """The commands README.md tells a person to run on a download, with
    VERSION still in them, and the kind of statement they ask for."""
    lines: tuple
    predicate: str

    def rendered(self, tag):
        """The commands for one release, refused if one names a file the
        release does not hold. A word that carries VERSION is either the tag
        or the name of a file on its page."""
        version = tag[1:]
        names = page_files(tag)
        problems = []
        for line in self.lines:
            for word in shlex.split(line):
                if VERSION_SLOT in word and word.replace(VERSION_SLOT, version) not in names + [tag]:
                    problems.append("README.md names %s, and a release of %s does not hold %s"
                                    % (word, tag, word.replace(VERSION_SLOT, version)))
        if problems:
            raise Refused(problems)
        return [line.replace(VERSION_SLOT, version) for line in self.lines]


def flag_values(words, *flags):
    return [words[i + 1] if i + 1 < len(words) else "" for i, word in enumerate(words) if word in flags]


def promise_of(readme, repository):
    """The commands of the one verify-commands block in README.md.

    Phase D runs them word for word on the published files, so a command that
    is not a check of a download is refused here, before a release page could
    tell anybody to run it."""
    found = COMMANDS_BLOCK.findall(readme)
    if len(found) != 1:
        raise Refused(["README.md needs exactly one %s block, and has %d" % (COMMANDS_MARK, len(found))])
    lines = tuple(line.strip() for line in found[0].splitlines() if line.strip())
    problems = [] if lines else ["the %s block in README.md holds no command" % COMMANDS_MARK]
    predicates = set()
    for line in lines:
        words = shlex.split(line)
        if tuple(words[:3]) not in COMMANDS_ALLOWED:
            problems.append("README.md tells a person to run %r, and a release page offers only %s"
                            % (line, " and ".join(" ".join(c) for c in COMMANDS_ALLOWED)))
            continue
        if flag_values(words, "-R", "--repo") != [repository]:
            problems.append("%r does not name this repository, %s, with -R" % (line, repository))
        predicates.update(flag_values(words, "--predicate-type"))
    if len(predicates) != 1:
        problems.append("the commands in README.md name the predicate types %s, and the statement "
                        "about what the signed files hold is of one type" % sorted(predicates))
    if problems:
        raise Refused(problems)
    return Promise(lines, predicates.pop())


def load_promise(readme=README, workspace=None):
    with open(readme, encoding="utf-8") as handle:
        return promise_of(handle.read(), repository_name(workspace or contents.load_workspace()))


def release_notes(section, tag, promise, footer):
    """The section of the changelog, then what every release page says: what
    to download, and the commands of README.md for this version."""
    if footer.count(COMMANDS_MARK) != 1:
        raise Refused(["%s has to hold %s exactly once, where the commands go"
                       % (os.path.relpath(NOTES_FOOTER, ROOT), COMMANDS_MARK)])
    block = "```\n%s\n```" % "\n".join(promise.rendered(tag))
    after = footer.replace(VERSION_SLOT, tag[1:]).replace(COMMANDS_MARK, block)
    return section.rstrip("\n") + "\n\n" + after.strip("\n") + "\n"


# --------------------------------------------------------------------------- #
# the command line
# --------------------------------------------------------------------------- #

def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    plan = commands.add_parser("plan", help="what this run builds, as step outputs")
    plan.add_argument("--event", required=True)
    plan.add_argument("--ref-type", required=True)
    plan.add_argument("--ref-name", required=True)
    plan.add_argument("--run-number", required=True)
    plan.add_argument("--output", default=os.environ.get("GITHUB_OUTPUT"))
    released = commands.add_parser("released", help="refuse a tag that is already a published release")
    released.add_argument("--tag", required=True)
    green = commands.add_parser("green", help="every required workflow passed on main on this commit")
    green.add_argument("--sha", required=True)
    changelog = commands.add_parser("changelog", help="the changelog is closed for this version")
    changelog.add_argument("--version", required=True)
    changelog.add_argument("--notes")
    changelog.add_argument("--changelog", default=CHANGELOG)
    described = commands.add_parser("contents", help="the bill of materials and every archive's notices")
    described.add_argument("--tag", required=True)
    described.add_argument("--out", required=True)
    build = commands.add_parser("build", help="build the programs of one platform")
    build.add_argument("--os", required=True)
    pack = commands.add_parser("pack", help="pack the programs of one platform")
    pack.add_argument("--tag", required=True)
    pack.add_argument("--os", required=True)
    pack.add_argument("--notices", required=True)
    pack.add_argument("--out", required=True)
    tried = commands.add_parser("try", help="run what the unpacked archives of one platform hold")
    tried.add_argument("--tag", required=True)
    tried.add_argument("--os", required=True)
    tried.add_argument("--unpacked", required=True)
    extension = commands.add_parser("extension", help="the browsers' archives, built from this tree")
    extension.add_argument("--tag", required=True)
    extension.add_argument("--out", required=True)
    source = commands.add_parser("extension-source", help="the source file a store builds the extension from")
    source.add_argument("--tag", required=True)
    source.add_argument("--out", required=True)
    from_source = commands.add_parser("extension-from-source",
                                      help="the browsers' archives, built from the source file in a folder of their own")
    from_source.add_argument("--tag", required=True)
    from_source.add_argument("--dir", required=True, help="the folder that holds the source file")
    from_source.add_argument("--compare", action="store_true",
                             help="hold the archives to the ones the folder holds, byte for byte")
    handover = commands.add_parser("handover", help="the build holds every file it should and no other")
    handover.add_argument("--tag", required=True)
    handover.add_argument("--dir", required=True)
    draft = commands.add_parser("draft", help="open the empty draft of a release")
    draft.add_argument("--tag", required=True)
    draft.add_argument("--notes", required=True)
    args = parser.parse_args(argv)
    handlers = {"plan": command_plan, "released": command_released, "green": command_green,
                "changelog": command_changelog, "contents": command_contents, "build": command_build,
                "pack": command_pack, "try": command_try, "extension": command_extension,
                "extension-source": command_extension_source,
                "extension-from-source": command_extension_from_source,
                "handover": command_handover, "draft": command_draft}
    try:
        return handlers[args.command](args)
    except Refused as refusal:
        print("release: %s refused:" % args.command, file=sys.stderr)
        for problem in refusal.problems:
            print("  - " + problem.replace("\n", "\n    "), file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
