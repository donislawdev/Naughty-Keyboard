//! Where the workspace is, and every `.rs` file under a directory of it, for the
//! guards that read the sources: those of this package, through `repo_text`, the
//! one on the doors of the keystrokes (`nkb-app`), the one on the package with
//! `unsafe` (`nkb-sys`) and the one on standard output (`nkb-cli`). The guards of
//! other packages include this with a `#[path]`.

use std::path::{Path, PathBuf};

/// The root of the workspace. Every package stands at `crates/<name>`, and the
/// path is of the package whose test includes this.
pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the workspace root must be two levels above this package")
        .to_path_buf()
}

/// Every `.rs` file under a directory, recursively. A directory that is not there
/// adds nothing, so each guard checks that it found files at all. An entry that
/// cannot be read fails the guard, because a file it did not see is a file it
/// did not check.
pub fn rust_files(dir: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            rust_files(&path, into);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            into.push(path);
        }
    }
}
