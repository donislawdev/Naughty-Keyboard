"""Tests for contents.py, the bill of materials and the licence notices.

Run from the root of the repository:

    python3 -m unittest discover -s .github/scripts -p "test_contents.py"

None of these needs Cargo or the network. The parts that ask Cargo are fed a
made-up answer, and the checks that read the real tree read only files in it, so
CI runs them on every pull request. What Cargo says about the real dependency
tree is asked by `contents.py check` in the supply chain workflow.
"""
import dataclasses
import json
import os
import re
import shutil
import tempfile
import textwrap
import unittest
from unittest import mock

import contents

MIT = ("Copyright (c) 2020 Someone\n\nPermission is hereby granted, free of charge, to any person "
       "obtaining a copy of this software\n")
APACHE = "Apache License\nVersion 2.0, January 2004\nhttp://www.apache.org/licenses/\n"
GPL = "GNU GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007\n"
ALLOWED = {"MIT": 0, "Apache-2.0": 1, "Apache-2.0 WITH LLVM-exception": 2, "Unicode-3.0": 3,
           "GPL-3.0-only": 4}


@dataclasses.dataclass(frozen=True)
class Archive:
    """The three parts of an archive `contents.in_archive` reads."""
    program: str
    os: str
    packaged: tuple


def choices(*sets):
    return [frozenset(s) for s in sets]


class Expressions(unittest.TestCase):
    def test_a_single_licence_is_one_choice(self):
        self.assertEqual(contents.alternatives("MIT"), choices({"MIT"}))

    def test_or_offers_each_side(self):
        self.assertEqual(contents.alternatives("MIT OR Apache-2.0"), choices({"MIT"}, {"Apache-2.0"}))

    def test_the_old_slash_means_or_with_and_without_spaces(self):
        for written in ("MIT/Apache-2.0", "MIT / Apache-2.0", "Apache-2.0 / MIT"):
            self.assertEqual(set(contents.alternatives(written)), {frozenset({"MIT"}), frozenset({"Apache-2.0"})})
        self.assertEqual(contents.normalised("MIT/Apache-2.0"), "MIT OR Apache-2.0")

    def test_and_binds_tighter_than_or(self):
        self.assertEqual(contents.alternatives("MIT OR Apache-2.0 AND Unicode-3.0"),
                         choices({"MIT"}, {"Apache-2.0", "Unicode-3.0"}))

    def test_brackets_group_a_choice_inside_a_requirement(self):
        self.assertEqual(contents.alternatives("(MIT OR Apache-2.0) AND Unicode-3.0"),
                         choices({"MIT", "Unicode-3.0"}, {"Apache-2.0", "Unicode-3.0"}))

    def test_with_makes_one_term_of_a_licence_and_its_exception(self):
        self.assertEqual(contents.alternatives("Apache-2.0 WITH LLVM-exception OR MIT"),
                         choices({"Apache-2.0 WITH LLVM-exception"}, {"MIT"}))
        self.assertEqual(contents.parts_of("Apache-2.0 WITH LLVM-exception"), ["Apache-2.0", "LLVM-exception"])

    def test_operators_are_read_in_lower_case_too(self):
        self.assertEqual(contents.alternatives("MIT or Apache-2.0"), choices({"MIT"}, {"Apache-2.0"}))

    def test_a_licence_reference_is_a_licence(self):
        self.assertEqual(contents.alternatives("GPL-3.0-only OR LicenseRef-Slint-Software-3.0"),
                         choices({"GPL-3.0-only"}, {"LicenseRef-Slint-Software-3.0"}))

    def test_what_is_not_an_expression_is_refused(self):
        for written in ("", "   ", "MIT OR", "(MIT", "MIT)", "MIT AND AND Apache-2.0", "MIT WITH",
                        "OR MIT", "MIT $ Apache-2.0", "MIT Apache-2.0"):
            with self.subTest(written=written):
                with self.assertRaises(contents.Refused):
                    contents.alternatives(written)


class Choice(unittest.TestCase):
    def test_the_first_allowed_choice_whose_text_the_work_ships(self):
        picked = contents.choose(choices({"MIT"}, {"Apache-2.0"}), ALLOWED, lambda l: l == "Apache-2.0")
        self.assertEqual(picked, frozenset({"Apache-2.0"}))

    def test_with_no_text_shipped_the_first_allowed_choice(self):
        picked = contents.choose(choices({"Apache-2.0"}, {"MIT"}), ALLOWED, lambda l: False)
        self.assertEqual(picked, frozenset({"MIT"}))

    def test_a_choice_outside_the_allowed_list_is_never_taken(self):
        picked = contents.choose(choices({"0BSD"}, {"Apache-2.0"}), ALLOWED, lambda l: l == "0BSD")
        self.assertEqual(picked, frozenset({"Apache-2.0"}))
        self.assertIsNone(contents.choose(choices({"0BSD"}), ALLOWED, lambda l: True))

    def test_an_exception_needs_its_own_text_as_well(self):
        picked = contents.choose(choices({"Apache-2.0 WITH LLVM-exception"}, {"Apache-2.0"}),
                                 {"Apache-2.0": 0, "Apache-2.0 WITH LLVM-exception": 1},
                                 lambda l: l == "Apache-2.0")
        self.assertEqual(picked, frozenset({"Apache-2.0"}))

    def test_a_choice_is_spelled_in_the_allowed_order(self):
        self.assertEqual(contents.spelled(frozenset({"Unicode-3.0", "MIT"}), ALLOWED), "MIT AND Unicode-3.0")


class Recognition(unittest.TestCase):
    def test_each_licence_by_what_it_says(self):
        samples = {
            "MIT": MIT,
            "Apache-2.0": APACHE,
            "BSL-1.0": "Boost Software License - Version 1.0 - August 17th, 2003",
            "Unicode-3.0": "UNICODE LICENSE V3\n\nCOPYRIGHT AND PERMISSION NOTICE",
            "Zlib": "This software is provided 'as-is', without any express or implied warranty. "
                    "Altered source versions must be plainly marked as such.",
            "BSD-3-Clause": "Redistribution and use in source and binary forms, with or without "
                            "modification. Neither the name of the copyright holder",
            "BSD-2-Clause": "Redistribution and use in source and binary forms, with or without modification.",
            "ISC": "Permission to use, copy, modify, and/or distribute this software for any purpose "
                   "with or without fee is hereby granted, provided that the above copyright notice appear",
            "0BSD": "Permission to use, copy, modify, and/or distribute this software for any purpose "
                    "with or without fee is hereby granted.",
            "CC0-1.0": "Creative Commons Legal Code\n\nCC0 1.0 Universal",
            "Unlicense": "This is free and unencumbered software released into the public domain.",
            "GPL-3.0-only": GPL,
            "LLVM-exception": "--- LLVM Exceptions to the Apache 2.0 License ----",
        }
        for licence, text in samples.items():
            with self.subTest(licence=licence):
                self.assertEqual(contents.recognised(text), {licence})

    def test_typographic_quotes_and_line_breaks_do_not_hide_a_licence(self):
        text = ("This software is provided " + chr(0x2018) + "as-is" + chr(0x2019) + ", without any\n"
                "express or implied warranty.  Altered source versions must be\nplainly marked.")
        self.assertEqual(contents.recognised(text), {"Zlib"})

    def test_one_file_can_hold_two_licences(self):
        self.assertEqual(contents.recognised(MIT + "\n" + APACHE), {"MIT", "Apache-2.0"})

    def test_a_short_apache_notice_is_not_the_licence(self):
        notice = ('Copyright 2021 someone\n\nLicensed under the Apache License, Version 2.0 (the "License")\n'
                  "you may not use this file except in compliance with the License.")
        self.assertEqual(contents.recognised(notice), set())


class Tree(unittest.TestCase):
    """A directory for one test, removed afterwards."""

    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="contents-test-")
        self.addCleanup(shutil.rmtree, self.root, ignore_errors=True)

    def put(self, where, text):
        path = os.path.join(self.root, *where.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8", newline="\n") as handle:
            handle.write(text)
        return path


class ShippedTexts(Tree):
    def test_reuse_files_are_named_by_their_licence(self):
        self.put("LICENSES/LicenseRef-Thing-1.0.md", "the thing licence\n")
        known, unknown = contents.texts_shipped_in(self.root)
        self.assertEqual(known["LicenseRef-Thing-1.0"][0], "LICENSES/LicenseRef-Thing-1.0.md")
        self.assertEqual(unknown, [])

    def test_a_statement_is_kept_aside_as_unknown(self):
        self.put("LICENSE-MIT", MIT)
        self.put("COPYRIGHT", "Copyright 2016 The Authors. Licensed under MIT or Apache-2.0.\n")
        self.put("README.md", "not a licence\n")
        known, unknown = contents.texts_shipped_in(self.root)
        self.assertEqual(sorted(known), ["MIT"])
        self.assertEqual([name for name, _ in unknown], ["COPYRIGHT"])

    def test_text_is_read_with_plain_line_ends(self):
        path = os.path.join(self.root, "LICENSE")
        with open(path, "wb") as handle:
            handle.write(b"line one\r\nline two\r\n\r\n")
        self.assertEqual(contents.read_text(path), "line one\nline two\n")

    def test_a_text_that_is_not_utf8_is_refused(self):
        path = os.path.join(self.root, "LICENSE")
        with open(path, "wb") as handle:
            handle.write(b"Copyright \xe9 1999\n")
        with self.assertRaises(contents.Refused):
            contents.read_text(path)


class CrateParts(Tree):
    def crates(self, name, version, licence, files, source=contents.CRATES_IO,
               checksum="a" * 64, authors=("Ann Author <ann@example.org>",)):
        folder = os.path.join(self.root, "%s-%s" % (name, version))
        os.makedirs(folder, exist_ok=True)
        for file_name, text in files.items():
            with open(os.path.join(folder, file_name), "w", encoding="utf-8", newline="\n") as handle:
                handle.write(text)
        package = {"name": name, "version": version, "license": licence, "license_file": None,
                   "authors": list(authors), "manifest_path": os.path.join(folder, "Cargo.toml")}
        lock = {"name": name, "version": version, "source": source, "checksum": checksum}
        return contents.Crates({(name, version): package}, set(), {(name, version): lock})

    def part(self, *args, **kwargs):
        crates = self.crates(*args, **kwargs)
        name, version = next(iter(crates.packages))
        return contents.crate_part(name, version, crates, ALLOWED, "GPL-3.0-only")

    def test_a_crate_with_its_own_text_is_given_that_text(self):
        part, problems = self.part("thing", "1.0.0", "MIT OR Apache-2.0", {"LICENSE-MIT": MIT})
        self.assertEqual(problems, [])
        self.assertEqual(part.concluded, "MIT")
        self.assertEqual(part.texts[0][1], "as the crate ships it in LICENSE-MIT")
        self.assertIn("Copyright (c) 2020 Someone", part.texts[0][2])

    def test_a_crate_without_a_text_gets_the_standard_one_and_its_authors(self):
        part, problems = self.part("bare", "0.1.0", "MIT", {})
        self.assertEqual(problems, [])
        self.assertTrue(part.texts[0][1].startswith("the standard text"))
        self.assertIn("Permission is hereby granted", part.texts[0][2])
        self.assertEqual(part.authors, ("Ann Author",))

    def test_a_copyright_statement_travels_beside_the_licence(self):
        part, _ = self.part("stated", "1.0.0", "MIT/Apache-2.0", {"COPYING": "Copyright 2016 Frank.\n"})
        notices = [t for t in part.texts if t[0] == "Notice"]
        self.assertEqual(len(notices), 1)
        self.assertIn("Copyright 2016 Frank.", notices[0][2])
        self.assertEqual(part.declared, "MIT OR Apache-2.0")

    def test_a_sole_unknown_file_of_a_single_licence_is_its_text_and_not_a_notice(self):
        part, _ = self.part("odd", "1.0.0", "MIT", {"LICENSE": "Odd wording, Copyright 2001 Odd.\n"})
        self.assertEqual([t[0] for t in part.texts], ["MIT"])
        self.assertIn("Odd wording", part.texts[0][2])

    def test_the_program_licence_points_at_license_instead_of_repeating_it(self):
        part, _ = self.part("toolkit", "1.0.0", "GPL-3.0-only OR LicenseRef-Toolkit-1.0",
                            {})
        self.assertIsNone(part)
        os.makedirs(os.path.join(self.root, "toolkit-1.0.0", "LICENSES"), exist_ok=True)
        for name, text in (("GPL-3.0-only.txt", GPL), ("LicenseRef-Toolkit-1.0.md", "toolkit terms\n")):
            with open(os.path.join(self.root, "toolkit-1.0.0", "LICENSES", name), "w", encoding="utf-8") as handle:
                handle.write(text)
        crates = self.crates("toolkit", "1.0.0", "GPL-3.0-only OR LicenseRef-Toolkit-1.0", {})
        part, problems = contents.crate_part("toolkit", "1.0.0", crates, ALLOWED, "GPL-3.0-only")
        self.assertEqual(problems, [])
        self.assertEqual(part.texts, [("GPL-3.0-only", "the same licence as LICENSE beside this file", "")])
        self.assertEqual(part.references, {"LicenseRef-Toolkit-1.0": "toolkit terms\n"})

    def test_a_licence_reference_without_its_text_is_refused(self):
        part, problems = self.part("toolkit", "1.0.0", "GPL-3.0-only OR LicenseRef-Toolkit-1.0", {})
        self.assertIsNone(part)
        self.assertTrue(any("LicenseRef-Toolkit-1.0" in p for p in problems), problems)

    def test_what_a_release_must_not_be_built_from_is_refused(self):
        cases = {
            "git": dict(source="git+https://example.org/thing#abc"),
            "no checksum": dict(checksum=""),
        }
        for what, change in cases.items():
            with self.subTest(what=what):
                part, problems = self.part("thing", "1.0.0", "MIT", {"LICENSE-MIT": MIT}, **change)
                self.assertIsNone(part)
                self.assertTrue(problems)

    def test_a_crate_without_a_licence_expression_is_refused(self):
        part, problems = self.part("thing", "1.0.0", None, {"LICENSE-MIT": MIT})
        self.assertIsNone(part)
        self.assertTrue(any("clarify" in p for p in problems), problems)

    def test_a_crate_whose_licences_are_all_forbidden_is_refused(self):
        part, problems = self.part("thing", "1.0.0", "SSPL-1.0", {})
        self.assertIsNone(part)
        self.assertTrue(any("allows none" in p for p in problems), problems)


class Register(Tree):
    REGISTER = textwrap.dedent('''\
        schema = 1

        [[components]]
        name = "Font"
        version = "1"
        licence = "LicenseRef-Font"
        licence-text = "crates/gui/ui/fonts/LICENSE-Font.txt"
        source = "https://example.org/font"
        programs = ["gui"]
        files = [{ path = "crates/gui/ui/fonts/font.ttf", sha256 = "%s" }]
        derived = ["crates/gui/src/table.rs"]

        [[components]]
        name = "Data"
        licence = "CC-BY-4.0"
        source = "https://example.org/data"
        programs = ["gui"]
        files = [{ path = "data/" }]
        own = true

        [[not-compiled-in]]
        file = "crates/gui/src/lib.rs"
        reference = "lib.rs"
        reason = "a test reads it"
        ''')

    def build(self, digest=None):
        font = self.put("crates/gui/ui/fonts/font.ttf", "font bytes")
        self.put("crates/gui/ui/fonts/LICENSE-Font.txt", "font licence\n")
        self.put("data/one.toml", "x = 1\n")
        self.put("crates/gui/src/table.rs", "//! Generated from the font. Do not edit by hand.\n")
        self.put("crates/gui/src/lib.rs", 'static ONE: &str = include_str!("../../../data/one.toml");\n'
                                          "// include_str!(\"not/real.txt\") in a comment is not code\n"
                                          "mod tests { const SELF: &str = include_str!(\"lib.rs\"); }\n")
        self.put("crates/gui/ui/tokens.slint", 'import "fonts/font.ttf";\nimport { X } from "x.slint";\n')
        self.put("crates/gui/tests/fixture.rs", 'const T: &[u8] = include_bytes!("nowhere.bin");\n')
        register = self.put(".github/release/components.toml",
                            self.REGISTER % (digest or contents.sha256_of(font)))
        return contents.load_register(register, root=self.root, programs={"gui"})

    def test_a_register_that_accounts_for_everything_passes(self):
        components, allowances = self.build()
        self.assertEqual(contents.check_register_against_source(components, allowances, self.root), [])

    def test_a_file_compiled_in_and_not_named_is_refused(self):
        components, allowances = self.build()
        self.put("crates/gui/src/extra.rs", 'static X: &[u8] = include_bytes!("../blob.bin");\n')
        problems = contents.check_register_against_source(components, allowances, self.root)
        self.assertTrue(any("crates/gui/blob.bin" in p for p in problems), problems)

    def test_a_generated_table_nobody_names_is_refused(self):
        components, allowances = self.build()
        self.put("crates/gui/src/other_table.rs", "//! Generated from somewhere else.\n")
        problems = contents.check_register_against_source(components, allowances, self.root)
        self.assertTrue(any("other_table.rs" in p for p in problems), problems)

    def test_an_entry_nothing_compiles_in_is_refused(self):
        components, allowances = self.build()
        self.put("crates/gui/ui/tokens.slint", 'import { X } from "x.slint";\n')
        problems = contents.check_register_against_source(components, allowances, self.root)
        self.assertTrue(any("font.ttf" in p and "nothing" in p for p in problems), problems)

    def test_an_allowance_that_matches_nothing_is_refused(self):
        components, allowances = self.build()
        self.put("crates/gui/src/lib.rs", 'static ONE: &str = include_str!("../../../data/one.toml");\n')
        problems = contents.check_register_against_source(components, allowances, self.root)
        self.assertTrue(any("matches nothing" in p for p in problems), problems)

    def test_somebody_elses_bytes_that_changed_are_refused(self):
        with self.assertRaises(contents.Refused) as caught:
            self.build(digest="0" * 64)
        self.assertTrue(any("digest" in p for p in caught.exception.problems))

    def test_a_licence_reference_needs_its_text(self):
        self.build()
        register = self.put(".github/release/components.toml",
                            self.REGISTER.replace('licence-text = "crates/gui/ui/fonts/LICENSE-Font.txt"\n', "")
                            % contents.sha256_of(os.path.join(self.root, "crates/gui/ui/fonts/font.ttf")))
        with self.assertRaises(contents.Refused):
            contents.load_register(register, root=self.root, programs={"gui"})

    def test_a_component_in_a_program_that_does_not_exist_is_refused(self):
        self.build()
        register = os.path.join(self.root, ".github", "release", "components.toml")
        with self.assertRaises(contents.Refused):
            contents.load_register(register, root=self.root, programs={"cli"})

    def data_limited_to(self, systems_line):
        self.build()
        text = (self.REGISTER % contents.sha256_of(os.path.join(self.root, "crates/gui/ui/fonts/font.ttf"))).replace(
            'files = [{ path = "data/" }]', 'files = [{ path = "data/" }]\n' + systems_line)
        return self.put(".github/release/components.toml", text)

    def test_a_component_limited_to_a_system_no_archive_has_is_refused(self):
        register = self.data_limited_to('systems = ["plan9"]')
        with self.assertRaises(contents.Refused) as caught:
            contents.load_register(register, root=self.root, programs={"gui"}, systems={"windows", "linux"})
        self.assertTrue(any("plan9" in p for p in caught.exception.problems), caught.exception.problems)

    def test_an_empty_list_of_systems_is_refused_rather_than_read_as_every_system(self):
        register = self.data_limited_to("systems = []")
        with self.assertRaises(contents.Refused) as caught:
            contents.load_register(register, root=self.root, programs={"gui"}, systems={"windows"})
        self.assertTrue(any("names no systems" in p for p in caught.exception.problems), caught.exception.problems)

    def test_a_component_limited_to_a_system_is_in_that_systems_archive_only(self):
        register = self.data_limited_to('systems = ["windows"]')
        components, _ = contents.load_register(register, root=self.root, programs={"gui"}, systems={"windows", "linux"})
        data = next(c for c in components if c.name == "Data")
        font = next(c for c in components if c.name == "Font")
        def on(system):
            return Archive(program="gui", os=system, packaged=())

        self.assertEqual(data.systems, ("windows",))
        self.assertTrue(contents.in_archive(data, on("windows")))
        self.assertFalse(contents.in_archive(data, on("linux")))
        self.assertTrue(contents.in_archive(font, on("linux")), "a component with no systems is on every one")

    def test_a_file_packed_beside_a_program_counts_as_its_use(self):
        self.build()
        self.put("crates/gui/assets/icon.icns", "icon bytes")
        text = (self.REGISTER % contents.sha256_of(os.path.join(self.root, "crates/gui/ui/fonts/font.ttf"))).replace(
            'files = [{ path = "data/" }]', 'files = [{ path = "data/" }, { path = "crates/gui/assets/icon.icns" }]')
        register = self.put(".github/release/components.toml", text)
        components, allowances = contents.load_register(register, root=self.root, programs={"gui"})
        packed = ["crates/gui/assets/icon.icns"]
        self.assertEqual(contents.check_register_against_source(components, allowances, self.root, packed), [])
        problems = contents.check_register_against_source(components, allowances, self.root)
        self.assertTrue(any("icon.icns" in p and "no archive packs it" in p for p in problems), problems)

    def test_a_file_packed_and_named_by_no_component_is_refused(self):
        components, allowances = self.build()
        problems = contents.check_register_against_source(components, allowances, self.root,
                                                          ["crates/gui/assets/icon.icns"])
        self.assertTrue(any("packs crates/gui/assets/icon.icns" in p for p in problems), problems)

    def test_a_packed_file_puts_its_component_into_that_archive_and_no_other(self):
        component = contents.Component("Icon", "", "MIT", "", "here", ("gui",),
                                       (("assets/icon.icns", None),), (), True)
        archive = contents.Archive("cli", "c", "s", "macos", "arm64", "t", "tar.gz")
        self.assertFalse(contents.in_archive(component, archive))
        self.assertTrue(contents.in_archive(component, dataclasses.replace(archive, packaged=("assets/icon.icns",))))
        self.assertTrue(contents.in_archive(component, dataclasses.replace(archive, program="gui")))


class Archives(Tree):
    ARCHIVES = textwrap.dedent('''\
        schema = 1

        [programs.cli]
        package = "cli-package"
        summary = "the tool"
        macos-bundle-id = "org.example.cli"
        macos-icon = "assets/icon.icns"

        [[platforms]]
        os = "windows"
        arch = "amd64"
        target = "x86_64-pc-windows-msvc"
        format = "zip"
        runner = "windows-latest"

        [[platforms]]
        os = "macos"
        arch = "arm64"
        target = "aarch64-apple-darwin"
        format = "tar.gz"
        runner = "macos-latest"
        minimum-os = "11.0"
        ''')

    def load(self, text):
        self.put("assets/icon.icns", "icon bytes")
        return contents.load_archives(self.put(".github/release/archives.toml", text), root=self.root)

    def test_the_bundle_and_its_icon_belong_to_macos_only(self):
        windows, macos = self.load(self.ARCHIVES)
        self.assertEqual((windows.runner, windows.bundle_id, windows.minimum_os, windows.packaged),
                         ("windows-latest", "", "", ()))
        self.assertEqual((macos.runner, macos.bundle_id, macos.minimum_os, macos.packaged),
                         ("macos-latest", "org.example.cli", "11.0", ("assets/icon.icns",)))

    def test_a_program_is_started_where_it_was_built_unless_another_machine_is_named(self):
        _, macos = self.load(self.ARCHIVES)
        self.assertEqual(macos.tried_on, "macos-latest")
        _, macos = self.load(self.ARCHIVES.replace('runner = "macos-latest"',
                                                   'runner = "an-intel-mac"\ntried-on = "macos-latest"'))
        self.assertEqual((macos.runner, macos.tried_on), ("an-intel-mac", "macos-latest"))

    def test_what_a_platform_or_a_bundle_needs_is_refused_when_missing(self):
        for broken, says in (
                (self.ARCHIVES.replace('runner = "windows-latest"\n', ""), "has no runner"),
                (self.ARCHIVES.replace('minimum-os = "11.0"\n', ""), "minimum-os"),
                (self.ARCHIVES.replace('minimum-os = "11.0"', 'minimum-os = "eleven"'), "minimum-os"),
                (self.ARCHIVES.replace('macos-icon = "assets/icon.icns"\n', ""), "has no macos-icon"),
                (self.ARCHIVES.replace('"assets/icon.icns"', '"assets/gone.icns"'), "is not there"),
                (self.ARCHIVES.replace('runner = "windows-latest"', 'runner = "windows-latest"\nminimum-os = "10.0"'),
                 "only macOS")):
            with self.subTest(says=says):
                with self.assertRaises(contents.Refused) as caught:
                    self.load(broken)
                self.assertTrue(any(says in p for p in caught.exception.problems), caught.exception.problems)

    INSTALLER = textwrap.dedent('''\

        [installer]
        name = "cli-setup"
        os = "windows"
        arch = "amd64"
        product = "The Tool"
        shortcut = "cli"
        ''')

    def installer(self, text):
        self.put("assets/icon.icns", "icon bytes")
        return contents.load_installer(self.put(".github/release/archives.toml", text), root=self.root)

    def test_the_installer_is_named_like_an_archive_and_ends_in_msi(self):
        installer = self.installer(self.ARCHIVES + self.INSTALLER)
        self.assertEqual(installer.file_name("1.2.3"), "cli-setup_1.2.3_windows_amd64.msi")
        self.assertEqual((installer.product, installer.shortcut), ("The Tool", "cli"))

    def test_an_installer_for_no_platform_or_a_shortcut_to_no_program_is_refused(self):
        for broken, says in (
                (self.INSTALLER.replace('os = "windows"', 'os = "plan9"'), "no platform is"),
                (self.INSTALLER.replace('shortcut = "cli"', 'shortcut = "gui"'), "is not a program"),
                (self.INSTALLER.replace('name = "cli-setup"', 'name = "Cli Setup"'), "lower case"),
                (self.INSTALLER.replace('product = "The Tool"\n', ""), "has no product"),
                ("", "has no name")):
            with self.subTest(says=says):
                with self.assertRaises(contents.Refused) as caught:
                    self.installer(self.ARCHIVES + broken)
                self.assertTrue(any(says in p for p in caught.exception.problems), caught.exception.problems)


class StandardTexts(Tree):
    def test_an_edited_text_and_an_unlisted_text_are_refused(self):
        self.put("MIT.txt", "the text\n")
        self.put("Extra.txt", "nobody listed me\n")
        self.put("index.toml", 'list = "SPDX License List 3.29.0"\n[sha256]\n"MIT" = "%s"\n' % ("0" * 64))
        problems, listed = contents.check_standard_texts(self.root)
        self.assertEqual(listed, "SPDX License List 3.29.0")
        self.assertEqual(len(problems), 2, problems)

    def test_a_folder_on_another_drive_is_named_whole(self):
        # A Windows runner keeps the checkout on D: and its temporary folder on
        # C:, and no relative path joins two drives.
        self.put("Extra.txt", "nobody listed me\n")
        self.put("index.toml", 'list = "SPDX License List 3.29.0"\n[sha256]\n')
        other_drive = ValueError("path is on mount 'C:', start on mount 'D:'")
        with mock.patch.object(contents.os.path, "relpath", side_effect=other_drive):
            problems, _ = contents.check_standard_texts(self.root)
        self.assertEqual(problems, ["%s/Extra.txt has no digest in index.toml" % self.root.replace(os.sep, "/")])


class Tags(unittest.TestCase):
    WORKSPACE = contents.Workspace("0.1.0", "https://github.com/x/y", "GPL-3.0-only")

    def test_a_release_and_a_candidate(self):
        self.assertEqual(contents.version_of_tag("v0.1.0", self.WORKSPACE), "0.1.0")
        self.assertEqual(contents.version_of_tag("v0.1.0-rc.1", self.WORKSPACE), "0.1.0-rc.1")

    def test_a_tag_that_is_not_a_release_or_another_version_is_refused(self):
        for tag in ("0.1.0", "v0.1", "v0.1.0-", "v0.2.0", "v0.1.0 ", "v0.1.0\n", "refs/tags/v0.1.0",
                    None):
            with self.subTest(tag=tag):
                with self.assertRaises(contents.Refused):
                    contents.version_of_tag(tag, self.WORKSPACE)


class Document(unittest.TestCase):
    WORKSPACE = contents.Workspace("0.1.0", "https://github.com/x/y", "GPL-3.0-only")
    ARCHIVE = contents.Archive("nkb", "nkb-cli", "the tool", "linux", "amd64", "x86_64-unknown-linux-gnu", "tar.gz")

    def crate(self, name="thing", version="1.0.0+extra", declared="MIT OR LicenseRef-Mine",
              references=None):
        return contents.Part(
            key="crate:%s@%s" % (name, version), name=name, version=version, declared=declared,
            concluded="MIT", texts=[("MIT", "as the crate ships it in LICENSE", MIT)],
            references={"LicenseRef-Mine": "mine\n"} if references is None else references,
            crate=True, checksum="b" * 64, download="https://crates.io/x")

    def document(self, *parts):
        content = contents.Contents(self.ARCHIVE, list(parts))
        return contents.bill_of_materials([content], self.WORKSPACE, "v0.1.0", "0.1.0",
                                          "2026-10-09T00:00:00Z", "abc", "SPDX License List 3.29.0")

    def test_the_document_holds_what_spdx_23_json_names(self):
        document = self.document(self.crate())
        self.assertEqual(document["spdxVersion"], "SPDX-2.3")
        self.assertIn("hasExtractedLicensingInfos", document)
        self.assertNotIn("hasExtractedLicensingInfo", document)
        self.assertEqual(document["creationInfo"]["licenseListVersion"], "3.29")
        names = {p["name"] for p in document["packages"]}
        self.assertEqual(names, {"nkb_0.1.0_linux_amd64.tar.gz", "thing"})
        crate = next(p for p in document["packages"] if p["name"] == "thing")
        self.assertEqual(crate["externalRefs"][0]["referenceLocator"], "pkg:cargo/thing@1.0.0%2Bextra")
        self.assertEqual(crate["SPDXID"], "SPDXRef-Crate-thing-1.0.0-extra")
        json.dumps(document)

    def test_two_names_that_become_one_identifier_are_refused(self):
        with self.assertRaises(contents.Refused):
            self.document(self.crate(name="a_b", references={}, declared="MIT"),
                          self.crate(name="a-b", references={}, declared="MIT"))

    def test_a_licence_reference_without_a_definition_is_refused(self):
        with self.assertRaises(contents.Refused):
            self.document(self.crate(references={}))

    def test_the_singular_key_would_be_dropped_and_is_refused(self):
        # Asked of the key itself. Moving the definitions under the singular key also
        # leaves the LicenseRef undefined, and a check of that alone kept this test
        # green with the key check gone.
        document = self.document(self.crate())
        document["hasExtractedLicensingInfo"] = document.pop("hasExtractedLicensingInfos")
        problems = contents.validate(document)
        self.assertTrue(any(p.startswith("the document carries hasExtractedLicensingInfo,") for p in problems),
                        problems)

    def test_two_runs_on_one_commit_write_the_same_document(self):
        self.assertEqual(json.dumps(self.document(self.crate())), json.dumps(self.document(self.crate())))


class Notices(unittest.TestCase):
    def test_the_notices_name_every_work_and_say_where_each_text_came_from(self):
        workspace = contents.Workspace("0.1.0", "https://github.com/x/y", "GPL-3.0-only")
        archive = contents.Archive("nkb", "nkb-cli", "the tool", "linux", "amd64", "t", "tar.gz")
        own = contents.Part("component:Packs", "Packs", "", "CC-BY-4.0", "CC-BY-4.0", [], {}, False, own=True)
        bare = contents.Part("crate:bare@1", "bare", "1", "MIT", "MIT",
                             [("MIT", "the standard text, because the crate ships none of its own", MIT)],
                             {}, True, authors=("Ann Author",))
        toolkit = contents.Part("crate:toolkit@2", "toolkit", "2", "GPL-3.0-only", "GPL-3.0-only",
                                [("GPL-3.0-only", "the same licence as LICENSE beside this file", "")], {}, True)
        text = contents.notices(contents.Contents(archive, [bare, toolkit, own]), workspace, "v0.1.0",
                                "0.1.0", "SPDX License List 3.29.0")
        self.assertTrue(text.startswith("Third-party notices for nkb 0.1.0 (linux, amd64)\n"))
        self.assertIn("https://github.com/x/y/tree/v0.1.0", text)
        self.assertIn("bare 1: Ann Author", text)
        self.assertIn("GPL-3.0-only, the same licence as LICENSE beside this file", text)
        self.assertIn("Packs: CC-BY-4.0", text)
        self.assertNotIn("GNU GENERAL PUBLIC LICENSE", text)
        self.assertTrue(text.endswith("\n") and not text.endswith("\n\n"))


class RealTree(unittest.TestCase):
    """The checks that need nothing but the files of this repository."""

    def test_the_archives_are_the_six_of_d25_on_three_systems(self):
        archives = contents.load_archives()
        self.assertEqual(len(archives), 6)
        names = sorted(a.name("0.1.0") for a in archives)
        self.assertIn("nkb_0.1.0_windows_amd64.zip", names)
        self.assertIn("nkb-gui_0.1.0_macos_arm64.tar.gz", names)

    def test_the_extension_is_two_browser_archives_and_the_source(self):
        extension = contents.load_extension()
        self.assertEqual(extension.file_names("0.1.0"), ["nkb-extension_0.1.0_chrome.zip",
                                                         "nkb-extension_0.1.0_firefox.zip",
                                                         "nkb-extension_0.1.0_source.tar.gz"])
        self.assertEqual({(a.package, a.target, a.arch, a.format) for a in extension.archives()},
                         {("nkb-web", "wasm32-unknown-unknown", "", "zip")})
        self.assertEqual(extension.runner, "ubuntu-24.04-arm")
        self.assertEqual([a.place() for a in extension.archives()], ["chrome", "firefox"])

    def test_an_extension_table_that_would_not_read_as_the_others_is_refused(self):
        with open(os.path.join(contents.RELEASE, "archives.toml"), encoding="utf-8") as handle:
            text = handle.read()
        for old, new in (('name = "nkb-extension"', 'name = "nkb-gui"'),
                         ('name = "nkb-extension"', 'name = "Nkb Extension"'),
                         ('browsers = ["chrome", "firefox"]', 'browsers = ["chrome", "chrome"]'),
                         ('browsers = ["chrome", "firefox"]', 'browsers = []'),
                         ('carries = ["crates/', 'carries = ["nothing/', ),
                         ('runner = "ubuntu-24.04-arm"\n', '')):
            with self.subTest(new=new):
                self.assertEqual(text.count(old), 1)
                with tempfile.TemporaryDirectory() as work:
                    path = os.path.join(work, "archives.toml")
                    with open(path, "w", encoding="utf-8", newline="\n") as handle:
                        handle.write(text.replace(old, new))
                    with self.assertRaises(contents.Refused) as refused:
                        contents.load_extension(path)
                    self.assertEqual(len(refused.exception.problems), 1, refused.exception.problems)

    def test_the_register_accounts_for_every_file_the_programs_compile_in(self):
        archives = contents.described_archives()
        components, allowances = contents.load_register(programs={a.program for a in archives})
        packaged = [where for archive in archives for where in archive.packaged]
        self.assertEqual(contents.check_register_against_source(components, allowances,
                                                                packaged=packaged), [])

    def test_every_macos_archive_packs_the_bundle_icon_and_no_other_archive_packs_anything(self):
        for archive in contents.load_archives():
            with self.subTest(archive=archive.name("0.1.0")):
                if archive.os == contents.MACOS:
                    self.assertEqual(archive.packaged, ("crates/nkb-gui/assets/edamame.icns",))
                    self.assertTrue(archive.bundle_id.startswith("com.donislawdev."))
                    self.assertEqual(archive.minimum_os, "11.0")
                else:
                    self.assertEqual((archive.packaged, archive.bundle_id, archive.minimum_os), ((), "", ""))
                self.assertTrue(archive.runner)

    def test_the_bundle_icon_is_in_every_palette_archive_and_in_the_command_line_on_macos_only(self):
        archives = contents.described_archives()
        components, _ = contents.load_register(programs={a.program for a in archives})
        icon = next(c for c in components if c.name == "Naughty Keyboard application icon")
        holding = sorted(a.name("0.1.0") for a in archives if contents.in_archive(icon, a))
        self.assertEqual(holding, ["nkb-extension_0.1.0_chrome.zip", "nkb-extension_0.1.0_firefox.zip",
                                   "nkb-gui_0.1.0_linux_amd64.tar.gz", "nkb-gui_0.1.0_macos_arm64.tar.gz",
                                   "nkb-gui_0.1.0_windows_amd64.zip", "nkb_0.1.0_macos_arm64.tar.gz"])

    def test_the_command_lines_compiled_icon_is_in_its_windows_archive_only(self):
        # nkb.exe wears the palette's icon through a resource script, which is
        # compiled on Windows alone. On macOS the bundle's .icns is the other
        # component, and on Linux the command line tool carries no icon.
        archives = contents.described_archives()
        components, _ = contents.load_register(programs={a.program for a in archives},
                                               systems={a.os for a in archives})
        icon = next(c for c in components if c.name == "Naughty Keyboard application icon, in the command line tool")
        holding = sorted(a.name("0.1.0") for a in archives if contents.in_archive(icon, a))
        self.assertEqual(holding, ["nkb_0.1.0_windows_amd64.zip"])

    def test_the_installer_carries_both_windows_programs_and_starts_the_palette(self):
        installer = contents.load_installer()
        self.assertEqual(installer.file_name("0.1.0"), "nkb-setup_0.1.0_windows_amd64.msi")
        on_its_platform = sorted(a.program for a in contents.load_archives()
                                 if (a.os, a.arch) == (installer.os, installer.arch))
        self.assertEqual(on_its_platform, ["nkb", "nkb-gui"])
        self.assertEqual(installer.shortcut, "nkb-gui")

    def test_the_installer_names_the_product_the_programs_name_themselves(self):
        # The programs say their product name in their file details, from a
        # constant the build helper of both programs reads. Two copies, held
        # together here.
        with open(os.path.join(contents.ROOT, "crates", "nkb-cli", "file_details.rs"), encoding="utf-8") as handle:
            said = re.search(r'^const PRODUCT: &str = "([^"]+)";$', handle.read(), re.MULTILINE)
        self.assertIsNotNone(said)
        self.assertEqual(contents.load_installer().product, said.group(1))

    def test_the_standard_texts_are_the_published_bytes(self):
        problems, listed = contents.check_standard_texts()
        self.assertEqual(problems, [])
        self.assertTrue(listed.startswith("SPDX License List"))

    def test_every_licence_deny_toml_allows_has_a_standard_text(self):
        allowed = contents.allowed_licences()
        for licence in allowed:
            for part in contents.parts_of(licence):
                with self.subTest(licence=part):
                    if part != contents.load_workspace().licence:
                        self.assertIsNotNone(contents.standard_text(part))


if __name__ == "__main__":
    unittest.main()
