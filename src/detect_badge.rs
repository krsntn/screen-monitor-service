use image::RgbaImage;

fn color_distance(r1: u8, g1: u8, b1: u8, r2: u8, g2: u8, b2: u8) -> f64 {
    (((r1 as f64 - r2 as f64).powi(2))
        + ((g1 as f64 - g2 as f64).powi(2))
        + ((b1 as f64 - b2 as f64).powi(2)))
    .sqrt()
}

pub fn has_badge(img: &RgbaImage) -> bool {
    let mut matched = 0;
    let target = (218, 59, 0); // R, G, B

    for pixel in img.pixels() {
        // Rgba pixels have 4 channels, we just use the first 3 (R, G, B)
        let dist = color_distance(pixel[0], pixel[1], pixel[2], target.0, target.1, target.2);
        if dist < 40.0 {
            matched += 1;
        }
    }

    matched >= 20
}
