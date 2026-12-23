//! Generate multi-size ICO file for Windows
//! Run with: cargo run --bin gen_icon_multi

use std::fs::File;
use std::io::Write;

const SIZES: &[u32] = &[16, 24, 32, 48, 64, 96, 128, 256];

fn main() {
    let mut all_pngs = Vec::new();
    
    for &size in SIZES {
        let rgba = generate_icon(size as usize);
        let png = encode_png(&rgba, size, size);
        println!("Generated {}x{} PNG ({} bytes)", size, size, png.len());
        all_pngs.push(png);
    }
    
    // Write ICO file
    write_ico("assets/icon.ico", &all_pngs, SIZES).unwrap();
    println!("Generated assets/icon.ico with {} sizes", SIZES.len());
}

fn generate_icon(size: usize) -> Vec<u8> {
    let w = size as f32;
    let h = size as f32;
    let mut rgba = vec![0u8; size * size * 4];
    
    let center_x = w / 2.0;
    let center_y = h / 2.0;
    let radius = (w.min(h) / 2.0) - 2.0;
    
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            
            // Rounded corners
            let dx = (fx - center_x).abs();
            let dy = (fy - center_y).abs();
            let cx = dx.max(radius);
            let cy = dy.max(radius);
            let corner_dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
            
            if corner_dist > radius {
                continue;
            }
            
            let edge_alpha = (radius - corner_dist).clamp(0.0, 1.0);
            
            // Diagonal gradient background
            let t = ((fx + fy) / (w + h)).clamp(0.0, 1.0);
            let mut col = [
                lerp(0x14, 0x0A, t),
                lerp(0x1D, 0x10, t),
                lerp(0x36, 0x20, t),
            ];
            
            // Accent glow from top-right
            let d = ((fx - w * 0.69).powi(2) + (fy - h * 0.34).powi(2)).sqrt();
            let max_d = (w.powi(2) + h.powi(2)).sqrt();
            let glow = (1.0 - (d / max_d)).clamp(0.0, 1.0);
            col = [
                lerp(col[0], 0x1F, glow * 0.28),
                lerp(col[1], 0x6F, glow * 0.28),
                lerp(col[2], 0xEB, glow * 0.28),
            ];
            
            // Pulse line (ECG)
            if let Some(wy) = pulse_y(fx, size as f32) {
                let thickness = (size as f32 * 0.053).max(1.5);
                let dline = (fy - wy).abs();
                if dline < thickness {
                    let a = (1.0 - dline / thickness).clamp(0.0, 1.0);
                    col = [
                        lerp(col[0], 0x1F, a),
                        lerp(col[1], 0x6F, a),
                        lerp(col[2], 0xEB, a),
                    ];
                }
            }
            
            let alpha = (edge_alpha * 255.0) as u8;
            let idx = (y * size + x) * 4;
            rgba[idx] = col[0];
            rgba[idx + 1] = col[1];
            rgba[idx + 2] = col[2];
            rgba[idx + 3] = alpha;
        }
    }
    
    rgba
}

fn lerp(a: u8, b: u8, t: f32) -> u8 {
    ((a as f32 * (1.0 - t) + b as f32 * t) as u8).clamp(0, 255)
}

fn pulse_y(x: f32, size: f32) -> Option<f32> {
    // Normalize points for any size
    let pts: [(f32, f32); 9] = [
        (0.125, 0.5156),
        (0.328, 0.5156),
        (0.406, 0.375),
        (0.492, 0.703),
        (0.594, 0.219),
        (0.688, 0.5156),
        (0.766, 0.5156),
        (0.812, 0.438),
        (0.875, 0.5156),
    ];
    
    for w in pts.windows(2) {
        let (x0, y0) = (w[0].0 * size, w[0].1 * size);
        let (x1, y1) = (w[1].0 * size, w[1].1 * size);
        if x >= x0 && x <= x1 && (x1 - x0).abs() > 0.001 {
            let t = (x - x0) / (x1 - x0);
            return Some(y0 + (y1 - y0) * t);
        }
    }
    None
}

fn encode_png(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    use std::io::Cursor;
    let mut buf = Vec::new();
    {
        let mut encoder = png::Encoder::new(Cursor::new(&mut buf), w, h);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Default);
        encoder.set_filter(png::FilterType::NoFilter);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(rgba).unwrap();
    }
    buf
}

fn write_ico(path: &str, pngs: &[Vec<u8>], sizes: &[u32]) -> std::io::Result<()> {
    let mut file = File::create(path)?;
    
    // ICO header (6 bytes)
    file.write_all(&[0, 0])?; // Reserved
    file.write_all(&[1, 0])?; // Type: 1 = ICO
    file.write_all(&(sizes.len() as u16).to_le_bytes())?; // Number of images
    
    // Calculate offsets
    let header_size = 6 + sizes.len() * 16;
    let mut offset = header_size as u32;
    let mut image_offsets = Vec::new();
    
    for png in pngs {
        image_offsets.push(offset);
        offset += png.len() as u32;
    }
    
    // Write directory entries (16 bytes each)
    for (i, png) in pngs.iter().enumerate() {
        let size = sizes[i];
        let w = if size >= 256 { 0 } else { size as u8 };
        let h = if size >= 256 { 0 } else { size as u8 };
        
        file.write_all(&[w])?; // Width (0 = 256)
        file.write_all(&[h])?; // Height (0 = 256)
        file.write_all(&[0])?; // Color count
        file.write_all(&[0])?; // Reserved
        file.write_all(&[1, 0])?; // Color planes
        file.write_all(&[32, 0])?; // Bits per pixel
        file.write_all(&(png.len() as u32).to_le_bytes())?; // Image size
        file.write_all(&image_offsets[i].to_le_bytes())?; // Offset
    }
    
    // Write image data
    for png in pngs {
        file.write_all(png)?;
    }
    
    Ok(())
}