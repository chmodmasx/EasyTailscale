#![cfg(feature = "session-dbus")]

use easy_tailscale_system_integration::file_picker::{Kind, Selection, choose};

#[test]
#[ignore = "requires explicitly isolated private portal fixture"]
fn private_portal_picker() {
    assert_eq!(
        std::env::var("EASYTAILSCALE_TEST_PRIVATE_BUS").as_deref(),
        Ok("1")
    );
    async_io::block_on(async {
        assert!(matches!(
            choose(Kind::File).await,
            Selection::Selected(path) if path == std::path::Path::new("/synthetic/example file.txt")
        ));
        assert!(matches!(
            choose(Kind::Directory).await,
            Selection::Cancelled
        ));
        assert!(matches!(choose(Kind::File).await, Selection::Invalid));
    });
}
