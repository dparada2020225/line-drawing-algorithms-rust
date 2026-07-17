use raylib::prelude::*;

fn linea_ecuacion(image: &mut Image, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    let m = (y1 - y0) as f32 / (x1 - x0) as f32; // pendiente
    let b = y0 as f32 - m * x0 as f32; // intercepto

    for x in x0..=x1 {
        let y = m * x as f32 + b; // 1 mult + 1 suma por pixel
        image.draw_pixel(x, y.round() as i32, color); // redondeo al pixel mas cercano
    }
}

fn dda(image: &mut Image, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let pasos = dx.abs().max(dy.abs());

    let x_inc = dx as f32 / pasos as f32;
    let y_inc = dy as f32 / pasos as f32;

    let mut x = x0 as f32;
    let mut y = y0 as f32;

    for _ in 0..pasos {
        image.draw_pixel(x.round() as i32, y.round() as i32, color);
        // Avanzamos sumando el incremento a la posición.
        // Es solo una suma por paso: por eso DDA es más rápido que la ecuación.
        x += x_inc;
        y += y_inc;
    }
}

fn bresenham(image: &mut Image, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: Color) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        image.draw_pixel(x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn main() {
    let image_width = 500;
    let image_height = 600;

    let mut new_image = Image::gen_image_color(
        image_width,
        image_height,
        Color::BLACK
    );

    // Linea a ~36 grados (dx = 280, dy = 203 -> tan(36°) ≈ 0.7265)
    // Las 3 lineas comparten el mismo angulo, apiladas una debajo de otra.
    linea_ecuacion(&mut new_image, 50, 30, 330, 233, Color::WHITE);
            dda   (&mut new_image, 50, 90, 330, 293, Color::WHITE);
    bresenham     (&mut new_image, 50, 150, 330, 353, Color::WHITE);

    let output_file_name = "my_first_image.png";

    new_image.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}