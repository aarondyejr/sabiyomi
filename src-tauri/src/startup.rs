use std::path::Path;

use rfd::{MessageDialog, MessageLevel};
use sabiyomi_core::error::CoreError;

/// A system message box, for when there's no window to show an error in.
/// The app quits once it's closed.
pub fn show_error_and_exit(e: &CoreError, data_folder: &Path) {
    let dialog = MessageDialog::new()
        .set_level(MessageLevel::Error)
        .set_title("Sabiyomi can't start")
        .set_description(describe(e, data_folder));

    // On its own thread, because the box needs the main one to be running.
    std::thread::spawn(move || {
        dialog.show();
        std::process::exit(1);
    });
}

fn describe(e: &CoreError, data_folder: &Path) -> String {
    let advice = if e.is_from_newer_version() {
        "Your library was last used by a newer version of Sabiyomi. Install the latest version to open it."
    } else {
        "Your library couldn't be opened. Check that your disk isn't full and that nothing is blocking the folder below, then try again."
    };

    format!(
        "{advice}\n\nLibrary folder:\n{}\n\nDetails:\n{}",
        data_folder.display(),
        e.details()
    )
}
