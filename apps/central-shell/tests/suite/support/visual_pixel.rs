// Pixel diff helpers for ENG.QAH.060.202 (Slint screenshot tolerance, CNTRL-T-030).

use image::ColorType;

fn color_difference(a: &[u8; 4], b: &[u8; 4]) -> f32 {
    ((b[0] as f32 - a[0] as f32).powi(2)
        + (b[1] as f32 - a[1] as f32).powi(2)
        + (b[2] as f32 - a[2] as f32).powi(2)
        + (b[3] as f32 - a[3] as f32).powi(2))
    .sqrt()
}

pub fn load_reference_rgba(path: &std::path::Path) -> Result<(u32, u32, Vec<u8>), String> {
    let image = image::open(path).map_err(|e| format!("load reference {}: {e}", path.display()))?;
    let image = image.into_rgba8();
    Ok((image.width(), image.height(), image.into_raw()))
}

pub fn write_rgba_png(
    path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    image::save_buffer(path, rgba, width, height, ColorType::Rgba8)
        .map_err(|e| format!("write png {}: {e}", path.display()))
}

pub fn write_diff_png(
    path: &std::path::Path,
    reference: &[u8],
    screenshot: &[u8],
    width: u32,
    height: u32,
) -> Result<(), String> {
    if reference.len() != screenshot.len() {
        return Err("diff buffer length mismatch".into());
    }
    let mut bytes = Vec::with_capacity(reference.len());
    for (a, b) in reference.chunks_exact(4).zip(screenshot.chunks_exact(4)) {
        if a == b {
            bytes.extend_from_slice(&[a[0], a[1], a[2], 64]);
        } else {
            bytes.extend_from_slice(&[255, 0, 255, 255]);
        }
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    image::save_buffer(path, &bytes, width, height, ColorType::Rgba8)
        .map_err(|e| format!("write diff {}: {e}", path.display()))
}

/// Match Slint screenshot tests: max channel delta < 0.1 or < 1% pixels differ.
pub fn compare_rgba_to_reference(
    reference_path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), String> {
    let update = std::env::var("SLINT_CREATE_SCREENSHOTS").is_ok_and(|v| v == "1")
        || std::env::var("CENTRAL_VISUAL_UPDATE").is_ok_and(|v| v == "1");

    if !reference_path.is_file() {
        if update {
            write_rgba_png(reference_path, width, height, rgba)?;
            return Err(format!(
                "wrote new reference {}; re-run without SLINT_CREATE_SCREENSHOTS / CENTRAL_VISUAL_UPDATE",
                reference_path.display()
            ));
        }
        return Err(format!(
            "missing reference image {} (set SLINT_CREATE_SCREENSHOTS=1 to create)",
            reference_path.display()
        ));
    }

    let (rw, rh, reference) = load_reference_rgba(reference_path)?;
    if rw != width || rh != height {
        if update {
            write_rgba_png(reference_path, width, height, rgba)?;
            return Err(format!(
                "reference size changed; wrote {} — verify and re-run",
                reference_path.display()
            ));
        }
        return Err(format!(
            "size mismatch for {}: reference {rw}x{rh} render {width}x{height}",
            reference_path.display()
        ));
    }

    let mut failed = 0usize;
    let mut max_diff = 0.0f32;
    for (a, b) in reference
        .chunks_exact(4)
        .zip(rgba.chunks_exact(4))
    {
        let ap: &[u8; 4] = a.try_into().unwrap();
        let bp: &[u8; 4] = b.try_into().unwrap();
        if ap != bp {
            failed += 1;
        }
        max_diff = max_diff.max(color_difference(ap, bp));
    }
    let total = reference.len() / 4;
    let pct = failed * 100 / total.max(1);
    if max_diff < 0.1 || pct < 1 {
        return Ok(());
    }

    let diff_path = reference_path.with_extension("diff.png");
    let _ = write_diff_png(&diff_path, &reference, rgba, width, height);

    if update {
        write_rgba_png(reference_path, width, height, rgba)?;
        return Err(format!(
            "updated reference {}; diff saved to {} — re-run without update env to verify",
            reference_path.display(),
            diff_path.display()
        ));
    }

    Err(format!(
        "pixel regression {}: {pct}% pixels differ, max color delta {max_diff:.3} (diff: {})",
        reference_path.display(),
        diff_path.display()
    ))
}

/// Report-only similarity score in [0, 1] when a Figma export PNG exists.
pub fn figma_similarity_score(
    figma_path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Option<f32> {
    if !figma_path.is_file() {
        return None;
    }
    let (fw, fh, reference) = load_reference_rgba(figma_path).ok()?;
    if fw != width || fh != height {
        return None;
    }
    let mut matching = 0usize;
    let total = reference.len() / 4;
    for (a, b) in reference.chunks_exact(4).zip(rgba.chunks_exact(4)) {
        let ap: &[u8; 4] = a.try_into().ok()?;
        let bp: &[u8; 4] = b.try_into().ok()?;
        if color_difference(ap, bp) < 0.25 {
            matching += 1;
        }
    }
    Some(matching as f32 / total as f32)
}