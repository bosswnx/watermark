use assert_cmd::prelude::*;
use std::process::Command;
use std::fs;
use std::path::PathBuf;
use std::fs::create_dir_all;

fn detect_font() -> Option<PathBuf> {
    let candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ];
    for c in candidates { if std::path::Path::new(c).exists() { return Some(PathBuf::from(c)); } }
    None
}

#[test]
fn watermark_single_image_creates_output() {
    let font = detect_font().expect("No test font found on system");
    // Use a fixed tests/output directory to avoid polluting the repo root
    let base_out = PathBuf::from("tests/output");
    if base_out.exists() {
        // best-effort cleanup
        std::fs::remove_dir_all(&base_out).ok();
    }
    create_dir_all(&base_out).unwrap();

    // Arrange: copy sample image into temp dir
    let src = PathBuf::from("tests/fixtures/testcase.jpg");
    assert!(src.exists(), "Missing test image: {:?}", src);
    let input_dir = base_out.join("sample");
    create_dir_all(&input_dir).unwrap();
    let dst = input_dir.join("testcase.jpg");
    fs::copy(&src, &dst).expect("copy test image");

    // Act: run binary on that file
    let mut cmd = Command::cargo_bin("exif_watermark").unwrap();
    cmd.args([
        "--path", dst.to_str().unwrap(),
        "--font", font.to_str().unwrap(),
        "--size", "24",
        "--color", "FFFFFFCC",
        "--position", "bottom-right",
        "--margin", "16",
    ]);
    cmd.assert().success();

    // Assert: output file exists in <dir>_watermark
    // 程序会在原目录下创建 `<原目录名>_watermark` 子目录
    let outdir = input_dir.join("sample_watermark");
    let outfile = outdir.join("testcase.jpg");
    assert!(outfile.exists(), "expected output file does not exist: {:?}", outfile);
}


