//! The system's own window for choosing a folder, and its file manager.
//!
//! Behind a trait, so that what a page does with their answers is tested
//! without either on the screen.

use std::path::Path;

use nkb_adapters::system_folders::{PickAnswer, PickRequest, ShowAnswer};

/// What a page asks the system for.
pub trait FolderSystem {
    /// Shows the window for choosing a folder, answering through `answer`.
    fn pick(&self, request: PickRequest, answer: PickAnswer);
    /// Opens `folder` in the file manager, answering through `answer`.
    fn show(&self, folder: &Path, answer: ShowAnswer);
}

/// The system's own.
#[derive(Debug, Default)]
pub struct SystemFolders;

impl FolderSystem for SystemFolders {
    fn pick(&self, request: PickRequest, answer: PickAnswer) {
        nkb_adapters::system_folders::pick_folder(request, answer);
    }

    fn show(&self, folder: &Path, answer: ShowAnswer) {
        nkb_adapters::system_folders::show_folder(folder, answer);
    }
}
