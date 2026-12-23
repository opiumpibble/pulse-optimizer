//! Generate ICO file from procedural icon
//! Run with: cargo run --bin gen_icon

use std::fs::File;
use std::io::Write;

fn main() {
    // Generate 64x64 RGBA using the same logic as app_icon()
    const W: usize = 64;
    const H: usize = 64;
    let mut rgba = vec![0u8; W * H * 4];

    for y in 0..H {
        for x in 0..W {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let radius = 14.0_f32;
            let cx = fx.clamp(radius, W as f32 - radius);
            let cy = fy.clamp(radius, H as f32 - radius);
            let dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            if dist > radius {
                continue;
            }
            let edge_alpha = (radius - dist).clamp(0.0, 1.0);
            let t = ((fx + fy) / (W as f32 + H as f32)).clamp(0.0, 1.0);
            let col = mix(
                [0x14, 0x1D, 0x36],
                [0x0A, 0x10, 0x20],
                t,
            );
            let d = ((fx - 44.0).powi(2) + (fy - 22.0).powi(2)).sqrt();
            let glow = (1.0 - (d / 44.0)).clamp(0.0, 1.0);
            let col = mix_rgb(col, [0x1F, 0x6F, 0xEB], glow * 0.28);

            // Pulse line
            if let Some(wy) = pulse_y(fx) {
                let thickness = 3.4_f32;
                let dline = (fy - wy).abs();
                if dline < thickness {
                    let a = (1.0 - dline / thickness).clamp(0.0, 1.0);
                    let col2 = mix_rgb(col, [0x1F, 0x6F, 0xEB], a);
                    let idx = (y * W + x) * 4;
                    rgba[idx] = col2[0];
                    rgba[idx + 1] = col2[1];
                    rgba[idx + 2] = col2[2];
                    rgba[idx + 3] = (edge_alpha * 255.0) as u8;
                    continue;
                }
            }

            let alpha = (edge_alpha * 255.0) as u8;
            let idx = (y * W + x) * 4;
            rgba[idx] = col[0];
            rgba[idx + 1] = col[1];
            rgba[idx + 2] = col[2];
            rgba[idx + 3] = alpha;
        }
    }

    // Save as ICO (using ico crate would be better, but let's write raw BMP-based ICO)
    // For simplicity, save as PNG and note that we need proper ICO
    // For now, write a simple BMP-based ICO manually
    write_ico("assets/icon.ico", &rgba, W, H).unwrap();
    println!("Generated assets/icon.ico");
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        ((a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8),
        ((a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8),
        ((a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8),
    ]
}

fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        ((a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8),
        ((a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8),
        ((a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8),
    ]
}

fn pulse_y(x: f32) -> Option<f32> {
    let pts: [(f32, f32); 9] = [
        (8.0, 33.0),
        (21.0, 33.0),
        (26.0, 24.0),
        (31.5, 45.0),
        (38.0, 14.0),
        (44.0, 33.0),
        (49.0, 33.0),
        (52.0, 28.0),
        (56.0, 33.0),
    ];
    for w in pts.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x >= x0 && x <= x1 && (x1 - x0).abs() > 0.001 {
            let t = (x - x0) / (x1 - x0);
            return Some(y0 + (y1 - y0) * t);
        }
    }
    None
}

fn write_ico(path: &str, rgba: &[u8], w: usize, h: usize) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = File::create(path)?;
    
    // ICO header
    file.write_all(&[0, 0])?; // Reserved
    file.write_all(&[1, 0])?; // Type: 1 = ICO
    file.write_all(&[1, 0])?; // Number of images
    
    // Image directory entry
    file.write_all(&[64])?; // Width (0 = 256)
    file.write_all(&[64])?; // Height (0 = 256)
    file.write_all(&[0])?;  // Colors
    file.write_all(&[0])?;  // Reserved
    file.write_all(&[1, 0])?; // Color planes
    file.write_all(&[32, 0])?; // Bits per pixel
    
    let image_size = (64 * 64 * 4) as u32;
    file.write_all(&image_size.to_le_bytes())?; // Image size
    file.write_all(&[22, 0, 0, 0])?; // Offset to image data (after header + dir entry = 6 + 16 = 22)
    
    // BMP header (BITMAPINFOHEADER)
    file.write_all(&[40, 0, 0, 0])?; // Header size
    file.write_all(&(64i32).to_le_bytes())?; // Width
    file.write_all(&(128i32).to_le_bytes())?; // Height (x2 for ICO)
    file.write_all(&[1, 0])?; // Planes
    file.write_all(&[32, 0])?; // Bits per pixel
    file.write_all(&[0, 0, 0, 0])?; // Compression
    file.write_all(&(64 * 64 * 4u32).to_le_bytes())?; // Image size
    file.write_all(&[0, 0, 0, 0])?; // X pixels per meter
    file.write_all(&[0, 0, 0, 0])?; // Y pixels per meter
    file.write_all(&[0, 0, 0, 0])?; // Colors used
    file.write_all(&[0, 0, 0, 0])?; // Important colors
    
    // Image data (BGRA, bottom-up)
    for y in (0..64).rev() {
        for x in 0..64 {
            let idx = (y * 64 + x) * 4;
            file.write_all(&[rgba[idx + 2], rgba[idx + 1], rgba[idx], rgba[idx + 3]])?;
        }
    }
    
    // AND mask (1 bit per pixel, all 0 = opaque)
    for _ in 0..64 {
        file.write_all(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF])?;
    }
    
    Ok(())
}