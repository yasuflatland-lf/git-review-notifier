mod adapter;
mod appearance;

pub use adapter::TauriTray;

use crate::os::Os;
use appearance::TrayImage;
use tauri::image::Image;

pub const TRAY_ID: &str = "main";

const OVERFLOW: usize = 100;
const TEMPLATE: usize = 101;

// build.rs writes the rows. Rows 0 through 99 are the counts.
// Linux uses the Windows zero as its glyph.
const ICONS: &[[&[u8]; 2]; 102] = include!(concat!(env!("OUT_DIR"), "/icons.rs"));

fn image(icon: &TrayImage, os: Os) -> tauri::Result<Image<'static>> {
    let bytes = match *icon {
        TrayImage::Glyph { dot } => {
            let row = if os == Os::MacOs { TEMPLATE } else { 0 };
            ICONS[row][dot as usize]
        }
        TrayImage::Count { count, dot } => ICONS[count as usize][dot as usize],
        TrayImage::Overflow { dot } => ICONS[OVERFLOW][dot as usize],
        TrayImage::CannotFetch => include_bytes!("../../../../icons/tray/!.png"),
    };
    Image::from_bytes(bytes)
}

pub fn initial_image(os: Os) -> tauri::Result<Image<'static>> {
    image(&TrayImage::Glyph { dot: false }, os)
}

#[test]
fn embedded_icons_decode_at_tray_sizes() {
    for (index, [plain, dot]) in ICONS.iter().enumerate() {
        let size = if index == TEMPLATE { 44 } else { 32 };
        assert_ne!(plain, dot);
        for bytes in [plain, dot] {
            let icon = Image::from_bytes(bytes).unwrap();
            assert_eq!((icon.width(), icon.height()), (size, size));
        }
    }
    let error = image(&TrayImage::CannotFetch, Os::Windows).unwrap();
    assert_eq!((error.width(), error.height()), (32, 32));
}

#[test]
fn macos_icons_differ_only_around_the_dot() {
    let [plain, dotted] = ICONS[TEMPLATE].map(|bytes| Image::from_bytes(bytes).unwrap());
    let light = [239, 239, 239, 255];
    let black = [0, 0, 0, 255];
    let pixel = |icon: &Image<'_>, x: usize, y: usize| icon.rgba().as_chunks::<4>().0[44 * y + x];
    for icon in [&plain, &dotted] {
        assert_eq!((icon.width(), icon.height()), (44, 44));
        for (x, y) in [(0, 0), (43, 0), (0, 43), (43, 43)] {
            assert_eq!(pixel(icon, x, y)[3], 0);
        }
        assert_eq!(pixel(icon, 22, 3), light);
        assert_eq!(pixel(icon, 22, 12), black);
    }

    assert_eq!(pixel(&plain, 38, 5), light);
    assert_eq!(pixel(&dotted, 38, 5), black);
    for y in 0..44 {
        for x in 0..44 {
            if !(34..=41).contains(&x) || !(1..=9).contains(&y) {
                assert_eq!(pixel(&plain, x, y), pixel(&dotted, x, y));
            }
        }
    }
}

#[test]
fn tray_images_match_their_pngs() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../icons/tray");
    for os in [Os::MacOs, Os::Windows, Os::Linux] {
        let glyph = if os == Os::MacOs { "template" } else { "0" };
        for dot in [false, true] {
            let suffix = if dot { "-dot" } else { "" };
            for (icon, name) in [
                (TrayImage::Count { count: 5, dot }, "5"),
                (TrayImage::Overflow { dot }, "99+"),
                (TrayImage::Glyph { dot }, glyph),
            ] {
                let file = format!("{name}{suffix}.png");
                let expected = Image::from_path(directory.join(&file)).unwrap();
                assert_eq!(
                    image(&icon, os).unwrap().rgba(),
                    expected.rgba(),
                    "{os:?} {file}"
                );
            }
        }
    }
}
