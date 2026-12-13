#![cfg(feature = "session-dbus")]

use easy_tailscale_system_integration::file_picker::{Kind, Selection, choose};
use std::path::PathBuf;

// Explicit hosted fixture only; never automatically opens a user's chooser.
#[test]
#[ignore = "requires an isolated real desktop portal and Wayland input fixture"]
fn native_file_and_folder_dialogs() {
    assert_eq!(
        std::env::var("EASYTAILSCALE_REAL_PICKER_FIXTURE").as_deref(),
        Ok("1")
    );
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    async_io::block_on(async {
        assert!(matches!(
            choose(Kind::File).await,
            Selection::Selected(path) if path == home.join("fixture file.txt")
        ));
        println!("REAL_PICKER: FILE_PASS");
        assert!(matches!(
            choose(Kind::Directory).await,
            Selection::Selected(path) if path == home.join("fixture-folder")
        ));
        println!("REAL_PICKER: DIRECTORY_PASS");
        assert!(matches!(choose(Kind::File).await, Selection::Cancelled));
        println!("REAL_PICKER: CANCEL_PASS");
    });
}
