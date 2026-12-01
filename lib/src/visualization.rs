use image::{Rgb, RgbImage};

pub fn draw_polygon(points: &[(i64, i64)], width: u32, height: u32, filename: &str) {
    let mut img = RgbImage::new(width, height);

    // Fill background white
    for pixel in img.pixels_mut() {
        *pixel = Rgb([255, 255, 255]);
    }

    // Draw edges in black
    for (&(x1, y1), &(x2, y2)) in points.iter().zip(points.iter().cycle().skip(1)) {
        draw_line(
            &mut img,
            x1 as i32,
            y1 as i32,
            x2 as i32,
            y2 as i32,
            Rgb([0, 0, 0]),
        );
    }

    img.save(filename).unwrap();
}

pub fn scale_points(
    points: &[(i64, i64)],
    width: u32,
    height: u32,
    margin: u32,
) -> Vec<(i64, i64)> {
    let min_x = points.iter().map(|(x, _)| *x).min().unwrap();
    let max_x = points.iter().map(|(x, _)| *x).max().unwrap();
    let min_y = points.iter().map(|(_, y)| *y).min().unwrap();
    let max_y = points.iter().map(|(_, y)| *y).max().unwrap();

    let scale_x = (width - 2 * margin) as f64 / ((max_x - min_x) as f64);
    let scale_y = (height - 2 * margin) as f64 / ((max_y - min_y) as f64);
    let scale = scale_x.min(scale_y); // keep aspect ratio

    points
        .iter()
        .map(|&(x, y)| {
            (
                ((x - min_x) as f64 * scale) as i64 + margin as i64,
                ((y - min_y) as f64 * scale) as i64 + margin as i64,
            )
        })
        .collect()
}

// Simple Bresenham's line algorithm
fn draw_line(img: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let mut err = dx + dy;
    let mut x = x0;
    let mut y = y0;
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };

    loop {
        if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
            img.put_pixel(x as u32, y as u32, color);
        }
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}
