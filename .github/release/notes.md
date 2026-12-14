## Download

`nkb` is the command line and `nkb-gui` the palette, one archive for each system: Windows x64, macOS on
Apple silicon and Linux x64. What each needs, and how to start it, is under
[Get it](https://github.com/donislawdev/Naughty-Keyboard#get-it).

Every release but a release candidate also has a Windows installer with both programs, the `.msi`, for
every account on the machine: it puts the palette in the Start menu and `nkb` on the system `PATH`.

The browser extension is in three files: `nkb-extension_VERSION_chrome.zip` for Chrome and Edge,
`nkb-extension_VERSION_firefox.zip` for Firefox, and `nkb-extension_VERSION_source.tar.gz`, the source
both were built from. How to install it, and what it reads, is under
[The browser extension](https://github.com/donislawdev/Naughty-Keyboard#the-browser-extension).

The Windows programs, and the installer where there is one, are signed, with a timestamp. The macOS bundles are signed and notarised by Apple,
with the ticket stapled inside, so keep each `.app` and the link next to it together. The Linux programs
are not signed.

## Check what you downloaded

The four files whose names start with `verify-` are for checking a download, and sit together at the end
of this list. Compare an archive with `verify-SHA256SUMS.txt`, or ask for the statements made about it:

<!-- verify-commands -->

The first works for every file, the next two for the archives of the programs and of the extension, and
the last two for the Linux archives, the three files of the extension and the bill of materials,
`verify-naughty-keyboard_VERSION.spdx.json`. What each one answers, and why a
signed archive needs `--predicate-type`, is under
[Checking a download](https://github.com/donislawdev/Naughty-Keyboard#checking-a-download).
