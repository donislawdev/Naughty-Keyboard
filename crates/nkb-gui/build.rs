// Compiles the interface, and puts the program's icon, the file's details and
// the manifest into the executable. The first is one call, one entry point - see
// ui/all.slint for why a second call would silently discard the first.

// A build script that cannot build has nothing to fall back to, and the message
// is the whole point: it names the file and the line the Slint compiler
// rejected. The workspace bans `expect` in product code because a panic there
// lands in someone else's CI. Nothing this script does ever runs on a user's
// machine.
#![allow(clippy::expect_used)]

// Shared with the build script of `nkb`, so both programs describe themselves
// one way - why it lives there: the module's own header.
#[path = "../nkb-cli/file_details.rs"]
mod file_details;

fn main() {
    // The language behaviour of Slint 1.18, named. A Slint release that changes
    // how the language behaves applies the change only to a project that asks
    // for that release's edition. Edition 1.19 sizes elements made with `if`
    // and `for` like any other and lets a size that only some states set keep
    // its default, which moves layouts the renders and the window measurements
    // were taken on, so taking it is a change of its own with renders of its
    // own. Without an edition the compiler prints a note on every build. The
    // `slint!` blocks in the tests name the same edition.
    let config = slint_build::CompilerConfiguration::new().with_edition((1, 18));
    slint_build::compile_with_config("ui/all.slint", config).expect("the interface must compile");
    compile_rebuilt_windows();
    embed_resources();
}

/// The rebuilt windows (`D228`), into a file of their own: they are written
/// for the language of Slint 1.19 and share no part with the old ones, which go
/// away one by one. The library reads the file as `nkb_gui::look`.
fn compile_rebuilt_windows() {
    let config = slint_build::CompilerConfiguration::new().with_edition((1, 19));
    let folder = std::env::var_os("OUT_DIR").expect("cargo names the folder for what is built");
    let output = std::path::Path::new(&folder).join("look.rs");
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/look/all.slint");
    let read = slint_build::compile_with_output_path(input, output, config)
        .expect("the rebuilt interface must compile");
    for file in read {
        println!("cargo:rerun-if-changed={}", file.display());
    }
}

/// The icon a file manager, a desktop shortcut and the taskbar show for
/// `nkb-gui.exe`, and the details its Properties and the task manager read -
/// what the program is, which version, whose, under which licence.
///
/// All of it lives inside the executable and nowhere beside it, so on Windows this
/// compiles `assets/nkb-gui.rc` - which includes the version block
/// `file_details.rs` writes - and links the result into `nkb-gui` alone: the
/// library and the tests do not carry it. On every other target nothing is
/// compiled, which is the right answer there: the window's own icon
/// (`Tokens.app-icon`) is drawn by Slint on all of them, and the year the
/// About window names reaches the code on all of them.
///
/// ⚠️ A Windows build that cannot compile the resource fails instead of building
/// a program without its icon. `manifest_required` is what asks for that: with
/// `manifest_optional` a machine with no resource compiler would build quietly
/// and the missing icon would be noticed on someone else's desktop. The
/// resource compiler ships with the Windows SDK, which an MSVC toolchain needs
/// for linking anyway.
fn embed_resources() {
    // Cargo does not know this script reads these files. Listing them is not
    // free: once a script names any file, only the named ones make it run
    // again, and the interface's own files are named by `slint_build::compile`.
    // The details' words live in the two manifests.
    println!("cargo:rerun-if-changed=assets/nkb-gui.rc");
    println!("cargo:rerun-if-changed=assets/edamame.ico");
    println!("cargo:rerun-if-changed=assets/nkb-gui.manifest");
    println!("cargo:rerun-if-changed=../nkb-cli/file_details.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    file_details::describe(
        &file_details::Program {
            name: "nkb-gui",
            description: "Naughty Keyboard",
        },
        std::path::Path::new("assets/nkb-gui.rc"),
    );
}
