# Unicode Character Database files, vendored

These are upstream files from the Unicode Character Database, unmodified. They are
the source the generated tables are derived from - the grapheme cluster table in
`src/graphemes/table.rs`, the normalization check in `src/normalization/table.rs`,
the decompositions and compositions of the normalizer in
`src/normalization/mappings.rs`, the characters a reader cannot see in
`src/ignorable/table.rs`, and the names and general categories of the characters
in `src/character/table.rs` and `src/character/names.bin` - and the two
conformance suites that prove the grapheme rules and the normalizer right.

## Why they are here rather than fetched

`nkb-core` has no dependencies, and that is a closed decision rather than a habit
(`architektura.md` 2.1). Counting graphemes is UAX #29, which is a rule set plus a
large table, and the table has to come from somewhere. Downloading it at build time
would make an offline build impossible and a reproducible build a matter of trust in
a web server, so the bytes live here instead.

Nothing in this directory is compiled into the product. The generated files are, and
a test re-derives each of them from these files for every one of the 1 114 112 code
points.

## What each file answers

| File | What is read from it | Lines used |
|---|---|---|
| `GraphemeBreakProperty.txt` | `Grapheme_Cluster_Break` for every code point that is not `Other` | 1429 |
| `emoji-data.txt` | `Extended_Pictographic`, which rule GB11 is stated in | 451 |
| `DerivedCoreProperties.txt` | `Indic_Conjunct_Break`, which rule GB9c is stated in, and `Default_Ignorable_Code_Point`, which the pack format escapes and the preview marks (`D79`) | 506 and 27 |
| `GraphemeBreakTest.txt` | the official conformance suite: 766 cases | all |
| `DerivedNormalizationProps.txt` | `NFKC_Quick_Check`, the table behind the report block's `Unicode:` line, `NFC_Quick_Check`, read only to prove the first one covers both forms, and `Full_Composition_Exclusion`, the mappings the normalizer never composes again | 445, 124 and 74 |
| `DerivedCombiningClass.txt` | `Canonical_Combining_Class`, which the same check needs to see combining marks out of canonical order | all |
| `UnicodeData.txt` | the name of every character the text inspector shows (`nkb tool inspect`), the Unicode 1.0 name of the controls, the general category, and the decomposition mappings the normalizer is made of | all |
| `DerivedGeneralCategory.txt` | `General_Category`, the same as in `UnicodeData.txt`, read because this file states its version and `UnicodeData.txt` does not | all |
| `Jamo.txt` | the short names of the Hangul parts, which name rule NR1 spells a Hangul syllable from | all |
| `NormalizationTest.txt` | the official conformance suite of the four normalization forms: 20 034 cases, and the code points of its part 1, which every other code point is checked against | all |
| `PropList.txt` | `White_Space`, which `character::is_white_space` works out from the general category and is checked against for every code point | 11 |

`DerivedCoreProperties.txt` and `DerivedNormalizationProps.txt` are large and only a
few hundred of their lines are read. They are kept whole anyway: a trimmed copy is a
file this project made up, whose checksum matches nothing upstream and whose
provenance is somebody's word.

The normalization and ignorable tables have no script behind them that could get
lost: `tests/unicode_data.rs` writes the source the files imply to
`target/tmp/unicode/normalization_table.rs` and `target/tmp/unicode/ignorable_table.rs`
on every run. The names and categories are the same: `tests/unicode_names.rs` writes
`target/tmp/unicode/character_table.rs` and `target/tmp/unicode/character_names.bin`
on every run and fails while the committed files differ from them by a byte, and
`tests/normalization_conformance.rs` does the same with
`target/tmp/unicode/normalization_mappings.rs`.

## Provenance

Every file was taken from `https://www.unicode.org/Public/17.0.0/ucd/` on 2026-09-23,
except `DerivedCombiningClass.txt`, which lives one level down in that directory,
under `extracted/`, and `LICENSE-UNICODE.txt`, which is
`https://www.unicode.org/license.txt`. `UnicodeData.txt`, `Jamo.txt` and
`extracted/DerivedGeneralCategory.txt` were taken from the same directory on
2026-11-30, `NormalizationTest.txt` on 2026-11-30 and `PropList.txt` on 2026-12-01,
and their bytes are the bytes of the same files in `UCD.zip` there.

    191463abfbd202703c6fd6776a92a23ac44ec65e0476a7f95aa91ca492cef29b  DerivedCombiningClass.txt
    24c7fed1195c482faaefd5c1e7eb821c5ee1fb6de07ecdbaa64b56a99da22c08  DerivedCoreProperties.txt
    71fd6a206a2c0cdd41feb6b7f656aa31091db45e9cedc926985d718397f9e488  DerivedNormalizationProps.txt
    d6b51d1d2ae5c33b451b7ed994b48f1f4dc62b2272a5831e7fd418514a6bae89  GraphemeBreakProperty.txt
    e2d134d2c52919bace503ebb6a551c1855fe1a1faec18478c78fff254a1793ec  GraphemeBreakTest.txt
    2cb2bb9455cda83e8481541ecf5b6dfda66a3bb89efa3fa7c5297eccf607b72b  emoji-data.txt
    2e1efc1dcb59c575eedf5ccae60f95229f706ee6d031835247d843c11d96470c  UnicodeData.txt
    d62e5bab70ca74f099343f71224fa051cb1fdd61a1ab45c0488c44cfc0b6102e  DerivedGeneralCategory.txt
    17bb07f5e37f995351ddcef393c04464a9e3891ed0c0bd56a03a5c5e400a6326  Jamo.txt
    5019ffd530751a741900c849c0e010332f142a3612234639bd200b82138a87db  NormalizationTest.txt
    130dcddcaadaf071008bdfce1e7743e04fdfbc910886f017d9f9ac931d8c64dd  PropList.txt
    e7a93b009565cfce55919a381437ac4db883e9da2126fa28b91d12732bc53d96  LICENSE-UNICODE.txt

Those hashes are provenance, not protection: they say which bytes were taken, and
anyone can check them against unicode.org. The thing that actually guards this
directory is `tests/unicode_data.rs`, which fails if the table and these files stop
agreeing.

## Why the version is 17.0.0 and not the newest

The victim application used to check this product counts graphemes with a different
implementation on purpose, so that a bug in the counter cannot stand on both sides of
the comparison. That implementation is `unicode-segmentation` 1.13.3, and it states
Unicode 17.0.0. Two implementations of different versions of the standard would
disagree on real text and the disagreement would look like a bug in one of them.

Upgrading means: replace these eleven files, run `cargo test -p nkb-core`, expect
the table tests to name every code point that moved, regenerate - the normalization,
ignorable and character tables and the normalization mappings by copying the files
the tests wrote - and move the victim's dependency in the same commit.

## Licence

Unicode License V3, the full text of which is in `LICENSE-UNICODE.txt`. It permits
redistribution provided the copyright and permission notice travels with the copies,
which is what that file is for. It is a permissive licence and imposes no condition
that conflicts with GPL-3.0, under which the rest of this repository is published.

## One warning about the bytes

`emoji-data.txt` contains literal invisible characters - 341 occurrences of
`U+FE0F VARIATION SELECTOR-16` inside its comments. Everywhere else in this
repository that would be a defect, and a guard says so. Here it is upstream content
that has to stay byte for byte, exactly like the pack files under `tests/packs/`
whose broken bytes are the thing being tested. The guard covers `.rs`, `.md` and
`.toml` files and does not reach into this directory, which is deliberate: an
exception carved into a safety check is a door, and no door was carved.
