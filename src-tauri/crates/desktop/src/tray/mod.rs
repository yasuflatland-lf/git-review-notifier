mod adapter;
mod appearance;

pub use adapter::TauriTray;

use appearance::TrayImage;
use pr_nudger_infrastructure::os::Os;
use tauri::image::Image;

const OVERFLOW: usize = 100;

// build.rs indexes both tables by count, with 100 for overflow.
// Linux shares the Windows zero glyph. macOS starts with the plain bell.
const ICONS: &[[&[u8]; 2]; 101] = include!(concat!(env!("OUT_DIR"), "/icons.rs"));
const MACOS: &[&[u8]; 101] = include!(concat!(env!("OUT_DIR"), "/macos.rs"));

fn image(icon: &TrayImage, os: Os) -> tauri::Result<Image<'static>> {
    let bytes = match *icon {
        TrayImage::Glyph { .. } if os == Os::MacOs => MACOS[0],
        TrayImage::Glyph { dot } => ICONS[0][dot as usize],
        TrayImage::Badge { count } => MACOS[count as usize],
        TrayImage::OverflowBadge => MACOS[OVERFLOW],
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
    for [plain, dot] in ICONS {
        assert_ne!(plain, dot);
        for bytes in [plain, dot] {
            let icon = Image::from_bytes(bytes).unwrap();
            assert_eq!((icon.width(), icon.height()), (32, 32));
        }
    }
    let error = image(&TrayImage::CannotFetch, Os::Windows).unwrap();
    assert_eq!((error.width(), error.height()), (32, 32));
}

#[cfg(test)]
fn check_corners(icon: &Image<'_>) {
    let width = icon.width() as usize;
    let pixels = icon.rgba().as_chunks::<4>().0;
    for index in [0, width - 1, pixels.len() - width, pixels.len() - 1] {
        assert_eq!(pixels[index][3], 0);
    }
}

#[test]
fn macos_bell_is_a_shape_with_the_mark_cut_out() {
    let bell = initial_image(Os::MacOs).unwrap();
    assert_eq!((bell.width(), bell.height()), (44, 44));
    check_corners(&bell);
    let pixels = bell.rgba().as_chunks::<4>().0;
    assert_eq!(pixels[44 * 3 + 22][3], 0, "no square above the bell");
    assert_eq!(pixels[44 * 12 + 22], [0, 0, 0, 255], "bell");
    assert_eq!(pixels[44 * 19 + 14][3], 0, "mark");
}

#[test]
fn macos_images_are_black_and_transparent_only() {
    for (index, bytes) in MACOS.iter().enumerate() {
        let icon = Image::from_bytes(bytes).unwrap();
        for pixel in icon.rgba().as_chunks::<4>().0 {
            assert!(
                pixel[3] == 0 || pixel[..3] == [0, 0, 0],
                "image {index}: {pixel:?}"
            );
        }
    }
}

#[cfg(test)]
fn mac_badge(count: u32) -> TrayImage {
    let state = pr_nudger_application::view_state::TrayState {
        badge: pr_nudger_domain::attention::BadgeCount::new(count),
        new_activity: true,
        cannot_fetch: false,
    };
    appearance::appearance(&state, Os::MacOs).image
}

#[cfg(test)]
fn badge_character(pixels: &[[u8; 4]], width: usize, left: usize) -> char {
    let probe = |x: usize, y: usize| match pixels[(13 + y) * width + left + x] {
        [_, _, _, 0] => 1,
        [0, 0, 0, 255] => 0,
        pixel => panic!("unexpected badge pixel at ({x}, {y}): {pixel:?}"),
    };
    // Sample stroke interiors from top to bottom, avoiding antialiased edges.
    let points = [
        (5, 2),
        (4, 4),
        (7, 5),
        (1, 6),
        (1, 11),
        (7, 12),
        (4, 12),
        (2, 16),
        (6, 16),
    ];
    let pattern = points
        .into_iter()
        .fold(0, |bits, (x, y)| (bits << 1) | probe(x, y));
    match pattern {
        // The center separates 8 from 0 but is antialiased on some other digits.
        0b101_111_011 if probe(5, 8) == 1 => '8',
        0b101_111_011 => '0',
        0b110_000_111 if probe(2, 4) == 1 => '1',
        0b101_000_111 => '2',
        0b101_001_011 => '3',
        0b111_011_101 => '4',
        0b100_101_011 => '5',
        0b110_111_011 => '6',
        0b101_000_110 => '7',
        0b101_101_010 => '9',
        0b010_000_100 if probe(1, 8) == 1 && probe(8, 8) == 1 => '+',
        _ => panic!("unknown badge glyph: {pattern:09b}"),
    }
}

#[test]
fn macos_badges_preserve_the_bell_and_show_distinct_counts() {
    let bell = initial_image(Os::MacOs).unwrap();
    for count in 1..=100 {
        let icon = image(&mac_badge(count), Os::MacOs).unwrap();
        assert_eq!(icon.height(), 44);
        let width = icon.width() as usize;
        let badge_width = match count {
            1..=9 => 34,
            10..=99 => 40,
            _ => 52,
        };
        assert_eq!(width, 44 + 4 + badge_width, "count {count}");
        let pixels = icon.rgba().as_chunks::<4>().0;
        let middle = 48 + badge_width / 2;
        assert_eq!(pixels[5 * width + middle][3], 0, "no outline");
        assert_eq!(pixels[8 * width + middle], [0, 0, 0, 255], "badge");
        check_corners(&icon);
        let expected = if count == 100 {
            "99+".into()
        } else {
            count.to_string()
        };
        let left = 48 + (badge_width - (12 * expected.len() - 2)) / 2;
        let text: String = (0..expected.len())
            .map(|i| badge_character(pixels, width, left + 12 * i))
            .collect();
        assert_eq!(text, expected, "count {count}");
        for (row, plain) in icon
            .rgba()
            .chunks_exact(width * 4)
            .zip(bell.rgba().as_chunks::<{ 44 * 4 }>().0)
        {
            let (left, right) = row.split_at(44 * 4);
            assert_eq!(left, plain, "count {count}");
            assert_eq!(&right[..16], &[0; 16]);
        }
    }
}

#[test]
fn tray_images_match_their_pngs() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../icons/tray");
    let check = |os, icon, file: &str| {
        let expected = Image::from_path(directory.join(file)).unwrap();
        let actual = image(&icon, os).unwrap();
        assert!(actual.rgba() == expected.rgba(), "{os:?} {file}");
    };
    check(Os::MacOs, TrayImage::Glyph { dot: false }, "template.png");
    for count in 1..=99 {
        check(
            Os::MacOs,
            mac_badge(count),
            &format!("macos-badge-{count}.png"),
        );
    }
    check(Os::MacOs, mac_badge(100), "macos-badge-99+.png");
    for dot in [false, true] {
        let suffix = if dot { "-dot" } else { "" };
        for os in [Os::Windows, Os::Linux] {
            check(os, TrayImage::Glyph { dot }, &format!("0{suffix}.png"));
        }
        check(
            Os::Windows,
            TrayImage::Count { count: 5, dot },
            &format!("5{suffix}.png"),
        );
        check(
            Os::Windows,
            TrayImage::Overflow { dot },
            &format!("99+{suffix}.png"),
        );
    }
}
