use crate::theme::Theme;

const LAYERS: usize = 6;

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    std::array::from_fn(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

fn ridge(layer: usize, x: f32) -> f32 {
    let l = layer as f32;
    let wave = (x * (2.1 + l * 0.7) + l * 1.9).sin() * 0.055
        + (x * (5.3 + l * 1.3) + l * 4.1).sin() * 0.022
        + (x * (13.0 + l * 2.0) + l * 2.3).sin() * 0.006;
    0.48 + l * 0.085 + wave
}

pub fn png(theme: &Theme, width: u32, height: u32) -> Vec<u8> {
    let (bg, surface) = (theme.rgb("bg"), theme.rgb("surface"));
    let (accent, accent2) = (theme.rgb("accent"), theme.rgb("accent2"));
    let (w, h) = (width as f32, height as f32);
    let ridges: Vec<[f32; LAYERS]> = (0..width)
        .map(|x| std::array::from_fn(|l| ridge(l, x as f32 / w * 3.2)))
        .collect();
    let layers: [[u8; 3]; LAYERS] = std::array::from_fn(|l| {
        let t = l as f32 / (LAYERS - 1) as f32;
        mix(mix(surface, accent2, 0.38 * (1.0 - t)), bg, t * 0.9)
    });
    let sun = (w * 0.7, h * 0.36, h * 0.085);
    let mut data = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        let v = y as f32 / h;
        for x in 0..width {
            let color = match (0..LAYERS).rev().find(|&l| v > ridges[x as usize][l]) {
                Some(l) => layers[l],
                None => {
                    let sky = mix(bg, mix(surface, accent, 0.45), (v / 0.55).min(1.0).powf(1.5));
                    let d = ((x as f32 - sun.0).powi(2) + (y as f32 - sun.1).powi(2)).sqrt();
                    let edge = (sun.2 - d + 0.5).clamp(0.0, 1.0);
                    let glow = (1.0 - (d - sun.2).max(0.0) / (sun.2 * 4.0)).max(0.0).powi(2) * 0.25;
                    mix(mix(sky, accent, glow), accent, edge)
                }
            };
            data.extend_from_slice(&color);
        }
    }
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("header into memory");
    writer.write_image_data(&data).expect("pixels into memory");
    writer.finish().expect("finish into memory");
    out
}
