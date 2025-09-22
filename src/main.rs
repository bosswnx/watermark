use anyhow::{anyhow, Context, Result};
use clap::{ArgGroup, Parser, ValueEnum};
use exif::{Tag, Value};
use image::{DynamicImage, GenericImageView, ImageBuffer, Rgba};
use imageproc::drawing::{draw_text_mut};
use rusttype::{Font, Scale};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
enum Position {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

#[derive(Parser, Debug)]
#[command(name = "exif_watermark", version, about = "Add shooting date watermark from EXIF", long_about = None)]
#[command(group(ArgGroup::new("input").required(true).args(["path"])))]
struct Cli {
    /// Path to image file or directory containing images
    #[arg(short, long, value_name = "PATH")]
    path: PathBuf,

    /// TrueType font file path (.ttf)
    #[arg(short = 'f', long = "font", value_name = "TTF_PATH")]
    font_path: PathBuf,

    /// Font size in pixels
    #[arg(short = 's', long = "size", default_value_t = 32u32)]
    font_size: u32,

    /// Font color in hex RGBA, e.g. FF0000FF (red, opaque)
    #[arg(short = 'c', long = "color", default_value = "FFFFFFFF")]
    color: String,

    /// Position on the image
    #[arg(short = 'p', long = "position", value_enum, default_value_t = Position::BottomRight)]
    position: Position,

    /// Margin from edges in pixels
    #[arg(long = "margin", default_value_t = 16u32)]
    margin: u32,
}

fn parse_rgba_hex(s: &str) -> Result<Rgba<u8>> {
    let hex = s.trim();
    if !(hex.len() == 6 || hex.len() == 8) { return Err(anyhow!("Color must be 6(RGB) or 8(RGBA) hex chars")); }
    let r = u8::from_str_radix(&hex[0..2], 16)?;
    let g = u8::from_str_radix(&hex[2..4], 16)?;
    let b = u8::from_str_radix(&hex[4..6], 16)?;
    let a = if hex.len() == 8 { u8::from_str_radix(&hex[6..8], 16)? } else { 0xFF };
    Ok(Rgba([r, g, b, a]))
}

fn read_exif_date(image_path: &Path) -> Result<Option<String>> {
    let file = File::open(image_path).with_context(|| format!("open image for EXIF: {}", image_path.display()))?;
    let mut bufreader = BufReader::new(file);
    let exifreader = match exif::Reader::new().read_from_container(&mut bufreader) {
        Ok(r) => r,
        Err(_) => return Ok(None),
    };
    let field = exifreader.get_field(Tag::DateTimeOriginal, exif::In::PRIMARY)
        .or_else(|| exifreader.get_field(Tag::DateTime, exif::In::PRIMARY));
    if let Some(f) = field {
        match &f.value {
            Value::Ascii(vecs) if !vecs.is_empty() => {
                if let Ok(s) = std::str::from_utf8(&vecs[0]) {
                    // Typically "YYYY:MM:DD HH:MM:SS"
                    let date = s.trim();
                    let ymd = &date[0..10].replace(':', "-");
                    return Ok(Some(ymd.to_string()));
                }
            }
            _ => {}
        }
    }
    Ok(None)
}

fn compute_position(img: &DynamicImage, text: &str, font: &Font<'_>, scale: Scale, position: Position, margin: u32) -> (u32, u32) {
    let (img_w, img_h) = img.dimensions();
    let v_metrics = font.v_metrics(scale);
    let glyphs: Vec<_> = font.layout(text, scale, rusttype::point(0.0, 0.0 + v_metrics.ascent)).collect();
    let width: i32 = glyphs.iter().rev().filter_map(|g| g.pixel_bounding_box().map(|bb| bb.max.x)).next().unwrap_or(0)
        - glyphs.iter().filter_map(|g| g.pixel_bounding_box().map(|bb| bb.min.x)).next().unwrap_or(0);
    let height: i32 = (v_metrics.ascent - v_metrics.descent).ceil() as i32;

    let mw = margin as i32;
    let mh = margin as i32;
    let x = match position {
        Position::TopLeft | Position::BottomLeft => mw,
        Position::TopRight | Position::BottomRight => img_w as i32 - width - mw,
        Position::Center => (img_w as i32 - width) / 2,
    };
    let y = match position {
        Position::TopLeft | Position::TopRight => mh + height,
        Position::BottomLeft | Position::BottomRight => img_h as i32 - mh,
        Position::Center => (img_h as i32 + height) / 2,
    };
    (x.max(0) as u32, y.max(0) as u32)
}

fn is_supported_image(path: &Path) -> bool {
    if let Some(ext) = path.extension().and_then(|e| e.to_str()).map(|s| s.to_lowercase()) {
        return matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "bmp" | "tif" | "tiff");
    }
    false
}

fn destination_dir_for(input: &Path) -> Result<PathBuf> {
    let dir = if input.is_dir() { input } else { input.parent().unwrap_or(Path::new(".")) };
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("output");
    let target = dir.join(format!("{}_watermark", name));
    Ok(target)
}

fn process_one_image(img_path: &Path, font: &Font<'_>, color: Rgba<u8>, scale: Scale, position: Position, margin: u32, out_dir: &Path) -> Result<()> {
    let mut img = image::open(img_path).with_context(|| format!("open image: {}", img_path.display()))?;
    let watermark_text = match read_exif_date(img_path)? {
        Some(s) => s,
        None => String::from("Unknown Date"),
    };
    let (x, y) = compute_position(&img, &watermark_text, font, scale, position, margin);
    draw_text_mut(&mut img, color, x as i32, y as i32, scale, font, &watermark_text);

    fs::create_dir_all(out_dir).with_context(|| format!("create dir: {}", out_dir.display()))?;
    let file_name = img_path.file_name().unwrap();
    let dest = out_dir.join(file_name);
    img.save(&dest).with_context(|| format!("save image: {}", dest.display()))?;
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let color = parse_rgba_hex(&cli.color)?;
    let font_data = fs::read(&cli.font_path).with_context(|| format!("read font: {}", cli.font_path.display()))?;
    let font = Font::try_from_vec(font_data).ok_or_else(|| anyhow!("Failed to parse font"))?;
    let scale = Scale { x: cli.font_size as f32, y: cli.font_size as f32 };

    let input_path = cli.path.canonicalize().with_context(|| format!("canonicalize: {}", cli.path.display()))?;
    let out_dir = destination_dir_for(&input_path)?;

    if input_path.is_file() {
        if !is_supported_image(&input_path) { return Err(anyhow!("Unsupported image type: {}", input_path.display())); }
        process_one_image(&input_path, &font, color, scale, cli.position, cli.margin, &out_dir)?;
    } else if input_path.is_dir() {
        for entry in WalkDir::new(&input_path).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() && is_supported_image(path) {
                let rel = path.strip_prefix(&input_path).unwrap_or(path);
                let dest_dir = out_dir.join(rel.parent().unwrap_or(Path::new("")));
                process_one_image(path, &font, color, scale, cli.position, cli.margin, &dest_dir)?;
            }
        }
    } else {
        return Err(anyhow!("Path is neither file nor directory: {}", input_path.display()));
    }

    println!("Done. Output: {}", out_dir.display());
    Ok(())
}
