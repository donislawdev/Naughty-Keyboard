"""Builds the module the website's tools run, before Hugo builds the pages.

    python web/build_tools.py

The module is `crates/nkb-site` in WebAssembly, built the way the browser extension's is
(`extension/build.py`): the same version of `wasm-bindgen`, no path of this machine in it,
and nothing imported but the bridge. What comes out is two scripts in `target/site-tools/`,
which `hugo.toml` mounts beside the scripts of the pages:

- `nkb_site.js`, the bridge as `wasm-bindgen` writes it, an ES module,
- `bytes.js`, the module itself as text.

The module travels as text inside the script, because the pages of the tools forbid
their scripts every connection (`connect-src 'none'`), and loading a file is one. That
is how a browser keeps the promise that nothing typed there is sent anywhere, whatever a
script tries.

Hugo stops when the two are missing, so no page is published with a box that does nothing.
"""

import base64
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "target" / "site-tools"
sys.path.insert(0, str(ROOT / "extension"))

import build  # noqa: E402  the path above is what finds it

# Every visitor of a tool downloads the module, a third longer as text and then packed by
# the server. The one built on 2026-12-23 had 718 KB, most of it the names of the
# characters. A module that grows past this has taken in something a tool does not need,
# such as the catalogue or the sentences of the extension's panel.
LARGEST = 800 * 1024


def as_script(data):
    """The module as a script that hands its bytes over."""
    return "export default \"%s\";\n" % base64.b64encode(data).decode("ascii")


def problems_of(module):
    problems = build.module_problems(module)
    size = module.stat().st_size if module.exists() else 0
    if size > LARGEST:
        problems.append("%s has %d KB and may have %d" % (module.name, size // 1024, LARGEST // 1024))
    return problems


def main():
    work = ROOT / "target" / "site-module"
    try:
        build.build_module(work, package="nkb-site", bridge="web")
    except build.BuildError as error:
        print(error, file=sys.stderr)
        return 2
    module = work / "nkb_site_bg.wasm"
    problems = problems_of(module)
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    OUT.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(work / "nkb_site.js", OUT / "nkb_site.js")
    (OUT / "bytes.js").write_text(as_script(module.read_bytes()), encoding="utf-8", newline="")
    print("%s (module %d KB)" % (OUT, module.stat().st_size // 1024))
    return 0


if __name__ == "__main__":
    sys.exit(main())
