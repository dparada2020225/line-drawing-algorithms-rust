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

fn main() {
    let image_width = 500;
    let image_height = 500;

    let mut new_image = Image::gen_image_color(
        image_width,
        image_height,
        Color::BLACK
    );

    dda(&mut new_image, 50, 50, 400, 250, Color::WHITE);

    let output_file_name = "my_first_image.png";

    new_image.export_image(output_file_name);

    println!("Image saved successfully as '{}'!", output_file_name);
}