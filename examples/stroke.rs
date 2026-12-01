// Copyright 2025 the Kurbo Authors
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Stroke example.
//!
//! This example has been lightly adapted from Vello, which in turn has
//! been adapted from the Skia "tricky stroke" test.

use vector_graphics::{affine::Affine, path::{Cubic, Path, transform_path}, rect::Rect, stroke::{Cap, Join, Stroke, expand_stroke}, vec::Vec2};


fn tricky_strokes() {
    const CELL_SIZE: f32 = 200.;
    const STROKE_WIDTH: f32 = 30.;
    const NUM_COLS: usize = 5;

    fn stroke_bounds(pts: &[Vec2; 4]) -> Rect {
        Cubic::new(pts[0], pts[1], pts[2], pts[3])
            .bounding_box()
            .inflate(STROKE_WIDTH, STROKE_WIDTH)
    }

    fn map_rect_to_rect(src: &Rect, dst: &Rect) -> (Affine, f32) {
        let (scale, x_larger) = {
            let sx = dst.width() / src.width();
            let sy = dst.height() / src.height();
            (sx.min(sy), sx > sy)
        };
        let tx = dst.x0 - src.x0 * scale;
        let ty = dst.y0 - src.y0 * scale;
        let (tx, ty) = if x_larger {
            (tx + 0.5 * (dst.width() - src.width() * scale), ty)
        } else {
            (tx, ty + 0.5 * (dst.height() - src.height() * scale))
        };
        (Affine::new([scale, 0.0, 0.0, scale, tx, ty]), scale)
    }

    let tricky_cubics = [
        [Vec2::new(122., 737.), Vec2::new(348., 553.), Vec2::new(403., 761.), Vec2::new(400., 760.)],
        [Vec2::new(244., 520.), Vec2::new(244., 518.), Vec2::new(1141., 634.), Vec2::new(394., 688.)],
        [Vec2::new(550., 194.), Vec2::new(138., 130.), Vec2::new(1035., 246.), Vec2::new(288., 300.)],
        [Vec2::new(226., 733.), Vec2::new(556., 779.), Vec2::new(-43., 471.), Vec2::new(348., 683.)],
        [Vec2::new(268., 204.), Vec2::new(492., 304.), Vec2::new(352., 23.), Vec2::new(433., 412.)],
        [Vec2::new(172., 480.), Vec2::new(396., 580.), Vec2::new(256., 299.), Vec2::new(338., 677.)],
        [Vec2::new(731., 340.), Vec2::new(318., 252.), Vec2::new(1026., -64.), Vec2::new(367., 265.)],
        [Vec2::new(475., 708.), Vec2::new(62., 620.), Vec2::new(770., 304.), Vec2::new(220., 659.)],
        [Vec2::new(0., 0.), Vec2::new(128., 128.), Vec2::new(128., 0.), Vec2::new(0., 128.)], // Perfect cusp
        [Vec2::new(0., 0.01), Vec2::new(128., 127.999), Vec2::new(128., 0.01), Vec2::new(0., 127.99)], // Near-cusp
        [Vec2::new(0., -0.01), Vec2::new(128., 128.001), Vec2::new(128., -0.01), Vec2::new(0., 128.001)], // Near-cusp
        [Vec2::new(0., 0.), Vec2::new(0., -10.), Vec2::new(0., -10.), Vec2::new(0., 10.)],    // Flat line with 180
        [Vec2::new(10., 0.), Vec2::new(0., 0.), Vec2::new(20., 0.), Vec2::new(10., 0.)],      // Flat line with 2 180s
        [Vec2::new(39., -39.), Vec2::new(40., -40.), Vec2::new(40., -40.), Vec2::new(0., 0.)], // Flat diagonal with 180
        [Vec2::new(40., 40.), Vec2::new(0., 0.), Vec2::new(200., 200.), Vec2::new(0., 0.)],   // Diag w/ an internal 180
        [Vec2::new(0., 0.), Vec2::new(1e-2, 0.), Vec2::new(-1e-2, 0.), Vec2::new(0., 0.)],    // Circle
        // Flat line with no turns:
        [
            Vec2::new(400.75, 100.05),
            Vec2::new(400.75, 100.05),
            Vec2::new(100.05, 300.95),
            Vec2::new(100.05, 300.95),
        ],
        [Vec2::new(0.5, 0.), Vec2::new(0., 0.), Vec2::new(20., 0.), Vec2::new(10., 0.)], // Flat line with 2 180s
        [Vec2::new(10., 0.), Vec2::new(0., 0.), Vec2::new(10., 0.), Vec2::new(10., 0.)], // Flat line with a 180
    ];

    // Flat conic with a cusp: Vec2::new(1,1) Vec2::new(2,1) Vec2::new(1,1), weight: 1
    let flat_quad = [
        // moveToVec2::new(1., 1.),
        [Vec2::new(2., 1.), Vec2::new(1., 1.)],
    ];
    // Flat conic with a cusp: (1,1) (100,1) (25,1), weight: 0.3
    let flat_conic_as_quads = [
        // moveToVec2::new(1., 1.),
        [Vec2::new(2.232486, 1.000000), Vec2::new(3.471740, 1.000000)],
        [Vec2::new(4.710995, 1.000000), Vec2::new(5.949262, 1.000000)],
        [Vec2::new(7.187530, 1.000000), Vec2::new(8.417061, 1.000000)],
        [Vec2::new(9.646591, 1.000000), Vec2::new(10.859690, 1.000000)],
        [Vec2::new(12.072789, 1.000000), Vec2::new(13.261865, 1.000000)],
        [Vec2::new(14.450940, 1.000000), Vec2::new(15.608549, 1.000000)],
        [Vec2::new(16.766161, 1.000000), Vec2::new(17.885059, 1.000000)],
        [Vec2::new(19.003958, 1.000000), Vec2::new(20.077141, 1.000000)],
        [Vec2::new(21.150328, 1.000000), Vec2::new(22.171083, 1.000000)],
        [Vec2::new(23.191839, 1.000000), Vec2::new(24.153776, 1.000000)],
        [Vec2::new(25.115715, 1.000000), Vec2::new(26.012812, 1.000000)],
        [Vec2::new(26.909912, 1.000000), Vec2::new(27.736557, 1.000000)],
        [Vec2::new(28.563202, 1.000000), Vec2::new(29.314220, 1.000000)],
        [Vec2::new(30.065239, 1.000000), Vec2::new(30.735928, 1.000000)],
        [Vec2::new(31.406620, 1.000000), Vec2::new(31.992788, 1.000000)],
        [Vec2::new(32.578957, 1.000000), Vec2::new(33.076927, 1.000000)],
        [Vec2::new(33.574905, 1.000000), Vec2::new(33.981567, 1.000000)],
        [Vec2::new(34.388233, 1.000000), Vec2::new(34.701038, 1.000000)],
        [Vec2::new(35.013851, 1.000000), Vec2::new(35.230850, 1.000000)],
        [Vec2::new(35.447845, 1.000000), Vec2::new(35.567669, 1.000000)],
        [Vec2::new(35.687500, 1.000000), Vec2::new(35.709404, 1.000000)],
        [Vec2::new(35.731312, 1.000000), Vec2::new(35.655155, 1.000000)],
        [Vec2::new(35.579006, 1.000000), Vec2::new(35.405273, 1.000000)],
        [Vec2::new(35.231541, 1.000000), Vec2::new(34.961311, 1.000000)],
        [Vec2::new(34.691086, 1.000000), Vec2::new(34.326057, 1.000000)],
        [Vec2::new(33.961029, 1.000000), Vec2::new(33.503479, 1.000000)],
        [Vec2::new(33.045937, 1.000000), Vec2::new(32.498734, 1.000000)],
        [Vec2::new(31.951530, 1.000000), Vec2::new(31.318098, 1.000000)],
        [Vec2::new(30.684669, 1.000000), Vec2::new(29.968971, 1.000000)],
        [Vec2::new(29.253277, 1.000000), Vec2::new(28.459791, 1.000000)],
        [Vec2::new(27.666309, 1.000000), Vec2::new(26.800005, 1.000000)],
        [Vec2::new(25.933704, 1.000000), Vec2::new(25.000000, 1.000000)],
    ];
    // Flat conic with a cusp: Vec2::new(1,1) Vec2::new(100,1) Vec2::new(25,1), weight: 1.5
    let bigger_flat_conic_as_quads = [
        // moveToVec2::new(1., 1.),
        [Vec2::new(8.979845, 1.000000), Vec2::new(15.795975, 1.000000)],
        [Vec2::new(22.612104, 1.000000), Vec2::new(28.363287, 1.000000)],
        [Vec2::new(34.114471, 1.000000), Vec2::new(38.884045, 1.000000)],
        [Vec2::new(43.653618, 1.000000), Vec2::new(47.510696, 1.000000)],
        [Vec2::new(51.367767, 1.000000), Vec2::new(54.368233, 1.000000)],
        [Vec2::new(57.368698, 1.000000), Vec2::new(59.556030, 1.000000)],
        [Vec2::new(61.743366, 1.000000), Vec2::new(63.149269, 1.000000)],
        [Vec2::new(64.555168, 1.000000), Vec2::new(65.200005, 1.000000)],
        [Vec2::new(65.844841, 1.000000), Vec2::new(65.737961, 1.000000)],
        [Vec2::new(65.631073, 1.000000), Vec2::new(64.770912, 1.000000)],
        [Vec2::new(63.910763, 1.000000), Vec2::new(62.284878, 1.000000)],
        [Vec2::new(60.658997, 1.000000), Vec2::new(58.243816, 1.000000)],
        [Vec2::new(55.828640, 1.000000), Vec2::new(52.589172, 1.000000)],
        [Vec2::new(49.349705, 1.000000), Vec2::new(45.239006, 1.000000)],
        [Vec2::new(41.128315, 1.000000), Vec2::new(36.086826, 1.000000)],
        [Vec2::new(31.045338, 1.000000), Vec2::new(25.000000, 1.000000)],
    ];

    let mut d = String::new();

    let mut idx = 0;
    for cubic in &tricky_cubics {
        let x = (idx % NUM_COLS) as f32 * CELL_SIZE;
        let y = (idx / NUM_COLS) as f32 * CELL_SIZE;
        let cell = Rect::new(x, y, x + CELL_SIZE, y + CELL_SIZE);
        let bounds = stroke_bounds(cubic);
        let (t, s) = map_rect_to_rect(&bounds, &cell);
        let style = Stroke {
            width: STROKE_WIDTH / s,
            join: Join::Miter { miter_limit: 4.0 },
            start_cap: Cap::Butt,
            end_cap: Cap::Butt,
        };
        let mut path = Path::new();
        path.move_to(cubic[0]);
        path.curve_to(cubic[1], cubic[2], cubic[3]);
        let stroked = expand_stroke(&path, &style, 1.0);
        transform_path(&stroked, t).as_svg(&mut d).unwrap();
        println!(
            "  <path d='{d}' stroke='#000' fill='#aec' stroke-width='1'/>",
        );
        d.clear();
        idx += 1;
    }

    let flat_curves = [
        flat_quad.as_slice(),
        flat_conic_as_quads.as_slice(),
        bigger_flat_conic_as_quads.as_slice(),
    ];
    for quads in flat_curves.iter() {
        let mut path = Path::new();
        path.move_to(Vec2::new(1., 1.));
        for quad in quads.iter() {
            path.quad_to(quad[0], quad[1]);
        }
        let x = (idx % NUM_COLS) as f32 * CELL_SIZE;
        let y = (idx / NUM_COLS) as f32 * CELL_SIZE;
        let cell = Rect::new(x, y, x + CELL_SIZE, y + CELL_SIZE);
        let bounds = path.bounding_box().inflate(STROKE_WIDTH, STROKE_WIDTH);
        let (t, s) = map_rect_to_rect(&bounds, &cell);
        let style = Stroke {
            width: STROKE_WIDTH / s,
            join: Join::Miter { miter_limit: 4.0 },
            start_cap: Cap::Butt,
            end_cap: Cap::Butt
        };
        let stroked = expand_stroke(&path, &style, 1.0);
        transform_path(&stroked, t).as_svg(&mut d).unwrap();
        println!(
            "  <path d='{d}' stroke='#000' fill='#aec' stroke-width='1'/>",
        );
        idx += 1;
        d.clear();
    }
}

fn main() {
    println!("<svg width='1000' height='1000' xmlns='http://www.w3.org/2000/svg'>");
    tricky_strokes();
    println!("</svg>");
}
