mod adapter;
pub mod appearance;

pub use adapter::TauriTray;
pub use appearance::{Os, TrayAppearance, TrayImage, appearance};

use tauri::image::Image;

// Rows 0 through 99, overflow, then the macOS template. Linux shares Windows zero.
const ICONS: &[[&[u8]; 2]; 102] = include!(concat!(env!("OUT_DIR"), "/icons.rs"));

fn image(icon: &TrayImage) -> tauri::Result<Image<'static>> {
    let bytes = match *icon {
        TrayImage::Glyph { dot } => {
            ICONS[if cfg!(target_os = "macos") { 101 } else { 0 }][dot as usize]
        }
        TrayImage::Count { count, dot } => ICONS[count as usize][dot as usize],
        TrayImage::Overflow { dot } => ICONS[100][dot as usize],
        TrayImage::CannotFetch => include_bytes!("../../../../icons/tray/!.png"),
    };
    Image::from_bytes(bytes)
}

pub fn initial_image() -> tauri::Result<Image<'static>> {
    image(&TrayImage::Glyph { dot: false })
}

#[test]
fn embedded_icons_decode_at_tray_sizes() {
    for (index, [plain, dot]) in ICONS.iter().enumerate() {
        let size = if index == 101 { 44 } else { 32 };
        assert_ne!(plain, dot);
        for bytes in [plain, dot] {
            let icon = Image::from_bytes(bytes).unwrap();
            assert_eq!((icon.width(), icon.height()), (size, size));
        }
    }
    let error = image(&TrayImage::CannotFetch).unwrap();
    assert_eq!((error.width(), error.height()), (32, 32));
}
