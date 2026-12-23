//! README banner and application icons, drawn from the story illustrations.
use crate::{
    browser::{Browser, Screen, file_url},
    builder::{escape, render},
    paths,
};
use anyhow::{Context, Result};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{
    ExtendedColorType, ImageEncoder, Rgba, RgbaImage,
    codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder},
    imageops::{self, FilterType},
};
use serde::Deserialize;
use std::{fs, path::Path};

const BANNER: &str = include_str!("../web/branding/banner.html");
const ARTWORK: &str = "stories/2026-06-30_estrela-voou/images";
/// Outer edge of the black ring in the 1024x1024 logo, measured from the artwork.
const CENTER: (u32, u32) = (514, 505);
const RADIUS: u32 = 489;
const CREAM: Rgba<u8> = Rgba([253, 240, 190, 255]);

#[derive(Deserialize)]
struct Pill {
    label: String,
    tone: String,
}

#[derive(Deserialize)]
struct Banner {
    eyebrow: String,
    title_white: String,
    title_gold: String,
    subtitle: String,
    description: String,
    device_badge: String,
    status_right: String,
    pills: Vec<Pill>,
}

fn banner_page(root: &Path) -> Result<String> {
    let config: Banner =
        serde_json::from_value(paths::read_json(&root.join("tools/branding.json"))?)
            .context("Invalid tools/branding.json")?;
    let picture = |name: &str| -> Result<String> {
        let bytes = fs::read(root.join(ARTWORK).join(name))?;
        Ok(format!("data:image/jpeg;base64,{}", STANDARD.encode(bytes)))
    };
    let pills = config
        .pills
        .iter()
        .map(|pill| {
            let (tone, label) = (escape(&pill.tone), escape(&pill.label));
            format!(r#"<span class="pill {tone}">{label}</span>"#)
        })
        .collect::<Vec<_>>()
        .join("\n        ");
    let values = [
        ("EYEBROW", escape(&config.eyebrow)),
        ("TITLE_WHITE", escape(&config.title_white)),
        ("TITLE_GOLD", escape(&config.title_gold)),
        ("SUBTITLE", escape(&config.subtitle)),
        ("DESCRIPTION", escape(&config.description)),
        ("DEVICE_BADGE", escape(&config.device_badge)),
        ("STATUS_RIGHT", escape(&config.status_right)),
        ("SCENE", picture("p10.jpg")?),
        ("LOGO", picture("logo.jpg")?),
        ("PILLS", pills),
    ];
    render(BANNER, |name| {
        let (_, value) = values.iter().find(|(key, _)| *key == name)?;
        Some(value)
    })
}

/// Render the 1120x360 banner at double density, transparent around its card.
pub fn draw_banner(root: &Path, output: &Path) -> Result<()> {
    let folder = tempfile::tempdir()?;
    let page = folder.path().join("banner.html");
    fs::write(&page, banner_page(root)?)?;
    let mut browser = Browser::launch(Screen {
        scale: 2,
        ..Screen::new(1120, 360)
    })?;
    browser.open(&file_url(&page)?)?;
    paths::write(output, browser.screenshot(true)?)
}

/// Round medallion with a smooth, transparent outside.
fn medallion(logo: &RgbaImage, size: u32) -> RgbaImage {
    let side = RADIUS * 2;
    let art = imageops::crop_imm(logo, CENTER.0 - RADIUS, CENTER.1 - RADIUS, side, side).to_image();
    let mut art = imageops::resize(&art, size, size, FilterType::Lanczos3);
    let radius = f64::from(size) / 2.0;
    for (x, y, pixel) in art.enumerate_pixels_mut() {
        let distance = (f64::from(x) + 0.5 - radius).hypot(f64::from(y) + 0.5 - radius);
        pixel[3] = ((radius - distance + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    art
}

/// Cream square with a centred medallion that covers `percent` of the side.
fn full_bleed(logo: &RgbaImage, size: u32, percent: u32) -> RgbaImage {
    let mut canvas = RgbaImage::from_pixel(size, size, CREAM);
    let inner = size * percent / 100;
    let offset = i64::from((size - inner) / 2);
    imageops::overlay(&mut canvas, &medallion(logo, inner), offset, offset);
    canvas
}

/// Write the icons used by the site and by every page.
pub fn draw_icons(root: &Path, output: &Path) -> Result<Vec<String>> {
    let logo = image::open(root.join(ARTWORK).join("logo.jpg"))?.to_rgba8();
    let icons = [
        ("icon-192.png", medallion(&logo, 192)),
        ("icon-512.png", medallion(&logo, 512)),
        // Android masks keep a circle of 80% of the side.
        ("icon-maskable-512.png", full_bleed(&logo, 512, 80)),
        ("apple-touch-icon.png", full_bleed(&logo, 180, 90)),
        ("favicon-64.png", medallion(&logo, 64)),
    ];
    let mut names = Vec::new();
    for (name, icon) in icons {
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Best, PngFilter::Adaptive)
            .write_image(
                icon.as_raw(),
                icon.width(),
                icon.height(),
                ExtendedColorType::Rgba8,
            )?;
        paths::write(&output.join(name), png)?;
        names.push(name.to_owned());
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    fn check_icons(folder: &Path) {
        for (name, size, round) in [
            ("icon-192.png", 192, true),
            ("icon-512.png", 512, true),
            ("icon-maskable-512.png", 512, false),
            ("apple-touch-icon.png", 180, false),
            ("favicon-64.png", 64, true),
        ] {
            let icon = image::open(folder.join(name)).unwrap().to_rgba8();
            assert_eq!(icon.dimensions(), (size, size), "{name}");
            assert_eq!(icon.get_pixel(0, 0)[3] == 0, round, "{name}");
            assert_eq!(icon.get_pixel(size / 2, size / 2)[3], 255, "{name}");
        }
    }

    #[test]
    fn icons_keep_their_sizes_and_transparency() {
        check_icons(&root().join("web/icons"));
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(draw_icons(root(), temp.path()).unwrap().len(), 5);
        check_icons(temp.path());
    }

    #[test]
    fn banner_is_a_card_with_transparent_corners() {
        let path = root().join("04. Documentation/header-banner.png");
        let banner = image::open(path).unwrap().to_rgba8();
        assert_eq!(banner.dimensions(), (2240, 720));
        for (x, y) in [(0, 0), (2239, 0), (0, 719), (2239, 719)] {
            assert_eq!(banner.get_pixel(x, y)[3], 0);
        }
        assert_eq!(banner.get_pixel(1120, 360)[3], 255);
        let page = banner_page(root()).unwrap();
        assert!(page.contains("POCKET") && !page.contains("{{"));
    }
}
