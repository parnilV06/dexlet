//! Generates a deterministic multi-resolution Aurora Dexlet `.ico`
//! (`16×16`, `32×32`, `48×48`, `256×256`) and embeds it + version metadata
//! into `dexlet-overlay.exe` on Windows.

fn main() {
    #[cfg(windows)]
    {
        if let Err(err) = embed_windows_resources() {
            println!("cargo:warning=failed to embed Windows icon resources: {err}");
        }
    }
}

#[cfg(windows)]
fn embed_windows_resources() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR")?);
    let ico_path = out_dir.join("dexlet.ico");
    let ico_bytes = generate_dexlet_ico(&[16, 32, 48, 256]);
    std::fs::write(&ico_path, ico_bytes)?;

    let mut res = winresource::WindowsResource::new();
    res.set_icon(&ico_path.to_string_lossy());
    res.set("ProductName", "Dexlet");
    res.set(
        "FileDescription",
        "Dexlet — Lightweight Local-First Desktop Companion Overlay",
    );
    res.set("ProductVersion", env!("CARGO_PKG_VERSION"));
    res.set("FileVersion", env!("CARGO_PKG_VERSION"));
    res.set("OriginalFilename", "dexlet-overlay.exe");
    res.set("CompanyName", "Dexlet");
    res.set("LegalCopyright", "Copyright 2026 Parnil Vyawahare");
    res.compile()?;
    Ok(())
}

/// Build an uncompressed 32-bit BGRA BMP-in-ICO containing the Dexlet hexagon
/// (`#2AEAB9` outer body, `#061826` inner visor, `#2AEAB9` pill eyes).
#[cfg(windows)]
fn generate_dexlet_ico(sizes: &[u32]) -> Vec<u8> {
    let mut images: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &size in sizes {
        images.push((size, build_bmp_dib(size)));
    }

    let count = images.len() as u16;
    let mut out = Vec::new();
    // ICONDIR header (6 bytes)
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + (images.len() as u32) * 16u32;
    for (size, data) in &images {
        let dim_byte = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dim_byte); // width
        out.push(dim_byte); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bit count
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }

    for (_, data) in images {
        out.extend_from_slice(&data);
    }
    out
}

#[cfg(windows)]
fn build_bmp_dib(size: u32) -> Vec<u8> {
    let w = size;
    let h = size;
    let and_stride = w.div_ceil(32) * 4;
    let pixel_bytes = (w * h * 4) as usize;
    let and_bytes = (and_stride * h) as usize;
    let mut dib = Vec::with_capacity(40 + pixel_bytes + and_bytes);

    // BITMAPINFOHEADER (40 bytes)
    dib.extend_from_slice(&40u32.to_le_bytes());
    dib.extend_from_slice(&(w as i32).to_le_bytes());
    dib.extend_from_slice(&((h * 2) as i32).to_le_bytes()); // XOR + AND height
    dib.extend_from_slice(&1u16.to_le_bytes()); // planes
    dib.extend_from_slice(&32u16.to_le_bytes()); // bpp
    dib.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    dib.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0i32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());
    dib.extend_from_slice(&0u32.to_le_bytes());

    let mut and_mask = vec![0u8; and_bytes];

    // Bottom-up BGRA rows.
    for row in (0..h).rev() {
        let ny = ((row as f32 + 0.5) / h as f32 - 0.5) * 2.0;
        let mask_row_offset = ((h - 1 - row) * and_stride) as usize;
        for col in 0..w {
            let nx = ((col as f32 + 0.5) / w as f32 - 0.5) * 2.0;
            let [r, g, b, a] = sample_mascot_pixel(nx, ny);
            dib.extend_from_slice(&[b, g, r, a]);
            if a < 128 {
                let byte_idx = mask_row_offset + (col / 8) as usize;
                let bit = 7 - (col % 8);
                and_mask[byte_idx] |= 1 << bit;
            }
        }
    }

    dib.extend_from_slice(&and_mask);
    dib
}

#[cfg(windows)]
fn in_flat_hex(x: f32, y: f32, hw: f32, hh: f32) -> bool {
    let ax = x.abs();
    let ay = y.abs();
    if ay > hh || ax > hw {
        return false;
    }
    let inner = hw * 0.56;
    if ax <= inner {
        return true;
    }
    let t = (ax - inner) / (hw - inner);
    ay <= hh * (1.0 - t)
}

#[cfg(windows)]
fn sample_mascot_pixel(nx: f32, ny: f32) -> [u8; 4] {
    const MINT: [u8; 4] = [0x2A, 0xEA, 0xB9, 0xFF];
    const ABYSS: [u8; 4] = [0x06, 0x18, 0x26, 0xFF];

    // Outer hexagon body
    if in_flat_hex(nx, ny, 0.88, 0.78) {
        // Inner visor
        if in_flat_hex(nx, ny + 0.02, 0.62, 0.42) {
            // Left and right pill eyes
            let in_left_eye = (nx + 0.22).abs() <= 0.09 && (ny + 0.02).abs() <= 0.17;
            let in_right_eye = (nx - 0.22).abs() <= 0.09 && (ny + 0.02).abs() <= 0.17;
            if in_left_eye || in_right_eye {
                return MINT;
            }
            return ABYSS;
        }
        return MINT;
    }
    [0, 0, 0, 0]
}
