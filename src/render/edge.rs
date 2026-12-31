use super::Canvas;
use crate::edge::{branch_rows, stem, Style, BRANCH_TIP, SWING_ANCHOR, SWING_HEIGHT, SWING_WIDTH, WIDTH};

type Point = (f32, f32);
const EDGE_STROKE_SCALE: f32 = 0.5;
pub const DECORATION_SIZE: i32 = 20;

pub fn twig_tip(style: Style, index: usize) -> Point {
    let bark = style.is_trunk();
    let y = (16 + index * if bark { 83 } else { 31 }) as f32;
    let dx = if bark { [18.0, 24.0, 16.0][index % 3] } else if index % 3 == 2 { -5.0 } else { 11.0 };
    (stem(style, y) + dx, y - 17.0)
}

fn branch_leaf(canvas: &mut Canvas<'_>, (x, y): Point, angle: f32, seed: usize) {
    // Half-widths sampled from the base to the tip.
    const PROFILES: [(f32, [f32; 9]); 6] = [
        (7.8, [0., 0.9, 1.6, 2.0, 2.1, 1.9, 1.4, 0.8, 0.]), // willow
        (5.4, [0., 2.8, 3.8, 4.3, 4.5, 4.3, 3.8, 2.8, 0.]), // round
        (6.6, [0., 1.0, 1.7, 2.7, 3.6, 4.1, 3.9, 3.0, 0.]), // spoon
        (6.8, [0., 3.1, 4.4, 4.1, 3.5, 2.6, 1.7, 0.8, 0.]), // ovate
        (7.1, [0., 2.9, 1.8, 4.3, 2.6, 3.9, 2.1, 2.4, 0.]), // lobed
        (6.5, [0., 1.2, 2.4, 3.6, 4.6, 3.6, 2.4, 1.2, 0.]), // diamond
    ];
    let hash = (seed as u32 + 1).wrapping_mul(0x9e3779b9);
    let (length, widths) = PROFILES[seed % PROFILES.len()];
    let scale = 0.88 + (hash >> 24) as f32 * 0.0009;
    let (sin, cos) = (angle + ((hash >> 8) & 255) as f32 * 0.0016 - 0.2).sin_cos();
    let green = [[97, 166, 74], [63, 144, 83], [143, 189, 65], [80, 157, 55]][(hash >> 16) as usize % 4];
    for py in y.floor() as i32 - 9..=y.floor() as i32 + 9 {
        for px in x.floor() as i32 - 9..=x.floor() as i32 + 9 {
            let dx = (px as f32 + 0.5 - x) / scale;
            let dy = (py as f32 + 0.5 - y) / scale;
            let u = dx * cos + dy * sin;
            let v = (dy * cos - dx * sin).abs();
            let t = 4.0 * (1.0 + u / length);
            if !(0.0..8.0).contains(&t) { continue; }
            let i = t as usize;
            let slope = widths[i + 1] - widths[i];
            let width = widths[i] + slope * t.fract();
            let distance = (width - v) / (1.0 + (slope * 4.0 / length).powi(2)).sqrt();
            let [r, g, b] = if distance < 0.75 { [38, 86, 47] } else { green };
            canvas.blend_pixel(px, py, r, g, b, distance + 0.5);
        }
    }
    let reach = length * scale * 0.72;
    line(canvas, (x - cos * reach, y - sin * reach), (x + cos * reach, y + sin * reach), 0.4, [190, 218, 107]);
}

fn flower(canvas: &mut Canvas<'_>, center: Point, rotation: f32, index: usize) {
    let (petals, spread, length, width, color, middle) = match (index / 3) % 6 {
        0 => (5, 3.9, 3.6, 3.1, [244, 143, 184], [255, 220, 115]),
        1 => (9, 4.0, 3.8, 1.4, [255, 245, 218], [247, 178, 47]),
        2 => (6, 4.0, 3.3, 2.2, [174, 142, 245], [251, 218, 156]),
        3 => (4, 3.5, 4.0, 3.6, [240, 85, 72], [103, 48, 54]),
        4 => (10, 4.2, 3.5, 1.7, [253, 191, 64], [137, 76, 46]),
        _ => (5, 4.2, 3.8, 2.0, [99, 183, 245], [252, 240, 163]),
    };
    for petal in 0..petals {
        let angle = rotation + petal as f32 * std::f32::consts::TAU / petals as f32;
        canvas.fill_ellipse_rot(center.0 + angle.cos() * spread, center.1 + angle.sin() * spread,
            length, width, angle, color, 1.0);
    }
    canvas.fill_circle(center.0, center.1, 2.2, middle, 1.0);
    canvas.fill_circle(center.0 - 0.6, center.1 - 0.6, 0.7, [255, 250, 229], 0.65);
}

pub fn render_fallen_decoration(buf: &mut [u8], flower_index: Option<usize>, rotation: f32) {
    let mut canvas = Canvas::new(buf, DECORATION_SIZE, DECORATION_SIZE, false);
    let center = DECORATION_SIZE as f32 * 0.5;
    if let Some(index) = flower_index {
        flower(&mut canvas, (center, center), rotation, index);
    } else {
        canvas.fill_ellipse_rot(center, center, 7.5, 3.6, rotation, [176, 112, 30], 1.0);
        canvas.fill_ellipse_rot(center, center, 6.8, 2.9, rotation, [250, 198, 62], 1.0);
        let (dx, dy) = (rotation.cos() * 5.0, rotation.sin() * 5.0);
        line(&mut canvas, (center - dx, center - dy), (center + dx, center + dy), 0.45, [187, 131, 38]);
    }
}

#[derive(Clone, Copy)]
pub enum VineInsectKind {
    GreenCaterpillar,
    StripedCaterpillar,
    BrownInchworm,
    RedLadybug,
    OrangeLadybug,
}

impl VineInsectKind {
    pub const ALL: [Self; 5] = [
        Self::GreenCaterpillar, Self::StripedCaterpillar, Self::BrownInchworm,
        Self::RedLadybug, Self::OrangeLadybug,
    ];
}

pub fn render_vine_insect(buf: &mut [u8], kind: VineInsectKind, age: f32, turns: usize) {
    use VineInsectKind::*;
    let mut c = Canvas::new(buf, DECORATION_SIZE, DECORATION_SIZE, false);
    let alpha = 1.0;
    let phase = age * 15.0;
    let ink = [55, 40, 31];
    match kind {
        RedLadybug | OrangeLadybug => {
            let shell = if matches!(kind, RedLadybug) { [237, 60, 54] } else { [245, 141, 45] };
            for leg in 0..3 {
                let y = 8.0 + leg as f32 * 2.5;
                let swing = (phase + leg as f32 * 2.0).sin() * 1.25;
                for side in [-1.0, 1.0] {
                    c.fill_capsule(10.0 + side * 3.0, y, 10.0 + side * 5.8, y + swing * side, 0.55, ink, alpha);
                }
            }
            c.fill_circle(10.0, 6.3, 2.5, ink, alpha);
            c.fill_ellipse_rot(10.0, 11.0, 4.7, 5.3, 0.0, ink, alpha);
            c.fill_ellipse_rot(10.0, 11.0, 4.1, 4.7, 0.0, shell, alpha);
            c.fill_capsule(10.0, 6.8, 10.0, 15.1, 0.42, ink, alpha);
            for x in [8.0, 12.0] {
                c.fill_circle(x, 9.7, 0.95, ink, alpha);
                c.fill_circle(x, 12.6, 0.8, ink, alpha);
            }
        }
        _ => {
            let (body, stripe, arch) = match kind {
                GreenCaterpillar => ([110, 189, 65], [198, 226, 92], 0.9),
                StripedCaterpillar => ([57, 127, 114], [248, 206, 86], 0.65),
                _ => ([166, 111, 59], [225, 174, 110], 2.6),
            };
            for segment in (0..6).rev() {
                let distance = segment as f32;
                let x = 10.0 + (phase - distance * 0.75).sin() * arch;
                let y = 4.5 + distance * 2.2;
                c.fill_circle(x, y, if segment == 0 { 2.65 } else { 2.4 }, ink, alpha);
                c.fill_circle(x, y - 0.15, 1.95, if segment % 2 == 0 { body } else { stripe }, alpha);
                if segment == 0 {
                    c.fill_circle(x - 0.75, y - 0.85, 0.5, ink, alpha);
                    c.fill_circle(x + 0.75, y - 0.85, 0.5, ink, alpha);
                }
            }
        }
    }
    if turns != 0 {
        const SIZE: usize = DECORATION_SIZE as usize;
        let mut upright = [0; SIZE * SIZE * 4];
        upright.copy_from_slice(buf);
        for (index, pixel) in buf.chunks_exact_mut(4).enumerate() {
            let (x, y) = (index % SIZE, index / SIZE);
            let (source_x, source_y) = match turns {
                1 => (y, SIZE - 1 - x),
                2 => (SIZE - 1 - x, SIZE - 1 - y),
                _ => (SIZE - 1 - y, x),
            };
            let offset = (source_y * SIZE + source_x) * 4;
            pixel.copy_from_slice(&upright[offset..offset + 4]);
        }
    }
}

fn line(canvas: &mut Canvas<'_>, a: Point, b: Point, radius: f32, color: [u8; 3]) {
    canvas.fill_capsule(a.0, a.1, b.0, b.1, radius, color, 1.0);
}

pub fn render_edge(buf: &mut [u8], height: i32, right: bool, style: Style, missing: &[usize]) {
    render_strip(buf, height, right, style, true, missing);
}

pub fn render_top_edge(buf: &mut [u8], width: i32, style: Style, missing_decorations: &[usize]) {
    render_horizontal_edge(buf, width, style, missing_decorations, false);
}

pub fn render_horizontal_edge(buf: &mut [u8], width: i32, style: Style, missing_decorations: &[usize], bottom: bool) {
    if style == Style::Seaweed {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return seaweed_horizontal(&mut canvas, width, bottom);
    }
    if style == Style::Graveyard {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return graveyard_horizontal(&mut canvas, width, WIDTH, bottom);
    }
    if style == Style::Meadow {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return meadow_horizontal(&mut canvas, width, WIDTH, bottom);
    }
    if style == Style::Cyberpunk {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return cyberpunk_horizontal(&mut canvas, width, WIDTH, bottom);
    }
    if style == Style::Farm {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return farm_horizontal(&mut canvas, width, WIDTH, bottom);
    }
    if style == Style::Space {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return space_horizontal(&mut canvas, width, WIDTH, bottom);
    }
    if style == Style::Snow {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return if bottom {
            snow_sea_bottom(&mut canvas, width, WIDTH)
        } else {
            snow_horizontal(&mut canvas, width, WIDTH, false)
        };
    }
    if style == Style::Beach {
        let mut canvas = Canvas::new(buf, width, WIDTH, false);
        return if bottom {
            beach_sea_bottom(&mut canvas, width, WIDTH)
        } else {
            beach_horizontal(&mut canvas, width, WIDTH, false)
        };
    }
    let depth = WIDTH as usize;
    let span = width as usize;
    let mut strip = vec![0; depth * span * 4];
    render_strip(&mut strip, width, bottom, style, false, missing_decorations);
    for (index, pixel) in buf.chunks_exact_mut(4).enumerate() {
        let source = ((index % span) * depth + index / span) * 4;
        pixel.copy_from_slice(&strip[source..source + 4]);
    }
}

fn render_cord(c: &mut Canvas<'_>, style: Style, vertical: bool) {
    let (outline, base, light) = style.colors();
    let span = if vertical { c.h } else { c.w };
    let mid = c.w as f32 * 0.5;
    let rope = style == Style::Hemp;
    let point = |t: f32, offset: f32| {
        if vertical {
            let sway = if rope { 0.8 } else { (mid * 0.25).min(5.0) };
            (mid + sway * (t * 0.035).sin() + offset, t)
        } else {
            (t, crate::edge::small_link_depth(t) + offset)
        }
    };
    for (radius, color) in [(1.45, outline), (0.91, base)] {
        for i in (0..span).step_by(3) {
            let t = i as f32;
            line(c, point(t, 0.0), point(t + 3.0, 0.0), radius, color);
        }
    }
    if rope {
        for i in (1..span).step_by(6) {
            let t = i as f32;
            line(c, point(t, 1.0), point(t + 2.5, -1.0), 0.53, light);
        }
        return;
    }
    for (i, pos) in (18..span - 9).step_by(31).enumerate() {
        let t = pos as f32;
        let dir = if vertical && i % 2 == 0 { -1.0 } else { 1.0 };
        let root = point(t, 0.0);
        let bloom = i % 3 == 1;
        let tip = if vertical {
            let inset = if bloom { 8.0 } else { 6.0 };
            ((root.0 + dir * 9.0).clamp(inset, mid * 2.0 - inset), t - 6.0)
        } else {
            (t + 4.0, root.1 + 5.0)
        };
        line(c, root, tip, 0.75, base);
        branch_leaf(c, tip, if vertical { -1.57 + dir * 0.56 } else { 0.65 }, i);
    }
}

// Each tree grows past the midpoint. Alternate the foreground limb at each crossing.
pub fn render_link(buf: &mut [u8], width: i32, style: Style, row: i32, missing: &[usize]) {
    use crate::edge::{link_depth, small_link_depth, LINK_HEIGHT, TOP_INSET};
    let small = row > 0;
    let depth = if small { small_link_depth } else { link_depth };
    let mut c = Canvas::new(buf, width, if small { LINK_HEIGHT } else { WIDTH }, false);
    if small && !style.is_trunk() {
        return render_cord(&mut c, style, false);
    }
    let (outline, base, light) = style.colors();
    let mid = (width - 1) as f32 * 0.5;
    let reach = (width / 6).min(220) as f32;
    let scale = if small { 0.60 } else { 1.0 };
    let thick = scale * if style == Style::Mossy { 2.45 } else { 1.9 };
    let point = |x: f32, right: bool| {
        let t = (x - mid) / reach;
        let wave = if t.abs() <= 1.0 {
            (t * std::f32::consts::PI * 2.0).sin() * 6.5 * scale
        } else { 0.0 };
        (x, depth(x) + if right { -wave } else { wave })
    };
    for right in [false, true] {
        let x = if right { width as f32 - 19.0 } else { 18.0 };
        let y = depth(x) + 7.0 * scale;
        let trunk = stem(style, row as f32 + y) - TOP_INSET as f32;
        let root = (if right { width as f32 - 1.0 - trunk } else { trunk }, y);
        let end = point(x, right);
        for (r, color) in [(thick + 0.6 * scale, outline), (thick - 0.2, base)] {
            line(&mut c, root, end, r, color);
        }
    }
    // Paint whole strokes in layers so adjacent segment caps leave no seams.
    for foreground in [false, true] {
        for layer in 0..3 {
            for x in (18..width - 19).step_by(2) {
                let a = x as f32;
                let b = (x + 2).min(width - 19) as f32;
                let t = ((a + b) * 0.5 - mid) / reach;
                let front = ((t.clamp(-1.0, 1.0) * 2.0 + 0.5).floor() as i32) % 2 == 0;
                let right = if foreground { front } else { !front };
                let progress = if right { -t } else { t };
                if progress > 1.0 { continue; }
                let r = thick * (1.0 - 0.68 * progress.max(0.0));
                let (p, q) = (point(a, right), point(b, right));
                let wood = if right { [base[0]+24, base[1]+18, base[2]+10] } else { base };
                match layer {
                    0 => line(&mut c, p, q, r + 0.35 * scale, outline),
                    1 => line(&mut c, p, q, r - 0.25 * scale, wood),
                    _ => line(&mut c, (a, p.1 - r * 0.48), (b, q.1 - r * 0.48), 0.38 * scale, light),
                }
            }
        }
    }
    if style == Style::Mossy {
        for x in 19..width - 19 {
            let vine = |u: f32| (u, depth(u) + 3.0 * scale * (u * 0.09).sin());
            if (x as f32 - mid).abs() > reach && (x as f32 * 0.09).cos() > -0.2 {
                line(&mut c, vine(x as f32), vine(x as f32 + 1.0), scale, [72, 147, 58]);
            }
        }
        for x in (28..width - 40).step_by(67) {
            moss(&mut c, (x as f32, depth(x as f32) - 1.4), 0.0, x as usize);
        }
    }
    for (i, x) in (82..width - 1).step_by(83).enumerate() {
        let index = i + 1;
        let x = x as f32;
        let dir = if x < mid { 1.0 } else { -1.0 };
        let root = point(x - dir * 13.0, dir < 0.0);
        if small {
            let tip = (x, depth(x) + 4.5);
            line(&mut c, root, tip, 0.68, base);
            branch_leaf(&mut c, tip, 1.57 - dir * 0.92, index + row as usize);
            continue;
        }
        let bend = (x - dir * 9.0, depth(x) + 9.0);
        let tip = (x, depth(x) + [18.0, 24.0, 16.0][index % 3]);
        line(&mut c, root, bend, 1.2, base);
        line(&mut c, bend, tip, 0.85, base);
        let seed = index + row as usize;
        if seed % 4 != 0 { branch_leaf(&mut c, (bend.0 - dir * 5.0, bend.1 + 4.0), 1.57 + dir, seed); }
        if seed % 3 == 0 { branch_leaf(&mut c, (bend.0 + dir * 5.0, bend.1), 0.15, seed + 2); }
        if !missing.contains(&index) {
            branch_leaf(&mut c, tip, 1.57 - dir * 0.58, seed + 3);
        }
    }
}

pub fn render_tree(buf: &mut [u8], width: i32, height: i32, style: Style) {
    let mut c = Canvas::new(buf, width, height, false);
    if !style.is_trunk() {
        return render_cord(&mut c, style, true);
    }
    let (outline, wood, light) = style.colors();
    let mid = width as f32 * 0.5;
    let mossy = style == Style::Mossy;
    let trunk = |y: f32| mid + (stem(style, y) - 10.0) * (mid / 30.0).min(1.0);
    let radius = 2.6;
    for (offset, r, color) in [(0.0, radius, outline), (0.0, radius - 0.55, wood), (-0.7, 0.42, light)] {
        for y in (14..height).step_by(4) {
            let y = y as f32;
            line(&mut c, (trunk(y) + offset, y), (trunk(y + 4.0) + offset, y + 4.0), r, color);
        }
    }
    for dir in [-1.0, 1.0] {
        let base = height as f32;
        line(&mut c, (trunk(base - 12.0), base - 12.0), (mid + dir * (mid - 2.0).min(8.0), base), 1.6, wood);
    }
    if mossy {
        let vine = |y: f32| (trunk(y) + 3.5 * (y * 0.12).sin(), y);
        for y in (14..height).step_by(2) {
            let y = y as f32;
            if (y * 0.12).cos() > -0.5 {
                line(&mut c, vine(y), vine(y + 2.0), 1.0, [79, 151, 55]);
            }
        }
        for (i, y) in (31..height - 18).step_by(61).enumerate() {
            moss(&mut c, (trunk(y as f32), y as f32), 1.57, i);
        }
    }
    for (i, y) in (32..height - 8).step_by(38).enumerate() {
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let y = y as f32;
        let reach = (mid - 7.0) * [0.95, 0.74, 0.85][i % 3];
        let tip = (mid + dir * reach, y - 16.0 - (i % 3) as f32 * 2.0);
        let bend = (mid + dir * reach * 0.68, y - 7.0);
        line(&mut c, (trunk(y), y), bend, 1.25, wood);
        line(&mut c, bend, tip, 0.92, wood);
        if width >= 36 && i % 4 != 1 {
            branch_leaf(&mut c, (bend.0 + dir * 3.0, bend.1 + 2.0), 1.57 - dir, i + 2);
        }
        branch_leaf(&mut c, tip, -1.57 + dir * 0.52, i);
    }
}

fn moss(canvas: &mut Canvas<'_>, (x, y): Point, angle: f32, seed: usize) {
    let (sin, cos) = angle.sin_cos();
    for i in 0..(4 + seed % 5) {
        let t = i as f32 * 1.65;
        let r = 1.25 + ((seed + i * 7) as f32 * 1.73).sin().abs() * 1.35;
        let spread = ((seed * 7 + i * 11) as f32 * 0.81).sin() * 1.15;
        let (cx, cy) = (x + cos * t - sin * spread, y + sin * t + cos * spread);
        canvas.fill_circle(cx, cy, r + 0.5, [41, 66, 29], 1.0);
        canvas.fill_circle(cx, cy - 0.45, r, [92, 130, 38], 1.0);
        canvas.fill_circle(cx - 0.4, cy - r * 0.65, r * 0.48, [170, 194, 64], 0.95);
    }
}

fn ivy(canvas: &mut Canvas<'_>, height: i32, front: bool) {
    let point = |y: f32| {
        let phase = y * 0.105 + 0.45 * (y * 0.035).sin();
        ((stem(Style::Mossy, y) + 4.3 * phase.sin(), y), phase.cos() >= 0.0)
    };
    for y in (0..height).step_by(2) {
        let (a, visible) = point(y as f32);
        if visible != front { continue; }
        let (b, _) = point(y as f32 + 2.0);
        line(canvas, a, b, 1.65, [24, 70, 36]);
        line(canvas, a, b, 0.95, if front { [115, 180, 60] } else { [54, 116, 50] });
    }
    if front {
        for (i, y) in (13..height).step_by(30).enumerate() {
            let (root, _) = point(y as f32);
            let angle: f32 = if i % 2 == 0 { 0.72 } else if root.0 < 9.0 { -1.32 } else { -2.28 };
            let tip = (root.0 + angle.cos() * 5.0, root.1 + angle.sin() * 5.0);
            branch_leaf(canvas, tip, angle, i * 7 + 1);
        }
    }
}

pub fn render_seaweed_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    seaweed_seam(&mut canvas, height, true, 7919 + 173);
}

pub fn render_graveyard_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    graveyard_vertical_seam(&mut canvas, height, true, 9013);
}

pub fn render_graveyard_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    graveyard_horizontal(&mut canvas, width, height, true);
}

pub fn render_graveyard_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    if flush {
        graveyard_horizontal(&mut canvas, width, height, false);
    } else {
        graveyard_horizontal(&mut canvas, width, height, true);
    }
}

pub fn render_graveyard_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    graveyard_vertical_seam(&mut canvas, height, false, 9013 + 317 * flip_x as u32);
}

pub fn render_meadow_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    meadow_vertical_seam(&mut canvas, height, true, 10247);
}

pub fn render_meadow_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    meadow_horizontal(&mut canvas, width, height, true);
}

pub fn render_meadow_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    meadow_horizontal(&mut canvas, width, height, !flush);
}

pub fn render_meadow_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    meadow_vertical_seam(&mut canvas, height, false, 10247 + 409 * flip_x as u32);
}

pub fn render_cyberpunk_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    cyberpunk_vertical_seam(&mut canvas, height, true, 12823);
}

pub fn render_cyberpunk_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    cyberpunk_horizontal(&mut canvas, width, height, true);
}

pub fn render_cyberpunk_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    cyberpunk_horizontal(&mut canvas, width, height, !flush);
}

pub fn render_cyberpunk_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    cyberpunk_vertical_seam(&mut canvas, height, false, 12823 + 419 * flip_x as u32);
}

pub fn render_farm_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    farm_vertical_seam(&mut canvas, height, true, 14107);
}

pub fn render_farm_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    farm_horizontal(&mut canvas, width, height, true);
}

pub fn render_farm_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    farm_horizontal(&mut canvas, width, height, !flush);
}

pub fn render_farm_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    farm_vertical_seam(&mut canvas, height, false, 14107 + 433 * flip_x as u32);
}

pub fn render_space_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    space_vertical_seam(&mut canvas, height, true, 16127);
}

pub fn render_space_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    space_horizontal(&mut canvas, width, height, true);
}

pub fn render_space_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    space_horizontal(&mut canvas, width, height, !flush);
}

pub fn render_space_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    space_vertical_seam(&mut canvas, height, false, 16127 + 449 * flip_x as u32);
}

pub fn render_snow_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    snow_vertical_seam(&mut canvas, height, true, 18253);
}

pub fn render_snow_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    snow_horizontal(&mut canvas, width, height, true);
}

pub fn render_snow_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    snow_horizontal(&mut canvas, width, height, !flush);
}

pub fn render_snow_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    snow_vertical_seam(&mut canvas, height, false, 18253 + 467 * flip_x as u32);
}

pub fn render_beach_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    beach_vertical_seam(&mut canvas, height, true, 20113);
}

pub fn render_beach_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let mut canvas = Canvas::new(buf, width, height, false);
    beach_horizontal(&mut canvas, width, height, true);
}

pub fn render_beach_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    beach_horizontal(&mut canvas, width, height, !flush);
}

pub fn render_beach_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    beach_vertical_seam(&mut canvas, height, false, 20113 + 487 * flip_x as u32);
}

pub fn render_seaweed_horizontal_seam(buf: &mut [u8], width: i32, height: i32) {
    let depth = height as usize;
    let span = width as usize;
    let mut strip = vec![0; depth * span * 4];
    let mut canvas = Canvas::new(&mut strip, height, width, false);
    seaweed_seam(&mut canvas, width, true, 7919 + 431);
    for (index, pixel) in buf.chunks_exact_mut(4).enumerate() {
        let source = ((index % span) * depth + index / span) * 4;
        pixel.copy_from_slice(&strip[source..source + 4]);
    }
}

pub fn render_seaweed_window_top(buf: &mut [u8], width: i32, height: i32, flush: bool) {
    let mut canvas = Canvas::new(buf, width, height, false);
    if flush {
        seaweed_horizontal(&mut canvas, width, false);
    } else {
        seaweed_window_ledge(&mut canvas, width, height);
    }
}

pub fn render_seaweed_side_window(buf: &mut [u8], width: i32, height: i32, flip_x: bool) {
    let mut canvas = Canvas::new(buf, width, height, flip_x);
    seaweed_seam(&mut canvas, height, false, 7919 + 613 + 311 * flip_x as u32);
}

#[derive(Clone, Copy, Debug)]
pub struct SeaweedBubble {
    pub x: f32,
    pub y: f32,
    pub rise: f32,
    pub radius: f32,
    pub speed: f32,
    pub sway: f32,
    pub phase: f32,
}

fn seaweed_rng(seed: u32) -> impl FnMut() -> f32 {
    let mut state = seed;
    move || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    }
}

fn seaweed_bubble(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32) {
    if alpha <= 0.01 { return; }
    c.fill_circle(x, y, r + 0.35, [22, 92, 104], 0.30 * alpha);
    c.fill_circle(x, y, r, [164, 236, 232], 0.48 * alpha);
    c.fill_circle(x, y, (r - 0.55).max(0.35), [22, 82, 90], 0.20 * alpha);
    c.fill_circle(x - r * 0.32, y - r * 0.32, (r * 0.36).max(0.45), [244, 255, 254], 0.92 * alpha);
}

pub fn seaweed_bubbles_for_strip(
    width: i32,
    height: i32,
    kind: Option<crate::edge::SeaweedKind>,
    side: Option<bool>,
    bottom: bool,
) -> Vec<SeaweedBubble> {
    use crate::edge::SeaweedKind;
    let mut bubbles = Vec::new();
    let seed = 13371u32
        .wrapping_add((width as u32).wrapping_mul(31))
        .wrapping_add((height as u32).wrapping_mul(97))
        .wrapping_add(side.map_or(0, |r| 503 + 197 * r as u32))
        .wrapping_add(bottom as u32 * 811);
    let mut rand = seaweed_rng(seed);

    if let Some(right) = side {
        // Left & right vertical screen edges: lively rising bubble streams along the full height.
        let mut y = 64.0 + rand() * 55.0;
        while y < height as f32 - 36.0 {
            let count = 2 + (rand() * 3.0) as usize;
            let base_x = 5.0 + rand() * 24.0;
            for _ in 0..count {
                let lx = (base_x + (rand() - 0.5) * 10.0).clamp(4.0, (width - 6).max(6) as f32);
                let x = if right { (width - 1) as f32 - lx } else { lx };
                bubbles.push(SeaweedBubble {
                    x,
                    y: (y + (rand() - 0.5) * 26.0).clamp(24.0, (height - 10).max(24) as f32),
                    rise: 42.0 + rand() * 54.0,
                    radius: 1.15 + rand() * 1.55,
                    speed: 14.0 + rand() * 14.0,
                    sway: 1.8 + rand() * 2.8,
                    phase: rand(),
                });
            }
            y += 72.0 + rand() * 98.0;
        }
        return bubbles;
    }

    match kind {
        Some(SeaweedKind::VerticalSeam | SeaweedKind::SideWindow { .. }) => {
            let scale = ((width - 2) as f32 / 46.0).clamp(0.45, 0.95);
            let min_x = 3.0;
            let max_x = (width as f32 - 3.0).max(min_x + 1.0);
            let mut y = 48.0 + rand() * 48.0;
            while y < height as f32 - 24.0 {
                let count = 2 + (rand() * 3.0) as usize;
                for _ in 0..count {
                    bubbles.push(SeaweedBubble {
                        x: min_x + rand() * (max_x - min_x),
                        y: (y + (rand() - 0.5) * 24.0).clamp(20.0, (height - 8).max(20) as f32),
                        rise: 34.0 + rand() * 46.0,
                        radius: (1.0 + rand() * 1.35) * scale,
                        speed: 13.0 + rand() * 13.0,
                        sway: (1.2 + rand() * 2.2) * scale,
                        phase: rand(),
                    });
                }
                y += 68.0 + rand() * 96.0;
            }
        }
        Some(SeaweedKind::HorizontalSeam) => {
            let scale = ((height - 2) as f32 / 46.0).clamp(0.42, 0.92);
            let rise = (height as f32 - 6.0).clamp(8.0, 36.0);
            let mut x = 36.0 + rand() * 50.0;
            while x < width as f32 - 30.0 {
                bubbles.push(SeaweedBubble {
                    x,
                    y: (height as f32 - 3.0).max(6.0),
                    rise,
                    radius: (0.95 + rand() * 1.15) * scale,
                    speed: 10.0 + rand() * 10.0,
                    sway: (1.2 + rand() * 2.0) * scale,
                    phase: rand(),
                });
                x += 64.0 + rand() * 105.0;
            }
        }
        Some(SeaweedKind::WindowTop { flush }) => {
            let max_rise = if flush { 20.0 } else { (height as f32 - 8.0).clamp(12.0, 44.0) };
            let start_y = if flush { 24.0_f32.min((height - 4) as f32) } else { (height - 4) as f32 };
            let mut x = 40.0 + rand() * 55.0;
            while x < width as f32 - 32.0 {
                let count = 1 + (rand() * 2.0) as usize;
                for _ in 0..count {
                    bubbles.push(SeaweedBubble {
                        x: (x + (rand() - 0.5) * 18.0).clamp(6.0, (width - 6).max(6) as f32),
                        y: start_y,
                        rise: (max_rise * (0.65 + rand() * 0.35)).max(8.0),
                        radius: 1.0 + rand() * 1.35,
                        speed: 11.0 + rand() * 11.0,
                        sway: 1.5 + rand() * 2.4,
                        phase: rand(),
                    });
                }
                x += 78.0 + rand() * 120.0;
            }
        }
        None if bottom => {
            let mut x = 36.0 + rand() * 55.0;
            while x < width as f32 - 32.0 {
                let count = 1 + (rand() * 3.0) as usize;
                for _ in 0..count {
                    bubbles.push(SeaweedBubble {
                        x: (x + (rand() - 0.5) * 24.0).clamp(6.0, (width - 6).max(6) as f32),
                        y: (height - 5) as f32,
                        rise: 28.0 + rand() * 22.0,
                        radius: 1.05 + rand() * 1.45,
                        speed: 12.0 + rand() * 12.0,
                        sway: 1.8 + rand() * 2.6,
                        phase: rand(),
                    });
                }
                x += 76.0 + rand() * 125.0;
            }
        }
        Some(SeaweedKind::Junction { .. }) | None => {}
    }

    bubbles
}

fn graveyard_wisp(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32, violet: bool) {
    if alpha <= 0.01 { return; }
    let (halo, core) = if violet {
        ([162, 124, 245], [234, 222, 255])
    } else {
        ([88, 224, 232], [228, 254, 255])
    };
    c.fill_circle(x, y, r * 2.1, halo, 0.22 * alpha);
    c.fill_circle(x, y, r * 1.2, halo, 0.50 * alpha);
    c.fill_circle(x, y, (r * 0.62).max(0.55), core, 0.92 * alpha);
}

pub fn draw_seaweed_bubbles(
    buf: &mut [u8],
    width: i32,
    height: i32,
    bubbles: &[SeaweedBubble],
    time: f32,
    style: Style,
) {
    let mut canvas = Canvas::on_existing(buf, width, height);
    for (idx, b) in bubbles.iter().enumerate() {
        let cycle = (b.rise / b.speed.max(1.0)).max(0.4);
        let u = (time / cycle + b.phase).rem_euclid(1.0);
        let fade_in = (u / 0.14).min(1.0);
        let fade_out = ((1.0 - u) / 0.18).min(1.0);
        let alpha = fade_in * fade_out;
        let x = b.x + (u * std::f32::consts::TAU * 1.4 + b.phase * 6.28).sin() * b.sway;
        let y = if style == Style::Snow { b.y - b.rise + u * b.rise } else { b.y - u * b.rise };
        let r = b.radius * (0.82 + 0.28 * u);
        if style == Style::Graveyard {
            graveyard_wisp(&mut canvas, x, y, r, alpha, idx % 3 == 0);
        } else if style == Style::Meadow {
            meadow_ambient(&mut canvas, x, y, r * 0.9, alpha, time, idx);
        } else if style == Style::Farm {
            meadow_pollen(&mut canvas, x, y, r * 0.85, alpha);
        } else if style == Style::Cyberpunk {
            cyberpunk_spark(&mut canvas, x, y, r * 0.9, alpha, idx % 3);
        } else if style == Style::Space {
            space_sparkle(&mut canvas, x, y, r, alpha, time, idx);
        } else if style == Style::Snow {
            snow_flake(&mut canvas, x, y, r, alpha, time, idx);
        } else if style == Style::Beach {
            beach_sparkle(&mut canvas, x, y, r, alpha, idx);
        } else {
            seaweed_bubble(&mut canvas, x, y, r, alpha);
        }
    }
}

fn beach_sparkle(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32, idx: usize) {
    if alpha <= 0.01 { return; }
    let (halo, core) = match idx % 3 {
        0 => ([255, 224, 98], [255, 252, 228]),  // golden sun glint
        1 => ([112, 228, 242], [238, 254, 255]), // sea spray shimmer
        _ => ([255, 168, 188], [255, 242, 246]), // tropical blossom mote
    };
    c.fill_circle(x, y, r * 1.7, halo, 0.25 * alpha);
    c.fill_circle(x, y, (r * 0.72).max(0.55), core, 0.90 * alpha);
}

#[derive(Clone, Copy)]
struct CloudBedPalette {
    outer_shadow: [u8; 3],
    rim: [u8; 3],
    mid: [u8; 3],
    core: [u8; 3],
    highlight: [u8; 3],
}

const SNOW_CLOUD_PALETTE: CloudBedPalette = CloudBedPalette {
    outer_shadow: [68, 98, 134],
    rim: [122, 154, 188],
    mid: [158, 184, 210],
    core: [192, 208, 224],
    highlight: [220, 232, 244],
};

const BEACH_CLOUD_PALETTE: CloudBedPalette = CloudBedPalette {
    outer_shadow: [152, 112, 54],
    rim: [210, 168, 96],
    mid: [238, 206, 136],
    core: [251, 230, 172],
    highlight: [255, 246, 210],
};

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).round() as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).round() as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).round() as u8,
    ]
}

/// Broad, convex circular-arc puff wave in [0.0, 1.0] so the border silhouette reads as
/// one giant billowing cloud rather than discrete circles or choppy waves.
#[inline]
fn cloud_puff_wave(t: f32, seed: f32) -> f32 {
    let d1 = (t * 0.027 + seed * 1.13).sin().abs().powf(0.52);
    let d2 = (t * 0.049 + seed * 2.37 + 1.1).sin().abs().powf(0.56);
    let d3 = (t * 0.083 + seed * 0.71 + 2.4).sin().abs().powf(0.62);
    (d1 * 0.54 + d2 * 0.32 + d3 * 0.14).clamp(0.0, 1.0)
}

#[inline]
fn paint_cloud_pixel(c: &mut Canvas, px: i32, py: i32, d: f32, seed: f32, pal: CloudBedPalette) {
    if d < -2.4 {
        return;
    }
    if d < 0.0 {
        let s = ((d + 2.4) / 2.4).clamp(0.0, 1.0);
        let [r, g, b] = pal.outer_shadow;
        c.blend_pixel(px, py, r, g, b, s * s * 0.22);
        return;
    }
    let alpha = (d * 1.2 + 0.35).clamp(0.0, 1.0);
    let rim_t = smoothstep(0.0, 3.8, d);
    let core_t = smoothstep(2.5, 11.0, d);
    let mut col = lerp_rgb(lerp_rgb(pal.rim, pal.mid, rim_t), pal.core, core_t);

    // Broad, subtle volumetric cumulus shading inside the cloud body.
    if core_t > 0.05 {
        let fx = px as f32;
        let fy = py as f32;
        let billow = 0.5
            + 0.28 * (fx * 0.024 + fy * 0.017 + seed).sin()
            + 0.22 * (fx * 0.015 - fy * 0.029 + seed * 1.7).cos();
        if billow > 0.52 {
            col = lerp_rgb(col, pal.highlight, ((billow - 0.52) * 1.15 * core_t).clamp(0.0, 0.45));
        } else if billow < 0.48 {
            col = lerp_rgb(col, pal.mid, ((0.48 - billow) * 0.75 * core_t).clamp(0.0, 0.32));
        }
    }
    c.blend_pixel(px, py, col[0], col[1], col[2], alpha);
}

/// Renders a continuous horizontal cloud-bed band (either anchored to `y = 0` when `both_edges = false`,
/// or billowing on both top and bottom edges when `both_edges = true`).
fn render_cloud_horizontal(c: &mut Canvas, span: i32, avail_h: i32, both_edges: bool, seed: f32, pal: CloudBedPalette) {
    let h = avail_h as f32;
    let bleed = crate::edge::CLOUD_BLEED as f32;
    let max_bleed = if both_edges { bleed.min(h * 0.48) } else { bleed.min(h * 0.75) };
    let base_puff = 0.8_f32.min(max_bleed * 0.25);
    let amp = (max_bleed - base_puff - 1.5).clamp(1.2, 2.8);

    for px in 0..span {
        let xf = px as f32;
        let top_bound = if both_edges {
            (max_bleed - base_puff) - cloud_puff_wave(xf, seed) * amp
        } else {
            -100.0
        };
        let bot_bound = (h - max_bleed + base_puff) + cloud_puff_wave(xf, seed + 4.3) * amp;
        for py in 0..avail_h {
            let yf = py as f32 + 0.5;
            let d = (yf - top_bound).min(bot_bound - yf);
            paint_cloud_pixel(c, px, py, d, seed, pal);
        }
    }
}

/// Renders a continuous vertical cloud-bed band (either anchored to `x = 0` when `both_edges = false`,
/// or billowing on both left and right edges when `both_edges = true`).
fn render_cloud_vertical(c: &mut Canvas, span: i32, both_edges: bool, seed: f32, pal: CloudBedPalette) {
    let w = c.w;
    let wf = w as f32;
    let bleed = crate::edge::CLOUD_BLEED as f32;
    let max_bleed = if both_edges { bleed.min(wf * 0.48) } else { bleed.min(wf * 0.75) };
    let base_puff = 0.8_f32.min(max_bleed * 0.25);
    let amp = (max_bleed - base_puff - 1.5).clamp(1.2, 2.8);

    for py in 0..span {
        let yf = py as f32;
        let left_bound = if both_edges {
            (max_bleed - base_puff) - cloud_puff_wave(yf, seed) * amp
        } else {
            -100.0
        };
        let right_bound = (wf - max_bleed + base_puff) + cloud_puff_wave(yf, seed + 5.7) * amp;
        for px in 0..w {
            let xf = px as f32 + 0.5;
            let d = (xf - left_bound).min(right_bound - xf);
            paint_cloud_pixel(c, px, py, d, seed, pal);
        }
    }
}

/// Renders a continuous monitor-edge cloud bank hugging `x = 0` and billowing inward by ~4..8.4px.
fn render_cloud_side(c: &mut Canvas, height: i32, seed: f32, pal: CloudBedPalette) {
    let w = c.w.min(18);
    for py in 0..height {
        let yf = py as f32;
        let right_bound = 4.2 + cloud_puff_wave(yf, seed) * 4.2;
        for px in 0..w {
            let xf = px as f32 + 0.5;
            let d = right_bound - xf;
            paint_cloud_pixel(c, px, py, d, seed, pal);
        }
    }
}

/// Renders a smooth, continuous sea-and-foam bottom wave band (no scattered toys or jagged shapes)
/// so swimming pets still glide along the taskbar water while keeping the unified cloud aesthetic.
fn render_cloud_sea_bottom(
    c: &mut Canvas,
    span: i32,
    avail_h: i32,
    seed: f32,
    base_h: f32,
    amp_h: f32,
    deep: [u8; 3],
    mid: [u8; 3],
    crest: [u8; 3],
    shadow: [u8; 3],
) {
    let h = avail_h as f32;
    for px in 0..span {
        let xf = px as f32;
        let wave_h = base_h + cloud_puff_wave(xf, seed) * amp_h;
        let top_y = h - wave_h;
        let y_start = ((top_y - 3.0).floor() as i32).max(0);
        for py in y_start..avail_h {
            let yf = py as f32 + 0.5;
            let d = yf - top_y;
            if d < -2.2 {
                continue;
            }
            if d < 0.0 {
                let s = ((d + 2.2) / 2.2).clamp(0.0, 1.0);
                c.blend_pixel(px, py, shadow[0], shadow[1], shadow[2], s * s * 0.22);
                continue;
            }
            let alpha = (d * 1.15 + 0.35).clamp(0.0, 1.0);
            let foam_t = smoothstep(0.0, 4.6, d);
            let depth_t = smoothstep(4.2, wave_h.max(8.0), d);
            let col = lerp_rgb(lerp_rgb(crest, mid, foam_t), deep, depth_t);
            c.blend_pixel(px, py, col[0], col[1], col[2], alpha);
        }
    }
}

/// Bottom taskbar edge for Beach theme: slim continuous tropical turquoise surf with soft foamy crest.
fn beach_sea_bottom(c: &mut Canvas, span: i32, avail_h: i32) {
    render_cloud_sea_bottom(
        c,
        span,
        avail_h,
        2.3,
        9.5,
        5.0,
        [20, 128, 174],
        [62, 192, 218],
        [244, 251, 246],
        [28, 108, 138],
    );
}

fn draw_beach_umbrella(c: &mut Canvas, cx: f32, base_y: f32, s: f32, stripe_col: [u8; 3]) {
    let ink = [56, 42, 34];
    let white = [252, 250, 246];
    let pole = [138, 98, 56];
    // Soft sand shadow under umbrella
    c.fill_ellipse_rot(cx + 0.8 * s, base_y + 0.6 * s, 7.2 * s, 2.0 * s, 0.0, [168, 126, 66], 0.48);
    // Slightly tilted wooden pole
    let top = (cx + 1.2 * s, base_y - 13.5 * s);
    c.fill_capsule(cx, base_y, top.0, top.1, 1.25 * s, ink, 0.94);
    c.fill_capsule(cx, base_y, top.0, top.1, 0.78 * s, pole, 1.0);
    // Domed striped canopy
    let w = 10.2 * s;
    let rim_y = top.1 + 4.8 * s;
    let peak_y = top.1 - 2.6 * s;
    c.fill_triangle((top.0 - w - 0.8 * s, rim_y + 0.5 * s), (top.0 + w + 0.8 * s, rim_y + 0.5 * s), (top.0, peak_y - 0.8 * s), ink, 0.94);
    c.fill_ellipse_rot(top.0, rim_y - 0.6 * s, w * 0.96, 2.4 * s, 0.0, ink, 0.92);
    c.fill_triangle((top.0 - w, rim_y), (top.0 + w, rim_y), (top.0, peak_y), white, 1.0);
    c.fill_triangle((top.0 - w * 0.64, rim_y), (top.0 + w * 0.64, rim_y), (top.0, peak_y), stripe_col, 0.98);
    c.fill_triangle((top.0 - w * 0.24, rim_y), (top.0 + w * 0.24, rim_y), (top.0, peak_y), white, 0.98);
    // Scalloped canopy rim & wooden finial knob
    for i in -2..=2 {
        let sx = top.0 + i as f32 * (w * 0.38);
        let col = if i % 2 == 0 { white } else { stripe_col };
        c.fill_circle(sx, rim_y, 1.45 * s, col, 0.98);
    }
    c.fill_circle(top.0, peak_y - 0.5 * s, 1.1 * s, pole, 1.0);
}

fn draw_beach_ball(c: &mut Canvas, cx: f32, cy: f32, r: f32, col_a: [u8; 3], col_b: [u8; 3]) {
    let ink = [52, 40, 34];
    c.fill_ellipse_rot(cx, cy + r * 0.85, r * 0.92, r * 0.32, 0.0, [168, 126, 66], 0.50);
    c.fill_circle(cx, cy, r + 0.8, ink, 0.94);
    c.fill_circle(cx, cy, r, [252, 252, 255], 1.0);
    c.fill_ellipse_rot(cx - r * 0.40, cy, r * 0.36, r * 0.84, -0.18, col_a, 0.96);
    c.fill_ellipse_rot(cx + r * 0.40, cy, r * 0.36, r * 0.84, 0.18, col_b, 0.96);
    c.fill_circle(cx, cy - r * 0.62, r * 0.24, [252, 212, 56], 0.98);
    c.fill_circle(cx - r * 0.26, cy - r * 0.28, r * 0.22, [255, 255, 255], 0.84);
}

fn draw_beach_lounger(c: &mut Canvas, cx: f32, base_y: f32, s: f32, fabric_col: [u8; 3], flip: bool) {
    let ink = [56, 42, 34];
    let wood = [154, 106, 56];
    let dir = if flip { -1.0 } else { 1.0 };

    // Soft sand shadow under lounge chair
    c.fill_ellipse_rot(cx, base_y + 0.6 * s, 11.2 * s, 2.0 * s, 0.0, [168, 126, 66], 0.48);

    // Wooden legs
    let seat_y = base_y - 3.2 * s;
    let back_hinge = (cx - dir * 4.5 * s, seat_y);
    let front_end = (cx + dir * 9.5 * s, seat_y);
    let head_top = (cx - dir * 11.2 * s, seat_y - 6.2 * s);

    for (a, b) in [
        ((cx - dir * 6.8 * s, base_y), (cx - dir * 4.8 * s, seat_y)),
        ((cx + dir * 7.6 * s, base_y), (cx + dir * 6.6 * s, seat_y)),
    ] {
        c.fill_capsule(a.0, a.1, b.0, b.1, 1.15 * s, ink, 0.94);
        c.fill_capsule(a.0, a.1, b.0, b.1, 0.72 * s, wood, 1.0);
    }

    // Wooden frame + reclining striped cushion
    c.fill_capsule(back_hinge.0, back_hinge.1, front_end.0, front_end.1, 2.05 * s, ink, 0.94);
    c.fill_capsule(back_hinge.0, back_hinge.1, head_top.0, head_top.1, 2.05 * s, ink, 0.94);
    c.fill_capsule(back_hinge.0, back_hinge.1 + 0.45 * s, front_end.0, front_end.1 + 0.45 * s, 1.15 * s, wood, 1.0);
    c.fill_capsule(back_hinge.0, back_hinge.1 - 0.35 * s, front_end.0, front_end.1 - 0.35 * s, 1.25 * s, fabric_col, 1.0);
    c.fill_capsule(back_hinge.0, back_hinge.1 - 0.35 * s, head_top.0, head_top.1 - 0.35 * s, 1.30 * s, fabric_col, 1.0);

    // Crisp white fabric accent stripe + cozy pillow headrest
    c.fill_capsule(
        cx - dir * 1.5 * s,
        seat_y - 0.5 * s,
        cx + dir * 5.8 * s,
        seat_y - 0.5 * s,
        0.55 * s,
        [252, 252, 255],
        0.90,
    );
    let pillow = (cx - dir * 9.0 * s, seat_y - 5.2 * s);
    c.fill_ellipse_rot(pillow.0, pillow.1, 2.5 * s, 1.5 * s, dir * 0.55, ink, 0.90);
    c.fill_ellipse_rot(pillow.0, pillow.1, 1.85 * s, 1.05 * s, dir * 0.55, [252, 250, 246], 1.0);
}

/// Horizontal golden sand-cloud border (window tops & horizontal seams between windows)
/// with umbrellas, beach balls, and lounge chairs resting on the sand.
fn beach_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    render_cloud_horizontal(c, span, avail_h, upright, 3.1 + upright as u32 as f32 * 1.9, BEACH_CLOUD_PALETTE);

    if avail_h < 18 || span < 72 {
        return;
    }
    let mut rand = seaweed_rng(20113 + 233 * upright as u32 + span as u32 * 7);
    let h = avail_h as f32;
    let s = (h / 34.0).clamp(0.62, 0.92);
    let base_y = if upright {
        (h * 0.68).clamp(13.0 * s, h - 6.0)
    } else {
        (h - 9.0).clamp(12.0 * s, h - 6.0)
    };
    let mut x = 36.0 + rand() * 34.0;
    let mut idx = 0usize;
    while x < span as f32 - 36.0 {
        match idx % 3 {
            0 => {
                // Umbrella + lounge chair lounging spot
                let scol = if idx % 6 == 0 { [238, 72, 68] } else { [46, 166, 226] };
                draw_beach_umbrella(c, x, base_y, s, scol);
                if x + 22.0 * s < span as f32 - 22.0 {
                    let fcol = if idx % 6 == 0 { [48, 188, 214] } else { [248, 134, 72] };
                    draw_beach_lounger(c, x + 15.5 * s, base_y + 0.5 * s, s * 0.92, fcol, false);
                }
            }
            1 => {
                // Colorful beach ball
                let r = (4.4 * s).clamp(3.2, 5.4);
                let (ca, cb) = if idx % 2 == 0 {
                    ([242, 68, 68], [52, 158, 236])
                } else {
                    ([252, 168, 48], [48, 192, 186])
                };
                draw_beach_ball(c, x, base_y - r * 0.85, r, ca, cb);
            }
            _ => {
                // Solo reclining beach lounge chair
                let fcol = if idx % 2 == 0 { [244, 102, 128] } else { [54, 182, 218] };
                draw_beach_lounger(c, x, base_y, s, fcol, idx % 2 == 1);
            }
        }
        idx += 1;
        x += 92.0 + rand() * 78.0;
    }
}

/// Left & right vertical screen edges for Beach theme: smooth continuous golden sand-cloud bank
/// with umbrellas, beach balls, and lounge chairs perched along the sand.
fn beach_side(c: &mut Canvas, height: i32, right: bool) {
    render_cloud_side(c, height, if right { 7.4 } else { 1.8 }, BEACH_CLOUD_PALETTE);

    let mut rand = seaweed_rng(20347 + 331 * right as u32);
    let mut py = 58.0 + rand() * 44.0;
    let mut idx = 0usize;
    while py < height as f32 - 58.0 {
        match idx % 3 {
            0 => {
                let scol = if idx % 6 == 0 { [238, 72, 68] } else { [46, 166, 226] };
                draw_beach_umbrella(c, 9.5, py, 0.72, scol);
            }
            1 => {
                let (ca, cb) = if idx % 2 == 0 {
                    ([242, 68, 68], [52, 158, 236])
                } else {
                    ([252, 168, 48], [48, 192, 186])
                };
                draw_beach_ball(c, 7.0, py - 3.4, 3.5, ca, cb);
            }
            _ => {
                let fcol = if idx % 2 == 0 { [48, 188, 214] } else { [244, 102, 92] };
                draw_beach_lounger(c, 10.0, py, 0.68, fcol, false);
            }
        }
        idx += 1;
        py += 116.0 + rand() * 88.0;
    }
}

/// Vertical seam & side-window gap fill for Beach theme: unified billowing golden sand-cloud
/// with beach balls, umbrellas, and lounge chairs where the sand band has room.
fn beach_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    render_cloud_vertical(c, span, alternate, (seed % 97) as f32 * 0.37, BEACH_CLOUD_PALETTE);

    let cw = c.w as f32;
    if cw < 18.0 || span < 90 {
        return;
    }
    let mut rand = seaweed_rng(seed);
    let cx = if alternate { cw * 0.5 } else { (cw * 0.42).clamp(9.0, cw - 11.0) };
    let mut py = 56.0 + rand() * 54.0;
    let mut idx = 0usize;
    while py < span as f32 - 48.0 {
        if cw >= 28.0 {
            let s = (cw / 34.0).clamp(0.76, 1.05);
            match idx % 3 {
                0 => {
                    let scol = if idx % 6 == 0 { [238, 72, 68] } else { [46, 166, 226] };
                    draw_beach_umbrella(c, cx, py, s, scol);
                }
                1 => {
                    draw_beach_ball(c, cx, py - 4.0 * s, 4.3 * s, [242, 68, 68], [52, 158, 236]);
                }
                _ => {
                    let fcol = if idx % 2 == 0 { [48, 188, 214] } else { [248, 142, 76] };
                    draw_beach_lounger(c, cx, py, s * 0.9, fcol, idx % 2 == 1);
                }
            }
        } else {
            let r = (cw * 0.19).clamp(3.2, 4.4);
            let (ca, cb) = if idx % 2 == 0 {
                ([242, 68, 68], [52, 158, 236])
            } else {
                ([252, 168, 48], [48, 192, 186])
            };
            draw_beach_ball(c, cx, py - r, r, ca, cb);
        }
        idx += 1;
        py += 118.0 + rand() * 92.0;
    }
}

fn snow_flake(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32, time: f32, idx: usize) {
    if alpha <= 0.01 { return; }
    if idx % 3 == 0 {
        // 6-pointed crystalline snowflake rotating gently as it falls!
        let arm = (r * 1.9).max(2.3);
        let rot = time * 0.9 + idx as f32 * 0.7;
        for k in 0..3 {
            let a = rot + k as f32 * (std::f32::consts::PI / 3.0);
            let (sa, ca) = a.sin_cos();
            c.fill_capsule(x - ca * arm, y - sa * arm, x + ca * arm, y + sa * arm, 0.45, [186, 210, 230], 0.85 * alpha);
        }
        c.fill_circle(x, y, 0.95, [216, 228, 240], 0.88 * alpha);
    } else {
        // Soft falling snow dot with frosty halo
        c.fill_circle(x, y, r * 1.35, [168, 196, 220], 0.30 * alpha);
        c.fill_circle(x, y, (r * 0.85).max(0.7), [214, 226, 238], 0.86 * alpha);
    }
}

/// Animated twinkling fairy-light or tree-top star on a Snow scene strip.
#[derive(Clone, Copy, Debug)]
pub struct SnowLight {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub color: [u8; 3],
    pub phase: f32,
    pub speed: f32,
    pub star: bool,
}

/// Renders animated twinkling Christmas fairy lights and star shimmer over `buf`.
pub fn draw_snow_lights(buf: &mut [u8], width: i32, height: i32, lights: &[SnowLight], time: f32) {
    if lights.is_empty() {
        return;
    }
    let mut c = Canvas::on_existing(buf, width, height);
    for l in lights {
        let wave = 0.5 + 0.5 * (time * l.speed + l.phase).sin();
        let pulse = 0.38 + 0.62 * (wave * wave);
        let core = [
            ((l.color[0] as f32) * 0.45 + 255.0 * 0.55) as u8,
            ((l.color[1] as f32) * 0.45 + 255.0 * 0.55) as u8,
            ((l.color[2] as f32) * 0.45 + 255.0 * 0.55) as u8,
        ];
        if l.star {
            let arm = l.r * (1.25 + 0.45 * pulse);
            c.fill_circle(l.x, l.y, l.r * 2.4, l.color, 0.24 * pulse);
            c.fill_capsule(l.x - arm, l.y, l.x + arm, l.y, 0.48, core, 0.85 * pulse);
            c.fill_capsule(l.x, l.y - arm, l.x, l.y + arm, 0.48, core, 0.85 * pulse);
            c.fill_circle(l.x, l.y, l.r * 0.72, core, 0.96 * pulse);
        } else {
            c.fill_circle(l.x, l.y, l.r * 2.7, l.color, 0.25 * pulse);
            c.fill_circle(l.x, l.y, l.r * 1.45, l.color, 0.58 * pulse);
            c.fill_circle(l.x, l.y, (l.r * 0.72).max(0.55), core, 0.96 * pulse);
        }
    }
}

/// Draws a festive snowy Christmas tree with 3 layered pine tiers, snow frosting,
/// golden star, and multi-color twinkling fairy lights (pushed into `lights`).
fn draw_christmas_tree(
    c: &mut Canvas,
    cx: f32,
    base_y: f32,
    s: f32,
    seed: u32,
    lights: &mut Vec<SnowLight>,
) {
    let outline = [20, 46, 38];
    let pine_dark = [28, 82, 56];
    let pine_mid = [40, 112, 72];
    let pine_hi = [62, 142, 92];
    let snow_frost = [206, 222, 236];
    let snow_hi = [226, 236, 246];
    let trunk_col = [104, 68, 42];
    let trunk_dark = [66, 42, 26];

    // Subtle ground shadow
    c.fill_ellipse_rot(cx, base_y + 0.5 * s, 8.8 * s, 2.0 * s, 0.0, [58, 92, 128], 0.34);

    // Cozy wooden trunk
    c.fill_capsule(cx, base_y - 3.6 * s, cx, base_y - 0.3 * s, 2.1 * s, trunk_dark, 0.96);
    c.fill_capsule(cx - 0.3 * s, base_y - 3.5 * s, cx - 0.3 * s, base_y - 0.4 * s, 1.35 * s, trunk_col, 1.0);

    // 3 layered evergreen tiers (bottom -> middle -> top)
    let tiers: [(f32, f32, f32); 3] = [
        (base_y - 3.2 * s, base_y - 13.8 * s, 10.6 * s),
        (base_y - 9.4 * s, base_y - 20.2 * s, 8.5 * s),
        (base_y - 15.2 * s, base_y - 26.8 * s, 6.2 * s),
    ];
    for &(y_bot, y_top, hw) in &tiers {
        // Dark pine silhouette
        c.fill_triangle(
            (cx - hw - 0.9 * s, y_bot + 0.6 * s),
            (cx + hw + 0.9 * s, y_bot + 0.6 * s),
            (cx, y_top - 0.9 * s),
            outline,
            0.94,
        );
        // Main shaded pine body
        c.fill_triangle((cx - hw, y_bot), (cx + hw, y_bot), (cx, y_top), pine_dark, 1.0);
        // Lit left-center foliage
        c.fill_triangle((cx - hw * 0.94, y_bot), (cx + hw * 0.35, y_bot), (cx, y_top), pine_mid, 0.96);
        c.fill_triangle((cx - hw * 0.78, y_bot - 0.4 * s), (cx - hw * 0.05, y_bot - 0.4 * s), (cx, y_top + 0.6 * s), pine_hi, 0.55);
        // Soft snow frosting resting along the branch tips
        for k in -2..=2 {
            let t = k as f32 / 2.2;
            let sx = cx + t * hw * 0.84;
            let sy = y_bot - (1.0 - t.abs()) * 0.7 * s;
            c.fill_ellipse_rot(sx, sy, 2.2 * s, 1.15 * s, 0.0, snow_frost, 0.92);
            c.fill_ellipse_rot(sx - 0.2 * s, sy - 0.3 * s, 1.4 * s, 0.65 * s, 0.0, snow_hi, 0.85);
        }
    }

    // Golden Christmas star on top
    let star_y = base_y - 27.6 * s;
    c.fill_circle(cx, star_y, 2.2 * s, [238, 178, 42], 0.95);
    c.fill_triangle((cx - 2.6 * s, star_y), (cx + 2.6 * s, star_y), (cx, star_y - 3.2 * s), [252, 214, 78], 1.0);
    c.fill_triangle((cx - 2.6 * s, star_y), (cx + 2.6 * s, star_y), (cx, star_y + 2.6 * s), [242, 186, 48], 1.0);
    c.fill_circle(cx, star_y, 1.15 * s, [255, 246, 186], 0.98);
    lights.push(SnowLight {
        x: cx,
        y: star_y,
        r: 1.75 * s,
        color: [255, 218, 78],
        phase: (seed as f32) * 0.73,
        speed: 2.6,
        star: true,
    });

    // Multi-colored fairy lights draped in diagonal garlands across the 3 tiers
    const BULB_COLORS: [[u8; 3]; 5] = [
        [255, 82, 82],   // festive red
        [255, 214, 68],  // warm gold
        [76, 214, 255],  // ice cyan
        [88, 232, 132],  // emerald green
        [255, 132, 214], // berry pink
    ];
    let bulbs: [(f32, f32); 9] = [
        (-5.8, -5.2), (-0.8, -6.4), (4.6, -5.0),
        (-4.5, -11.4), (0.6, -12.6), (4.2, -11.0),
        (-2.6, -17.2), (2.2, -16.8),
        (-0.4, -21.8),
    ];
    for (i, &(dx, dy)) in bulbs.iter().enumerate() {
        let bx = cx + dx * s;
        let by = base_y + dy * s;
        let col = BULB_COLORS[(seed as usize + i) % BULB_COLORS.len()];
        // Static dark socket + dim bulb body so it reads clearly even at low pulse
        c.fill_circle(bx, by, 1.25 * s, outline, 0.75);
        c.fill_circle(bx, by, 0.95 * s, col, 0.85);
        lights.push(SnowLight {
            x: bx,
            y: by,
            r: (1.05 * s).clamp(0.85, 1.45),
            color: col,
            phase: (seed as f32) * 1.17 + (i as f32) * 1.45,
            speed: 3.1 + ((seed as usize + i) % 3) as f32 * 0.75,
            star: false,
        });
    }
}

/// Sculpted jagged Arctic glacier iceberg floating in the sea border.
fn draw_iceberg(c: &mut Canvas, cx: f32, water_y: f32, w: f32, h: f32, flip: bool) {
    let dir = if flip { -1.0 } else { 1.0 };
    let hw = w * 0.5;
    // Submerged turquoise underwater shelf
    c.fill_ellipse_rot(cx, water_y + 2.8, hw * 1.08, 4.2, 0.0, [48, 136, 186], 0.52);

    let peak_x = cx - dir * hw * 0.18;
    let peak_y = water_y - h;
    let sh_x = cx + dir * hw * 0.46;
    let sh_y = water_y - h * 0.56;
    let ridge_x = cx + dir * hw * 0.08;

    // Subtle icy outline
    c.fill_triangle((cx - hw - 0.8, water_y + 0.8), (cx + hw + 0.8, water_y + 0.8), (peak_x, peak_y - 0.8), [52, 102, 146], 0.65);
    c.fill_triangle((cx - hw * 0.2, water_y + 0.8), (cx + hw + 0.8, water_y + 0.8), (sh_x, sh_y - 0.8), [52, 102, 146], 0.60);

    // Secondary shoulder peak (shaded glacier blue)
    c.fill_triangle((cx - hw * 0.15, water_y + 0.5), (cx + hw, water_y + 0.5), (sh_x, sh_y), [118, 168, 206], 0.96);
    c.fill_triangle((cx - hw * 0.15, water_y + 0.5), (sh_x - dir * hw * 0.08, water_y + 0.5), (sh_x, sh_y), [184, 208, 228], 0.94);

    // Main glacier peak: shadow side + sunlit frosted snow face
    c.fill_triangle((ridge_x, water_y + 0.5), (cx + hw * 0.72, water_y + 0.5), (peak_x, peak_y), [114, 166, 206], 0.98);
    c.fill_triangle((cx - hw, water_y + 0.5), (ridge_x, water_y + 0.5), (peak_x, peak_y), [202, 220, 236], 0.99);
    // Crisp highlight edge along sunlit ridge
    c.fill_capsule(peak_x, peak_y + 0.6, cx - hw * 0.86, water_y - 0.4, 0.85, [224, 236, 246], 0.88);
    c.fill_capsule(peak_x, peak_y + 0.6, ridge_x, water_y - 0.5, 0.65, [170, 204, 228], 0.72);

    // Foamy waterline ripple hugging the iceberg
    c.fill_capsule(cx - hw * 0.95, water_y + 0.6, cx + hw * 0.95, water_y + 0.6, 1.35, [194, 220, 238], 0.85);
    c.fill_capsule(cx - hw * 0.68, water_y + 2.0, cx + hw * 0.68, water_y + 2.0, 0.85, [142, 198, 228], 0.62);
}

/// Flat tabular Arctic ice floe drifting on the sea surface (wide enough to hold a Christmas tree!).
fn draw_ice_floe(c: &mut Canvas, cx: f32, water_y: f32, w: f32, thick: f32) {
    let hw = w * 0.5;
    let top_y = water_y - thick;
    // Underwater turquoise glow
    c.fill_ellipse_rot(cx, water_y + 2.6, hw * 1.05, 3.6, 0.0, [44, 132, 182], 0.50);

    // Vertical glacial-blue ice cliff face
    c.fill_capsule(cx - hw + 2.5, water_y - 1.2, cx + hw - 2.5, water_y - 1.2, (thick * 0.55).max(2.6), [92, 152, 194], 0.96);
    c.fill_capsule(cx - hw + 3.0, water_y - thick * 0.45, cx + hw - 3.0, water_y - thick * 0.45, (thick * 0.42).max(2.0), [128, 182, 218], 0.96);

    // Crisp faceted vertical ice-edge highlights
    c.fill_capsule(cx - hw * 0.42, top_y + 1.4, cx - hw * 0.42, water_y - 0.6, 0.7, [170, 210, 234], 0.68);
    c.fill_capsule(cx + hw * 0.28, top_y + 1.4, cx + hw * 0.28, water_y - 0.6, 0.7, [76, 134, 178], 0.65);

    // Snowy flat top deck of the ice floe
    c.fill_ellipse_rot(cx, top_y + 0.6, hw * 0.98, 2.8, 0.0, [196, 214, 230], 0.99);
    c.fill_ellipse_rot(cx - hw * 0.08, top_y + 0.1, hw * 0.82, 1.8, 0.0, [218, 230, 242], 0.96);

    // Foamy waterline hugging the base of the floe
    c.fill_capsule(cx - hw * 0.96, water_y + 0.9, cx + hw * 0.96, water_y + 0.9, 1.25, [196, 222, 238], 0.86);
    c.fill_capsule(cx - hw * 0.65, water_y + 2.3, cx + hw * 0.65, water_y + 2.3, 0.75, [138, 194, 226], 0.58);
}

/// Small drifting ice chunk floating on the Arctic sea.
fn draw_ice_chunk(c: &mut Canvas, cx: f32, water_y: f32, w: f32) {
    let hw = w * 0.5;
    c.fill_ellipse_rot(cx, water_y + 1.4, hw * 1.05, 2.2, 0.0, [52, 138, 188], 0.45);
    c.fill_ellipse_rot(cx, water_y - 0.4, hw, 2.3, 0.0, [118, 174, 212], 0.94);
    c.fill_ellipse_rot(cx - 0.4, water_y - 1.3, hw * 0.88, 1.5, 0.0, [206, 222, 236], 0.98);
    c.fill_capsule(cx - hw * 0.85, water_y + 0.7, cx + hw * 0.85, water_y + 0.7, 0.85, [190, 218, 236], 0.72);
}

fn render_snow_sea_bottom_inner(c: &mut Canvas, span: i32, avail_h: i32) -> Vec<SnowLight> {
    let mut lights = Vec::new();
    render_cloud_sea_bottom(
        c,
        span,
        avail_h,
        1.7,
        15.0,
        8.5,
        [24, 84, 140],
        [62, 138, 192],
        [204, 218, 232],
        [44, 90, 134],
    );
    if avail_h < 28 || span < 120 {
        return lights;
    }

    let h = avail_h as f32;
    let mut rand = seaweed_rng(18773 + (span as u32).wrapping_mul(13));
    let mut x = 68.0 + rand() * 52.0;
    let mut idx = 0usize;
    while x < span as f32 - 64.0 {
        let wave_h = 15.0 + cloud_puff_wave(x, 1.7) * 8.5;
        let water_y = (h - wave_h + 3.5).clamp(h - 19.0, h - 10.0);
        match idx % 4 {
            0 => {
                // Wide tabular ice floe with a festive lit Christmas tree perched on it!
                let fw = 42.0 + rand() * 14.0;
                let thick = 5.2 + rand() * 1.6;
                draw_ice_floe(c, x, water_y, fw, thick);
                let s = (0.86 + rand() * 0.14).min((water_y - thick - 4.0) / 29.0);
                if s >= 0.62 {
                    draw_christmas_tree(c, x + (rand() - 0.5) * 6.0, water_y - thick + 0.4, s, 300 + idx as u32 * 19, &mut lights);
                }
            }
            1 => {
                // Sculpted jagged glacier iceberg
                let bw = 28.0 + rand() * 14.0;
                let bh = 15.0 + rand() * 9.0;
                draw_iceberg(c, x, water_y + 1.0, bw, bh, idx % 2 == 1);
            }
            2 => {
                // Flat drifting ice floe (empty, clean Arctic drift ice)
                let fw = 30.0 + rand() * 16.0;
                let thick = 4.2 + rand() * 1.6;
                draw_ice_floe(c, x, water_y + 1.2, fw, thick);
            }
            _ => {
                // Small drifting ice chunk cluster
                draw_ice_chunk(c, x - 9.0, water_y + 2.0, 14.0 + rand() * 6.0);
                draw_ice_chunk(c, x + 12.0, water_y + 0.5, 11.0 + rand() * 5.0);
            }
        }
        idx += 1;
        x += 126.0 + rand() * 74.0;
    }
    lights
}

/// Public entry point for the bottom Arctic sea border with drifting icebergs, ice floes,
/// and festive lit Christmas trees; returns the animated twinkling light positions.
pub fn render_snow_sea_bottom_with_lights(buf: &mut [u8], span: i32, avail_h: i32) -> Vec<SnowLight> {
    let mut c = Canvas::new(buf, span, avail_h, false);
    render_snow_sea_bottom_inner(&mut c, span, avail_h)
}

/// Bottom taskbar edge for Snow theme: Arctic ocean wave with drifting ice floes & icebergs.
fn snow_sea_bottom(c: &mut Canvas, span: i32, avail_h: i32) {
    let _ = render_snow_sea_bottom_inner(c, span, avail_h);
}

/// Horizontal snow-cloud border (window tops & horizontal seams between windows).
fn snow_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    render_cloud_horizontal(c, span, avail_h, upright, 1.4 + upright as u32 as f32 * 2.3, SNOW_CLOUD_PALETTE);
}

/// Left & right vertical screen edges for Snow theme: smooth continuous fluffy snow-cloud bank.
fn snow_side(c: &mut Canvas, height: i32, right: bool) {
    render_cloud_side(c, height, if right { 6.1 } else { 0.9 }, SNOW_CLOUD_PALETTE);
}

/// Vertical seam & side-window gap fill for Snow theme: unified billowing snow-cloud.
fn snow_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    render_cloud_vertical(c, span, alternate, (seed % 97) as f32 * 0.41, SNOW_CLOUD_PALETTE);
}

/// A screen-space region contributing to the unified Snow cloud-bed signed distance field.
#[derive(Clone, Copy, Debug)]
pub struct SnowCloudRegion {
    pub rect: crate::win32::RECT,
    pub core_left: f32,
    pub core_right: f32,
    pub core_top: f32,
    pub core_bottom: f32,
}

impl SnowCloudRegion {
    pub fn monitor_side(rect: crate::win32::RECT, work: crate::win32::RECT, right: bool) -> Self {
        let (core_left, core_right) = if right {
            (work.right as f32 - 4.0, work.right as f32 + 100.0)
        } else {
            (work.left as f32 - 100.0, work.left as f32 + 4.0)
        };
        Self {
            rect,
            core_left,
            core_right,
            core_top: work.top as f32 - 100.0,
            core_bottom: work.bottom as f32 + 100.0,
        }
    }

    pub fn from_strip(rect: crate::win32::RECT, work: crate::win32::RECT) -> Self {
        let bleed = crate::edge::CLOUD_BLEED as f32;
        let inset_x = bleed.min(rect.width() as f32 * 0.50);
        let inset_y = bleed.min(rect.height() as f32 * 0.50);
        let core_left = if rect.left <= work.left {
            work.left as f32 - 100.0
        } else {
            rect.left as f32 + inset_x
        };
        let core_right = if rect.right >= work.right {
            work.right as f32 + 100.0
        } else {
            rect.right as f32 - inset_x
        };
        let core_top = if rect.top <= work.top {
            work.top as f32 - 100.0
        } else {
            rect.top as f32 + inset_y
        };
        let core_bottom = if rect.bottom >= work.bottom - 14 {
            rect.bottom as f32 + 100.0
        } else {
            rect.bottom as f32 - inset_y
        };
        Self { rect, core_left, core_right, core_top, core_bottom }
    }
}

#[inline]
fn box_sdf(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = ((x1 - x0) * 0.5).max(0.0);
    let hy = ((y1 - y0) * 0.5).max(0.0);
    let dx = (x - cx).abs() - hx;
    let dy = (y - cy).abs() - hy;
    let outside = dx.max(0.0).hypot(dy.max(0.0));
    let inside = dx.max(dy).min(0.0);
    outside + inside
}

#[inline]
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

/// Smooth 2D billowing cloud puff field in [0.0, 1.0], evaluated in global screen coordinates
/// so adjacent or meeting snow strips match seamlessly with zero seams.
#[inline]
fn cloud_puff_2d(x: f32, y: f32) -> f32 {
    let u = x * 0.031 + y * 0.013;
    let v = y * 0.031 - x * 0.013;
    let d1 = u.sin().abs().powf(0.55) * 0.52 + v.sin().abs().powf(0.55) * 0.48;
    let d2 = ((x * 0.053 + y * 0.041 + 1.3).sin().abs().powf(0.58)
        + (x * 0.041 - y * 0.053 + 2.7).sin().abs().powf(0.58)) * 0.5;
    let d3 = (x * 0.087 + y * 0.067 + 0.9).sin().abs().powf(0.62);
    (d1 * 0.54 + d2 * 0.32 + d3 * 0.14).clamp(0.0, 1.0)
}

#[inline]
fn cell_hash(ix: i32, iy: i32, seed: u32) -> u32 {
    let mut h = (ix as u32).wrapping_mul(374761393)
        ^ (iy as u32).wrapping_mul(668265263)
        ^ seed.wrapping_mul(1442695041);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

/// Evaluates overlapping spherical snow clumps on a jittered grid in global screen space.
/// Returns `(height, lit)` where `height` in [0, 1] is the tallest snow-mound dome and
/// `lit` in [-1, 1] is top-left directional shading across that clump.
#[inline]
fn snow_clump_layer(gx: f32, gy: f32, cell: f32, seed: u32) -> (f32, f32) {
    let fx = gx / cell;
    let fy = gy / cell;
    let bx = fx.floor() as i32;
    let by = fy.floor() as i32;
    let mut best_h = 0.0f32;
    let mut best_lit = 0.0f32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let cx_i = bx + dx;
            let cy_i = by + dy;
            let h = cell_hash(cx_i, cy_i, seed);
            let jx = ((h & 255) as f32) * (1.0 / 255.0);
            let jy = (((h >> 8) & 255) as f32) * (1.0 / 255.0);
            let rad = 0.68 + (((h >> 16) & 255) as f32) * (0.28 / 255.0);
            let cx = cx_i as f32 + 0.15 + jx * 0.70;
            let cy = cy_i as f32 + 0.15 + jy * 0.70;
            let vx = fx - cx;
            let vy = fy - cy;
            let d2 = (vx * vx + vy * vy) / (rad * rad);
            if d2 < 1.0 {
                let dome = (1.0 - d2).sqrt();
                if dome > best_h {
                    best_h = dome;
                    best_lit = ((-vx * 0.65 - vy * 0.76) / rad).clamp(-1.0, 1.0);
                }
            }
        }
    }
    (best_h, best_lit)
}

#[inline]
fn paint_cloud_pixel_global(c: &mut Canvas, px: i32, py: i32, gx: f32, gy: f32, d: f32, pal: CloudBedPalette) {
    if d < -2.0 {
        return;
    }
    if d < 0.0 {
        let s = ((d + 2.0) / 2.0).clamp(0.0, 1.0);
        let [r, g, b] = pal.outer_shadow;
        c.blend_pixel(px, py, r, g, b, s * s * 0.18);
        return;
    }
    let alpha = (d * 1.2 + 0.35).clamp(0.0, 1.0);
    let rim_t = smoothstep(0.0, 2.8, d);
    let core_t = smoothstep(1.2, 5.5, d);

    // Tactile multi-scale snow clumps (macro snowdrifts + smaller packed puffs) in global space.
    let (h1, l1) = snow_clump_layer(gx, gy, 14.5, 17);
    let (h2, l2) = snow_clump_layer(gx, gy, 8.2, 53);
    let mound = (h1 * 0.72 + h2 * 0.28).clamp(0.0, 1.0);
    let lit = (l1 * 0.72 + l2 * 0.28).clamp(-1.0, 1.0);

    // Subtle frosty crystal grain so the snow reads as powdery rather than plastic.
    let g_hash = cell_hash(gx.floor() as i32, gy.floor() as i32, 99);
    let grain = ((g_hash & 255) as f32) * (1.0 / 255.0) - 0.5;

    let mut col = lerp_rgb(pal.rim, pal.mid, rim_t);
    let tone = (mound * 0.85 + lit * 0.34 + grain * 0.09).clamp(0.0, 1.0);
    let clump_col = if tone < 0.42 {
        lerp_rgb(pal.rim, pal.mid, tone / 0.42)
    } else if tone < 0.76 {
        lerp_rgb(pal.mid, pal.core, (tone - 0.42) / 0.34)
    } else {
        lerp_rgb(pal.core, pal.highlight, (tone - 0.76) / 0.24)
    };
    col = lerp_rgb(col, clump_col, 0.35 + 0.65 * core_t);

    // Rare delicate frost sparkle on sun-facing snow crests.
    if core_t > 0.4 && mound > 0.78 && lit > 0.25 && (g_hash & 127) == 0 {
        col = lerp_rgb(col, [236, 244, 252], 0.65);
    }

    c.blend_pixel(px, py, col[0], col[1], col[2], alpha);
}

/// Renders one strip of a monitor's unified Snow cloud-bed.
/// Every screen pixel is owned by the first strip in `regions` whose `rect` contains it
/// (eliminating overlapping layered-window borders), while the cloud silhouette and shading
/// are evaluated from the smooth union (`smin`) of all nearby `regions` in global screen space.
/// Returns any animated Christmas-tree fairy lights drawn on this strip.
pub fn render_snow_cloud_strip(
    buf: &mut [u8],
    regions: &[SnowCloudRegion],
    index: usize,
    side: Option<bool>,
) -> Vec<SnowLight> {
    let mut lights = Vec::new();
    let target = regions[index];
    let w = target.rect.width();
    let h = target.rect.height();
    if w <= 0 || h <= 0 {
        return lights;
    }
    let mut c = Canvas::new(buf, w, h, false);

    // Pre-filter earlier strip rects that overlap `target.rect` (for disjoint pixel ownership).
    let earlier: Vec<crate::win32::RECT> = regions[..index]
        .iter()
        .map(|r| r.rect)
        .filter(|r| {
            r.left < target.rect.right
                && r.right > target.rect.left
                && r.top < target.rect.bottom
                && r.bottom > target.rect.top
        })
        .collect();

    // Pre-filter regions whose expanded SDF influence reaches `target.rect`.
    const PAD: f32 = 18.0;
    let nearby: Vec<SnowCloudRegion> = regions
        .iter()
        .copied()
        .filter(|r| {
            r.core_left - PAD < target.rect.right as f32
                && r.core_right + PAD > target.rect.left as f32
                && r.core_top - PAD < target.rect.bottom as f32
                && r.core_bottom + PAD > target.rect.top as f32
        })
        .collect();

    if nearby.is_empty() {
        return lights;
    }

    for py in 0..h {
        let gy_i = target.rect.top + py;
        let gy = gy_i as f32 + 0.5;
        for px in 0..w {
            let gx_i = target.rect.left + px;
            if earlier.iter().any(|r| {
                gx_i >= r.left && gx_i < r.right && gy_i >= r.top && gy_i < r.bottom
            }) {
                continue;
            }
            let gx = gx_i as f32 + 0.5;
            let mut sdf = f32::INFINITY;
            for r in &nearby {
                let d_box = box_sdf(gx, gy, r.core_left, r.core_top, r.core_right, r.core_bottom);
                sdf = if sdf.is_infinite() { d_box } else { smin(sdf, d_box, 4.0) };
            }
            if sdf > 5.4 {
                continue;
            }
            let d = if sdf <= -8.0 {
                10.0
            } else {
                let (h_edge, _) = snow_clump_layer(gx, gy, 14.5, 17);
                let puff = 0.5 + (cloud_puff_2d(gx, gy) * 0.45 + h_edge * 0.55) * 2.5;
                puff - sdf
            };
            paint_cloud_pixel_global(&mut c, px, py, gx, gy, d, SNOW_CLOUD_PALETTE);
        }
    }

    // Add a few cozy Christmas trees perched on snow ledges along the left & right monitor edges.
    if let Some(right) = side {
        if w >= 32 && h >= 260 {
            let cx = if right { w as f32 - 14.5 } else { 14.5 };
            let fracs: &[f32] = if h >= 720 { &[0.24, 0.58, 0.84] } else { &[0.32, 0.72] };
            for (i, &frac) in fracs.iter().enumerate() {
                let base_y = (h as f32 * frac).clamp(48.0, h as f32 - 54.0);
                // Cozy snow ledge rooting the tree to the monitor snow bank
                let ledge_x = if right { w as f32 - 11.0 } else { 11.0 };
                c.fill_ellipse_rot(ledge_x, base_y + 1.5, 13.0, 4.4, 0.0, SNOW_CLOUD_PALETTE.rim, 0.92);
                c.fill_ellipse_rot(ledge_x, base_y + 0.4, 12.0, 3.3, 0.0, SNOW_CLOUD_PALETTE.core, 0.98);
                c.fill_ellipse_rot(ledge_x, base_y - 0.5, 9.5, 2.0, 0.0, SNOW_CLOUD_PALETTE.highlight, 0.95);
                let scale = 0.88 + (i % 2) as f32 * 0.12;
                let seed = 700 + (right as u32) * 137 + i as u32 * 29;
                draw_christmas_tree(&mut c, cx, base_y, scale, seed, &mut lights);
            }
        }
    }

    lights
}

fn space_sparkle(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32, time: f32, idx: usize) {
    if alpha <= 0.01 { return; }
    let twinkle = (0.55 + 0.45 * (time * 4.5 + idx as f32 * 1.9).sin()).clamp(0.2, 1.0);
    let a = alpha * twinkle;
    match idx % 5 {
        // Mini shooting star streaking diagonally across the cosmos
        0 => {
            let tail = 5.5 + r * 1.8;
            c.fill_capsule(x, y, x - tail, y + tail * 0.45, 0.55, [142, 224, 255], 0.48 * a);
            c.fill_circle(x, y, r * 1.45, [134, 222, 255], 0.28 * a);
            c.fill_circle(x, y, (r * 0.72).max(0.6), [255, 255, 255], 0.96 * a);
        }
        // 4-point twinkling golden or cyan star
        1 | 2 => {
            let (halo, core) = if idx % 2 == 0 {
                ([255, 218, 108], [255, 252, 232])
            } else {
                ([114, 226, 255], [242, 252, 255])
            };
            let arm = (r * 1.65).max(1.8);
            c.fill_circle(x, y, arm * 0.9, halo, 0.22 * a);
            c.fill_capsule(x - arm, y, x + arm, y, 0.42, halo, 0.85 * a);
            c.fill_capsule(x, y - arm, x, y + arm, 0.42, halo, 0.85 * a);
            c.fill_circle(x, y, (r * 0.55).max(0.55), core, 0.98 * a);
        }
        // Soft nebula stardust mote (violet / pastel pink)
        _ => {
            let (halo, core) = if idx % 3 == 0 {
                ([192, 118, 255], [246, 228, 255])
            } else {
                ([255, 146, 212], [255, 236, 248])
            };
            c.fill_circle(x, y, r * 1.8, halo, 0.24 * a);
            c.fill_circle(x, y, (r * 0.72).max(0.5), core, 0.90 * a);
        }
    }
}

fn draw_space_star4(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: [u8; 3], alpha: f32) {
    c.fill_circle(cx, cy, r * 1.15, col, 0.22 * alpha);
    c.fill_capsule(cx - r, cy, cx + r, cy, (r * 0.22).max(0.42), col, 0.92 * alpha);
    c.fill_capsule(cx, cy - r, cx, cy + r, (r * 0.22).max(0.42), col, 0.92 * alpha);
    c.fill_circle(cx, cy, (r * 0.36).max(0.55), [255, 255, 255], alpha);
}

const SPACE_PLANET_KINDS: usize = 12;

fn shuffled_planet_kinds(rand: &mut impl FnMut() -> f32) -> [usize; SPACE_PLANET_KINDS] {
    let mut order = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    for i in (1..SPACE_PLANET_KINDS).rev() {
        let j = (rand() * (i + 1) as f32) as usize % (i + 1);
        order.swap(i, j);
    }
    order
}

fn draw_space_planet(c: &mut Canvas, cx: f32, cy: f32, r: f32, kind: usize) {
    let ink = [16, 18, 36];
    match kind % SPACE_PLANET_KINDS {
        // 0: Saturn — golden gas giant with wide tilted ring
        0 => {
            let tilt = -0.34;
            c.fill_ellipse_rot(cx, cy, r * 1.98, r * 0.50, tilt, [218, 184, 112], 0.84);
            c.fill_ellipse_rot(cx, cy, r * 1.56, r * 0.34, tilt, [154, 122, 74], 0.74);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [214, 174, 108], 1.0);
            c.fill_circle(cx - r * 0.22, cy - r * 0.22, r * 0.78, [242, 214, 154], 0.88);
            c.fill_ellipse_rot(cx, cy - r * 0.12, r * 0.92, r * 0.20, tilt, [196, 146, 86], 0.65);
            let (st, ct) = tilt.sin_cos();
            c.fill_capsule(
                cx - r * 1.84 * ct,
                cy - r * 1.84 * st + r * 0.22,
                cx + r * 1.84 * ct,
                cy + r * 1.84 * st + r * 0.22,
                (r * 0.15).max(0.8),
                [248, 224, 158],
                0.92,
            );
        }
        // 1: Earth — blue ocean, green continents, white cloud swirl & atmosphere glow
        1 => {
            c.fill_circle(cx, cy, r + 1.8, [72, 168, 255], 0.24);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [38, 124, 218], 1.0);
            c.fill_circle(cx - r * 0.2, cy - r * 0.2, r * 0.76, [66, 164, 246], 0.85);
            c.fill_ellipse_rot(cx - r * 0.28, cy - r * 0.18, r * 0.42, r * 0.28, 0.4, [78, 188, 104], 0.95);
            c.fill_ellipse_rot(cx + r * 0.30, cy + r * 0.22, r * 0.36, r * 0.26, -0.3, [92, 202, 114], 0.92);
            c.fill_capsule(cx - r * 0.45, cy + r * 0.35, cx + r * 0.18, cy + r * 0.30, (r * 0.14).max(0.7), [244, 250, 255], 0.82);
        }
        // 2: Mars — rusty red planet with craters and tiny white ice cap
        2 => {
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [196, 78, 54], 1.0);
            c.fill_circle(cx - r * 0.22, cy - r * 0.22, r * 0.76, [232, 116, 78], 0.88);
            c.fill_ellipse_rot(cx, cy - r * 0.72, r * 0.44, r * 0.18, 0.0, [242, 246, 252], 0.86);
            c.fill_circle(cx + r * 0.24, cy + r * 0.18, r * 0.24, [152, 54, 38], 0.78);
            c.fill_circle(cx - r * 0.28, cy + r * 0.26, r * 0.16, [152, 54, 38], 0.72);
        }
        // 3: Jupiter — banded gas giant with Great Red Spot
        3 => {
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [218, 166, 118], 1.0);
            c.fill_ellipse_rot(cx, cy - r * 0.34, r * 0.88, r * 0.18, 0.08, [186, 114, 74], 0.84);
            c.fill_ellipse_rot(cx, cy + r * 0.04, r * 0.94, r * 0.20, 0.08, [242, 214, 178], 0.84);
            c.fill_ellipse_rot(cx, cy + r * 0.42, r * 0.82, r * 0.16, 0.08, [174, 102, 66], 0.80);
            c.fill_ellipse_rot(cx + r * 0.26, cy + r * 0.18, r * 0.26, r * 0.16, 0.08, [218, 84, 58], 0.94);
        }
        // 4: Neptune — deep cobalt-blue ice giant with high-altitude methane clouds
        4 => {
            c.fill_circle(cx, cy, r + 1.6, [66, 134, 255], 0.24);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [38, 82, 198], 1.0);
            c.fill_circle(cx - r * 0.2, cy - r * 0.22, r * 0.76, [62, 122, 238], 0.88);
            c.fill_capsule(cx - r * 0.52, cy - r * 0.14, cx + r * 0.42, cy - r * 0.24, (r * 0.12).max(0.6), [168, 216, 255], 0.78);
            c.fill_ellipse_rot(cx + r * 0.2, cy + r * 0.26, r * 0.28, r * 0.15, -0.1, [24, 52, 148], 0.82);
        }
        // 5: Uranus — pale cyan ice giant with steep tilted slim ring
        5 => {
            c.fill_circle(cx, cy, r + 1.5, [118, 238, 248], 0.22);
            c.fill_ellipse_rot(cx, cy, r * 1.74, r * 0.32, 1.18, [174, 246, 255], 0.68);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [104, 212, 224], 1.0);
            c.fill_circle(cx - r * 0.24, cy - r * 0.24, r * 0.74, [172, 246, 252], 0.88);
        }
        // 6: Venus — golden-amber sulfuric cloud swirls
        6 => {
            c.fill_circle(cx, cy, r + 1.6, [255, 206, 108], 0.24);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [232, 168, 64], 1.0);
            c.fill_circle(cx - r * 0.22, cy - r * 0.22, r * 0.76, [252, 208, 108], 0.88);
            c.fill_ellipse_rot(cx, cy - r * 0.18, r * 0.82, r * 0.16, -0.22, [255, 236, 172], 0.72);
            c.fill_ellipse_rot(cx, cy + r * 0.24, r * 0.76, r * 0.15, -0.22, [202, 128, 42], 0.68);
        }
        // 7: Mercury — silver-slate rocky planet peppered with craters
        7 => {
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [142, 148, 162], 1.0);
            c.fill_circle(cx - r * 0.22, cy - r * 0.22, r * 0.76, [186, 192, 206], 0.88);
            c.fill_circle(cx + r * 0.26, cy - r * 0.16, r * 0.22, [104, 110, 124], 0.78);
            c.fill_circle(cx - r * 0.22, cy + r * 0.28, r * 0.26, [104, 110, 124], 0.75);
            c.fill_circle(cx + r * 0.12, cy + r * 0.34, r * 0.14, [112, 118, 132], 0.72);
        }
        // 8: Crescent Moon — warm glowing golden moon
        8 => {
            c.fill_circle(cx, cy, r + 1.9, [255, 234, 152], 0.24);
            c.fill_circle(cx, cy, r + 0.8, ink, 0.94);
            c.fill_circle(cx, cy, r, [252, 232, 148], 1.0);
            c.fill_circle(cx - r * 0.15, cy - r * 0.15, r * 0.78, [255, 248, 206], 0.84);
            c.fill_circle(cx + r * 0.42, cy - r * 0.22, r * 0.82, [20, 20, 48], 0.95);
        }
        // 9: Volcanic Exoplanet — obsidian crust with glowing magma cracks!
        9 => {
            c.fill_circle(cx, cy, r + 1.5, [255, 96, 38], 0.24);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.96);
            c.fill_circle(cx, cy, r, [58, 42, 54], 1.0);
            c.fill_circle(cx - r * 0.2, cy - r * 0.2, r * 0.72, [86, 58, 72], 0.82);
            c.fill_capsule(cx - r * 0.55, cy - r * 0.15, cx + r * 0.48, cy + r * 0.24, (r * 0.11).max(0.6), [255, 118, 36], 0.95);
            c.fill_capsule(cx - r * 0.18, cy - r * 0.52, cx + r * 0.12, cy + r * 0.46, (r * 0.09).max(0.5), [255, 206, 68], 0.90);
        }
        // 10: Amethyst Ringed Exoplanet — magenta-violet world with neon cyan ring!
        10 => {
            let tilt = 0.28;
            c.fill_ellipse_rot(cx, cy, r * 1.88, r * 0.44, tilt, [108, 232, 255], 0.72);
            c.fill_circle(cx, cy, r + 0.9, ink, 0.95);
            c.fill_circle(cx, cy, r, [142, 68, 198], 1.0);
            c.fill_circle(cx - r * 0.22, cy - r * 0.22, r * 0.76, [204, 118, 246], 0.88);
            c.fill_ellipse_rot(cx, cy + r * 0.14, r * 0.86, r * 0.16, tilt, [255, 148, 224], 0.68);
            let (st, ct) = tilt.sin_cos();
            c.fill_capsule(
                cx - r * 1.76 * ct,
                cy - r * 1.76 * st + r * 0.18,
                cx + r * 1.76 * ct,
                cy + r * 1.76 * st + r * 0.18,
                (r * 0.13).max(0.7),
                [152, 244, 255],
                0.88,
            );
        }
        // 11: Spiral Galaxy — glowing cosmic whirlpool!
        _ => {
            let tilt = -0.32;
            c.fill_ellipse_rot(cx, cy, r * 1.75, r * 0.78, tilt, [118, 72, 212], 0.34);
            c.fill_ellipse_rot(cx, cy, r * 1.38, r * 0.56, tilt, [132, 196, 255], 0.55);
            c.fill_ellipse_rot(cx, cy, r * 0.96, r * 0.36, tilt, [255, 226, 168], 0.82);
            c.fill_circle(cx, cy, r * 0.42, [255, 252, 236], 0.98);
            draw_space_star4(c, cx - r * 0.95, cy + r * 0.28, (r * 0.26).max(1.5), [168, 232, 255], 0.88);
            draw_space_star4(c, cx + r * 0.95, cy - r * 0.28, (r * 0.26).max(1.5), [255, 188, 242], 0.88);
        }
    }
}

fn space_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    let mut rand = seaweed_rng(16127 + 211 * upright as u32 + span as u32 * 7);
    let h = avail_h as f32;
    let base_y = if upright { h - 1.5 } else { 1.5 };
    let dir = if upright { -1.0 } else { 1.0 };
    let depth = (h - 3.0).clamp(10.0, 44.0);

    // Soft translucent nebula mist drifting along the edge (no hard border line!)
    for x in (0..span).step_by(22) {
        let xf = x as f32;
        let wave = (xf * 0.012).sin() * (depth * 0.16);
        let thick = (depth * 0.36 + wave).clamp(4.0, depth * 0.52);
        let y_neb = base_y + dir * (thick * 0.48);
        let neb_col = match (x / 110) % 3 {
            0 => [64, 34, 122],
            1 => [24, 58, 128],
            _ => [92, 36, 114],
        };
        c.fill_circle(xf, y_neb, thick * 0.95, neb_col, 0.16);
    }

    // Airy starfield & occasional faint constellation links
    let mut last_star: Option<(f32, f32)> = None;
    let mut x = 14.0;
    while x < span as f32 - 12.0 {
        let sy = base_y + dir * (4.0 + rand() * (depth * 0.74));
        let sr = 0.65 + rand() * 1.15;
        let scol = match (rand() * 4.0) as usize {
            0 => [255, 248, 212],
            1 => [176, 232, 255],
            2 => [246, 198, 255],
            _ => [255, 255, 255],
        };
        if sr > 1.48 && depth >= 16.0 {
            draw_space_star4(c, x, sy, sr * 2.2, scol, 0.92);
        } else {
            c.fill_circle(x, sy, sr, scol, 0.88);
        }
        if let Some(prev) = last_star {
            if rand() < 0.22 && (x - prev.0) < 46.0 {
                c.fill_capsule(prev.0, prev.1, x, sy, 0.32, [132, 184, 255], 0.20);
            }
        }
        last_star = Some((x, sy));
        x += 18.0 + rand() * 24.0;
    }

    // Sparse, unique planets (shuffled 12 types, no duplicates on the same strip!)
    let order = shuffled_planet_kinds(&mut rand);
    let mut px = 72.0 + rand() * 68.0;
    let mut slot = 0usize;
    while px < span as f32 - 52.0 && slot < SPACE_PLANET_KINDS {
        let max_r = (depth * 0.35).clamp(4.2, 12.8);
        let r = (max_r * (0.72 + rand() * 0.28)).clamp(4.0, 12.8);
        let py = base_y + dir * (r + 3.5 + rand() * ((depth - r * 2.0 - 5.0).max(1.0)));
        draw_space_planet(c, px, py, r, order[slot]);
        if r >= 7.5 && rand() < 0.45 {
            c.fill_circle(px + r * 1.5, py - r * 0.55, 1.8, [224, 232, 246], 0.90);
        }
        slot += 1;
        px += 220.0 + rand() * 140.0;
    }
}

fn space_side(c: &mut Canvas, height: i32, right: bool) {
    let mut rand = seaweed_rng(16411 + 313 * right as u32);
    // Offset planet pool between left & right screen edges so they don't repeat each other!
    let order = shuffled_planet_kinds(&mut rand);
    let half = SPACE_PLANET_KINDS / 2;
    let pool = if right { &order[half..] } else { &order[..half] };

    // Soft floating nebula clouds along the vertical edge (zero hard rails or platforms!)
    for y in (0..height).step_by(28) {
        let yf = y as f32;
        let neb_col = if (y / 110) % 2 == 0 { [58, 34, 118] } else { [24, 58, 124] };
        c.fill_circle(12.0 + (yf * 0.02).sin() * 4.0, yf, 14.0, neb_col, 0.14);
    }

    // Scattered stars along the side cosmos
    let mut y = 22.0;
    let mut s_idx = 0usize;
    while y < height as f32 - 20.0 {
        let sx = 6.0 + rand() * 24.0;
        let scol = match s_idx % 3 {
            0 => [255, 242, 178],
            1 => [156, 232, 255],
            _ => [236, 186, 255],
        };
        if s_idx % 3 == 0 {
            draw_space_star4(c, sx, y, 2.2 + rand() * 1.6, scol, 0.92);
        } else {
            c.fill_circle(sx, y, 0.8 + rand() * 1.1, scol, 0.88);
        }
        s_idx += 1;
        y += 28.0 + rand() * 26.0;
    }

    // Just 2-3 spaced-out unique planets floating freely along the side edge
    let mut py = 95.0 + rand() * 75.0;
    let mut slot = 0usize;
    while py < height as f32 - 70.0 && slot < pool.len() {
        let r = 6.2 + rand() * 4.8;
        let px = (12.0 + rand() * 14.0).clamp(r + 2.0, WIDTH as f32 - r - 6.0);
        draw_space_planet(c, px, py, r, pool[slot]);
        slot += 1;
        py += 250.0 + rand() * 120.0;
    }
}

fn space_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    let mut rand = seaweed_rng(seed);
    let cw = c.w as f32;
    let cx = if alternate { cw * 0.5 } else { (cw * 0.45).clamp(4.0, 12.0) };

    // Airy stardust & twinkling stars between windows (no rigid vertical rail!)
    let mut y = 24.0;
    let mut idx = 0usize;
    while y < span as f32 - 20.0 {
        let dir = if !alternate || idx % 2 == 0 { 1.0 } else { -1.0 };
        let offset = if cw >= 16.0 { dir * (2.0 + rand() * ((cw * 0.26).min(7.0))) } else { 0.0 };
        let sx = (cx + offset).clamp(3.0, (cw - 3.0).max(3.0));
        let scol = match idx % 3 {
            0 => [255, 242, 178],
            1 => [138, 232, 255],
            _ => [226, 178, 255],
        };
        if idx % 3 == 0 {
            draw_space_star4(c, sx, y, 2.0 + rand() * 1.3, scol, 0.90);
        } else {
            c.fill_circle(sx, y, 0.8 + rand() * 0.9, scol, 0.86);
        }
        idx += 1;
        y += 32.0 + rand() * 28.0;
    }

    // At most 1-2 small unique planets if the seam is wide enough
    if cw >= 18.0 {
        let order = shuffled_planet_kinds(&mut rand);
        let mut py = 110.0 + rand() * 90.0;
        let mut slot = 0usize;
        while py < span as f32 - 80.0 && slot < 3 {
            let r = ((cw * 0.26).min(6.4)).max(3.8);
            draw_space_planet(c, cx.clamp(r + 1.5, (cw - r - 1.5).max(r + 1.5)), py, r, order[slot]);
            slot += 1;
            py += 290.0 + rand() * 130.0;
        }
    }
}

fn cyberpunk_spark(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32, kind: usize) {
    if alpha <= 0.01 { return; }
    let (halo, core) = match kind {
        0 => ([0, 234, 255], [220, 254, 255]),   // neon cyan
        1 => ([255, 42, 168], [255, 218, 242]),  // hot magenta
        _ => ([168, 78, 255], [238, 222, 255]),  // electric violet
    };
    c.fill_circle(x, y, r * 1.9, halo, 0.25 * alpha);
    c.fill_circle(x, y, (r * 0.78).max(0.55), core, 0.92 * alpha);
}

fn meadow_pollen(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32) {
    if alpha <= 0.01 { return; }
    c.fill_circle(x, y, r * 1.45, [255, 244, 176], 0.28 * alpha);
    c.fill_circle(x, y, (r * 0.72).max(0.5), [255, 252, 232], 0.86 * alpha);
}

fn meadow_ambient(c: &mut Canvas, x: f32, y: f32, r: f32, alpha: f32, time: f32, idx: usize) {
    if alpha <= 0.01 { return; }
    match idx % 5 {
        // Tiny fluttering pastel butterfly
        0 => {
            let flap = ((time * 16.0 + idx as f32 * 1.7).sin().abs() * 0.7 + 0.3).clamp(0.3, 1.0);
            let wing = match (idx / 5) % 3 {
                0 => [255, 214, 72],  // sunny yellow
                1 => [138, 212, 255], // sky blue
                _ => [255, 162, 198], // blossom pink
            };
            let span = (2.1 + r * 0.55) * flap;
            c.fill_ellipse_rot(x - span * 0.65, y - 0.5, span, 1.35, -0.35, wing, 0.92 * alpha);
            c.fill_ellipse_rot(x + span * 0.65, y - 0.5, span, 1.35, 0.35, wing, 0.92 * alpha);
            c.fill_capsule(x, y - 1.0, x, y + 1.1, 0.45, [48, 38, 34], 0.9 * alpha);
        }
        // Floating white dandelion seed puff
        1 => {
            c.fill_capsule(x, y, x, y + 2.4, 0.32, [214, 206, 174], 0.78 * alpha);
            for k in -1..=1 {
                let dx = k as f32 * 1.35;
                c.fill_capsule(x, y, x + dx, y - 1.4, 0.32, [252, 252, 246], 0.88 * alpha);
            }
            c.fill_circle(x, y - 1.0, 1.1, [255, 255, 250], 0.52 * alpha);
        }
        // Warm sunlit pollen mote
        _ => meadow_pollen(c, x, y, r, alpha),
    }
}

fn draw_tombstone(
    c: &mut Canvas,
    cx: f32,
    base_y: f32,
    w: f32,
    h: f32,
    tilt: f32,
    kind: usize,
    rand: &mut impl FnMut() -> f32,
) {
    let ink = [30, 32, 42];
    let stone_dark = [76, 82, 96];
    let stone = [116, 122, 136];
    let stone_hi = [164, 170, 184];
    let (sin_t, cos_t) = tilt.sin_cos();
    let pt = |lx: f32, ly: f32| (cx + lx * cos_t - ly * sin_t, base_y + lx * sin_t + ly * cos_t);

    if kind == 1 {
        // Stone cemetery cross
        let stem_w = (w * 0.24).clamp(1.6, 3.6);
        let arm_y = -h * 0.66;
        let arm_w = w * 0.56;
        // Stepped plinth
        let p0 = pt(-w * 0.45, -1.5);
        let p1 = pt(w * 0.45, -1.5);
        c.fill_capsule(p0.0, p0.1, p1.0, p1.1, 2.8, ink, 1.0);
        c.fill_capsule(p0.0, p0.1, p1.0, p1.1, 1.8, stone_dark, 1.0);
        // Vertical post
        let v0 = pt(0.0, -2.0);
        let v1 = pt(0.0, -h);
        c.fill_capsule(v0.0, v0.1, v1.0, v1.1, stem_w + 1.1, ink, 1.0);
        c.fill_capsule(v0.0, v0.1, v1.0, v1.1, stem_w, stone, 1.0);
        let vl0 = pt(-stem_w * 0.35, -2.5);
        let vl1 = pt(-stem_w * 0.35, -h + 1.0);
        c.fill_capsule(vl0.0, vl0.1, vl1.0, vl1.1, stem_w * 0.38, stone_hi, 0.75);
        // Crossbar
        let a0 = pt(-arm_w, arm_y);
        let a1 = pt(arm_w, arm_y);
        c.fill_capsule(a0.0, a0.1, a1.0, a1.1, stem_w + 1.0, ink, 1.0);
        c.fill_capsule(a0.0, a0.1, a1.0, a1.1, stem_w * 0.95, stone, 1.0);
        let al0 = pt(-arm_w + 0.8, arm_y - stem_w * 0.35);
        let al1 = pt(arm_w - 0.8, arm_y - stem_w * 0.35);
        c.fill_capsule(al0.0, al0.1, al1.0, al1.1, stem_w * 0.34, stone_hi, 0.75);
    } else {
        // Arched or Gothic slab tombstone built from layered vertical capsules + rounded arch top
        let half_w = w * 0.5;
        let arch_y = -h + half_w * if kind == 2 { 1.15 } else { 0.85 };
        // Outline slab
        let steps = ((h * 0.65).round() as i32).max(4);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let ly = -1.5 + t * (arch_y + 1.5);
            let taper = if kind == 2 { 1.0 - 0.14 * t } else { 1.0 - 0.06 * t };
            let a = pt(-half_w * taper, ly);
            let b = pt(half_w * taper, ly);
            c.fill_capsule(a.0, a.1, b.0, b.1, 2.2, ink, 1.0);
        }
        let top_c = pt(0.0, arch_y);
        c.fill_ellipse_rot(top_c.0, top_c.1, half_w + 1.5, half_w * if kind == 2 { 1.15 } else { 0.85 } + 1.4, tilt, ink, 1.0);

        // Inner weathered stone body
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let ly = -1.8 + t * (arch_y + 1.8);
            let taper = if kind == 2 { 1.0 - 0.14 * t } else { 1.0 - 0.06 * t };
            let hw = (half_w * taper - 1.1).max(1.5);
            let a = pt(-hw, ly);
            let b = pt(hw, ly);
            c.fill_capsule(a.0, a.1, b.0, b.1, 1.6, stone, 1.0);
            let sh = pt(hw * 0.55, ly);
            c.fill_capsule(sh.0, sh.1, b.0, b.1, 1.4, stone_dark, 0.65);
        }
        c.fill_ellipse_rot(top_c.0, top_c.1, (half_w - 0.6).max(1.5), (half_w * if kind == 2 { 1.12 } else { 0.82 } - 0.5).max(1.5), tilt, stone, 1.0);
        // Bevel highlight on left rim
        let hl0 = pt(-half_w + 1.7, -2.5);
        let hl1 = pt(-half_w + 1.9, arch_y);
        c.fill_capsule(hl0.0, hl0.1, hl1.0, hl1.1, 0.85, stone_hi, 0.78);

        // Engraved cross or epitaph lines
        if h >= 13.0 {
            let e_y = -h * 0.56;
            let cs = (h / 24.0).clamp(0.65, 1.0);
            if rand() < 0.55 {
                let cv0 = pt(0.0, e_y - 3.2 * cs);
                let cv1 = pt(0.0, e_y + 3.2 * cs);
                let ch0 = pt(-2.1 * cs, e_y - 0.9 * cs);
                let ch1 = pt(2.1 * cs, e_y - 0.9 * cs);
                c.fill_capsule(cv0.0, cv0.1, cv1.0, cv1.1, 0.55, ink, 0.62);
                c.fill_capsule(ch0.0, ch0.1, ch1.0, ch1.1, 0.55, ink, 0.62);
            } else {
                for line_i in 0..2 {
                    let ly = e_y + line_i as f32 * 2.8 * cs;
                    let lw = half_w * (0.46 - line_i as f32 * 0.12);
                    let a = pt(-lw, ly);
                    let b = pt(lw, ly);
                    c.fill_capsule(a.0, a.1, b.0, b.1, 0.5, ink, 0.55);
                }
            }
            // Small crack
            if rand() < 0.45 {
                let k0 = pt(half_w * 0.5, -h * 0.42);
                let k1 = pt(half_w * 0.15, -h * 0.34);
                c.fill_capsule(k0.0, k0.1, k1.0, k1.1, 0.45, ink, 0.7);
            }
        }
        // Subtle moss patch on some tombstones
        if rand() < 0.52 {
            let side = if rand() < 0.5 { -1.0 } else { 1.0 };
            let mp = pt(side * half_w * 0.55, -h * (0.25 + rand() * 0.45));
            c.fill_ellipse_rot(mp.0, mp.1, 2.8, 1.6, tilt + 0.3, [44, 86, 52], 0.88);
            c.fill_ellipse_rot(mp.0 - 0.5, mp.1 - 0.4, 1.6, 1.0, tilt + 0.2, [84, 138, 72], 0.82);
        }
    }

    // Small dark soil mound + grass wisps at the base of the tombstone
    c.fill_ellipse_rot(cx, base_y + 0.5, w * 0.72, 2.8, 0.0, [34, 38, 46], 0.96);
    c.fill_ellipse_rot(cx - 1.5, base_y - 0.5, w * 0.48, 1.8, 0.0, [52, 74, 56], 0.80);
    for g in 0..3 {
        let gx = cx + (g as f32 - 1.0) * w * 0.42 + (rand() - 0.5) * 3.0;
        let gh = 4.0 + rand() * 4.5;
        c.fill_capsule(gx, base_y, gx + (rand() - 0.5) * 4.0, base_y - gh, 0.65, [56, 94, 58], 0.88);
    }
}

fn draw_iron_fence(c: &mut Canvas, x0: f32, x1: f32, base_y: f32, h: f32) {
    let iron = [28, 30, 38];
    let hi = [82, 88, 104];
    // Two horizontal rails
    for rail in [0.28, 0.72] {
        let ry = base_y - h * rail;
        c.fill_capsule(x0, ry, x1, ry, 1.15, iron, 0.95);
        c.fill_capsule(x0, ry - 0.35, x1, ry - 0.35, 0.45, hi, 0.65);
    }
    let step = 8.5;
    let mut x = x0 + 2.0;
    while x <= x1 - 1.0 {
        c.fill_capsule(x, base_y, x, base_y - h, 1.15, iron, 0.98);
        c.fill_capsule(x - 0.35, base_y - 1.0, x - 0.35, base_y - h + 1.0, 0.4, hi, 0.65);
        // Spear tip
        c.fill_triangle((x, base_y - h - 4.2), (x - 2.1, base_y - h + 0.5), (x + 2.1, base_y - h + 0.5), iron, 0.98);
        x += step;
    }
}

fn graveyard_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    let mut rand = seaweed_rng(9173 + 577 * upright as u32 + span as u32 * 13);
    if !upright {
        // Flush top of a window: wrought-iron cemetery rail + hanging dead vines (never upside-down tombstones).
        let mut cursor = (24.0 + rand() * 46.0).min(span as f32 * 0.45);
        while cursor < span as f32 - 28.0 {
            let seg = 34.0 + rand() * 68.0;
            let end = (cursor + seg).min(span as f32 - 14.0);
            let iron = [30, 32, 42];
            let hi = [86, 92, 108];
            let rail_y = 5.0 + rand() * 4.0;
            c.fill_capsule(cursor, rail_y, end, rail_y, 1.2, iron, 0.92);
            c.fill_capsule(cursor, rail_y - 0.35, end, rail_y - 0.35, 0.45, hi, 0.6);
            let mut x = cursor + 4.0;
            while x < end - 3.0 {
                let drop = 9.0 + rand() * 8.0;
                c.fill_capsule(x, 0.0, x, drop, 1.05, iron, 0.92);
                c.fill_triangle((x, drop + 3.2), (x - 1.8, drop - 0.4), (x + 1.8, drop - 0.4), iron, 0.92);
                if rand() < 0.28 {
                    // Little hanging dead vine wisp
                    let vx = x + (rand() - 0.5) * 6.0;
                    c.fill_capsule(x, rail_y, vx, drop + 5.0 + rand() * 6.0, 0.65, [54, 72, 56], 0.78);
                }
                x += 10.0 + rand() * 4.0;
            }
            cursor = end + 62.0 + rand() * 130.0;
        }
        return;
    }

    let fit = ((avail_h - 4) as f32 / 50.0).clamp(0.26, 1.0);
    let base_y = (avail_h - 2) as f32;
    let mut cursor = (26.0 + rand() * 44.0).min(span as f32 * 0.45);
    while cursor < span as f32 - 26.0 {
        let patch = if rand() < 0.34 { 1 } else if rand() < 0.78 { 2 } else { 3 };
        let mut x = cursor;
        // Occasional short wrought-iron fence behind/beside a cluster
        if rand() < 0.55 && avail_h >= 20 {
            let fw = (18.0 + rand() * 28.0) * fit.max(0.55);
            let fh = (10.0 + rand() * 7.5) * fit;
            draw_iron_fence(c, (x - 8.0).max(4.0), (x + fw).min(span as f32 - 6.0), base_y, fh);
        }
        for k in 0..patch {
            if x >= span as f32 - 20.0 { break; }
            let scale = fit * if k == 0 { 0.78 + rand() * 0.24 } else { 0.52 + rand() * 0.30 };
            let h = (scale * (16.5 + rand() * 11.0)).clamp(7.5, (avail_h - 5).max(8) as f32);
            let w = (scale * (9.5 + rand() * 6.5)).clamp(5.5, 16.5);
            let tilt = (rand() - 0.5) * 0.24;
            let kind = (rand() * 3.0) as usize;
            draw_tombstone(c, x, base_y, w, h, tilt, kind, &mut rand);
            x += w * 0.85 + 8.0 + rand() * 16.0;
        }
        cursor = x + 64.0 + rand() * 145.0;
    }
}

fn graveyard_side(c: &mut Canvas, height: i32, right: bool) {
    let mut rand = seaweed_rng(9341 + 211 * right as u32);
    let outline = [28, 26, 34];
    let bark = [74, 68, 72];
    let bark_dark = [50, 46, 52];
    let bark_hi = [118, 112, 118];
    let moss_dark = [44, 72, 48];
    let moss_hi = [78, 112, 68];

    // Small gnarled dead twigs sticking out along the rotting trunk.
    for (i, y) in (24..height - 20).step_by(74).enumerate() {
        let yf = y as f32;
        let x = stem(Style::Graveyard, yf);
        let reach = [16.0, 23.0, 14.0, 20.0][i % 4];
        let bend = (x + reach * 0.58, yf - 5.0 - (i % 3) as f32 * 2.5);
        let tip = (x + reach, yf - 14.0 - (i % 2) as f32 * 5.0);
        let fork = (bend.0 + 6.0, bend.1 + 4.5);
        for (r, col) in [(1.55, outline), (0.95, bark)] {
            line(c, (x, yf), bend, r, col);
            line(c, bend, tip, r * 0.65, col);
            if i % 2 == 0 {
                line(c, bend, fork, r * 0.55, col);
            }
        }
        // Subtle cobweb thread tucked under some dead twigs.
        if i % 3 == 1 {
            c.fill_capsule(x + 2.0, yf + 8.0, bend.0, bend.1 + 1.0, 0.35, [196, 204, 218], 0.30);
        }
    }

    // Main vertical dead rotting tree trunk along stem(Style::Graveyard, y) so skeletons can climb it.
    let radius = 5.4;
    for (offset, width, color) in [(0.0, radius, outline), (0.0, radius - 1.1, bark), (-1.4, 0.85, bark_hi)] {
        let offset = offset * EDGE_STROKE_SCALE;
        let width = width * EDGE_STROKE_SCALE;
        for y in (0..height).step_by(5) {
            let start = y as f32;
            let end = start + 5.0;
            line(c, (stem(Style::Graveyard, start) + offset, start),
                (stem(Style::Graveyard, end) + offset, end), width, color);
        }
    }

    // Rotting bark cracks, dark hollow knots, and sparse dead moss patches.
    for (i, y) in (12..height - 12).step_by(33).enumerate() {
        let yf = y as f32;
        let x = stem(Style::Graveyard, yf);
        line(c, (x + 1.1, yf), (stem(Style::Graveyard, yf + 13.0) + 1.6, yf + 13.0), 0.55, outline);
        if i % 3 == 0 {
            // Hollow rot knot
            c.fill_ellipse_rot(x + 0.4, yf + 4.0, 1.5, 2.7, 0.12, outline, 0.92);
            c.fill_ellipse_rot(x + 0.2, yf + 4.0, 0.85, 1.8, 0.12, bark_dark, 0.85);
        }
        if i % 4 == 2 {
            c.fill_ellipse_rot(x - 1.2, yf + 2.0, 2.2, 1.4, 0.2, moss_dark, 0.82);
            c.fill_ellipse_rot(x - 1.4, yf + 1.5, 1.2, 0.8, 0.2, moss_hi, 0.72);
        }
    }

    // 3 climbable & perchable dead gnarled branches at branch_rows(height).
    for row in branch_rows(height) {
        let y = row as f32;
        let root = (stem(Style::Graveyard, y + 9.0), y + 9.0);
        let bend = (23.0, y + 3.0);
        let tip = (BRANCH_TIP, y + 3.0);
        let offshoot = (44.0, y + 12.5);
        let upper_twig = (39.0, y - 6.5);
        for (r, color) in [(3.2, outline), (2.05, bark)] {
            let r = r * EDGE_STROKE_SCALE;
            line(c, root, bend, r, color);
            line(c, bend, tip, r, color);
            line(c, (35.0, y + 4.0), offshoot, r * 0.62, color);
            line(c, (31.0, y + 2.5), upper_twig, r * 0.48, color);
        }
        let hl_y = y + 3.0 - 2.0 * EDGE_STROKE_SCALE;
        line(c, (24.0, hl_y), (BRANCH_TIP - 2.0, hl_y), 0.70 * EDGE_STROKE_SCALE, bark_hi);
        // Hanging tattered dry moss wisps under the rotting branch.
        for (i, len) in [10, 16, 8].into_iter().enumerate() {
            let mx = 26.0 + 4.2 * i as f32;
            for dy in 3..len {
                let px = mx + (dy as f32 * 0.55 + rand() * 0.2).sin();
                c.fill_circle(px, y + dy as f32, 0.85, if dy % 2 == 0 { moss_dark } else { moss_hi }, 0.78);
            }
        }
    }

    // Dead branch stub at SWING_ANCHOR.
    let (ax, ay) = SWING_ANCHOR;
    let fork = (stem(Style::Graveyard, ay + 11.0), ay + 11.0);
    line(c, fork, (ax, ay), 3.2 * EDGE_STROKE_SCALE, outline);
    line(c, fork, (ax, ay), 1.9 * EDGE_STROKE_SCALE, bark);
    c.fill_circle(ax, ay, 3.2, outline, 1.0);
    c.fill_circle(ax, ay, 2.0, bark_hi, 1.0);
}

pub fn render_seam_junction(
    buf: &mut [u8], width: i32, height: i32, style: Style, [up, down, left, right]: [i32; 4],
) {
    let mut c = Canvas::new(buf, width, height, false);
    let (x, y) = (width / 2, height / 2);
    let (shade, body, accent) = match style {
        Style::Seaweed => ([12, 69, 70], [34, 138, 110], [137, 215, 143]),
        Style::Graveyard => ([28, 26, 34], [74, 68, 72], [142, 133, 139]),
        Style::Meadow => ([48, 85, 38], [101, 160, 60], [188, 221, 91]),
        Style::Cyberpunk => ([18, 20, 32], [48, 56, 78], [0, 232, 255]),
        Style::Farm => ([78, 52, 32], [174, 128, 78], [228, 196, 146]),
        Style::Space => ([26, 23, 64], [77, 58, 141], [255, 229, 151]),
        _ => return,
    };
    // Strip endpoints sit four pixels inside their windows. Keep the opaque
    // center inside the gap, including the extra pixel on odd-sized gaps.
    let extent = |a: i32, b: i32| {
        let near = if a > 0 { a } else { b };
        let far = if b > 0 { b } else { a + 1 };
        ((near - 4).max(1), (far - 4).max(1))
    };
    let (l, r) = extent(left, right);
    let (t, b) = extent(up, down);
    for py in y - t..y + b {
        let f = (py - y + t) as f32 / (t + b) as f32;
        fill_rect(&mut c, x - l, py, x + r, py + 1, lerp_rgb(body, shade, f * 0.72), 1.0);
    }
    let (x, y) = (x as f32, y as f32);
    for (dx, dy) in [(-left, 0), (right, 0), (0, -up), (0, down)] {
        if dx == 0 && dy == 0 { continue; }
        let end = (x + dx as f32, y + dy as f32);
        line(&mut c, (x, y), end, 2.6, shade);
        line(&mut c, (x, y), end, 1.6, if style == Style::Cyberpunk { accent } else { body });
    }
    let size = (l.min(t) as f32).clamp(3.0, 9.0);
    match style {
        Style::Seaweed => seaweed_shell(&mut c, x, y, size / 8.0, -0.3, 0, &mut seaweed_rng(7919)),
        Style::Meadow => meadow_blossom(&mut c, x, y, size / 5.0, 1),
        Style::Space => draw_space_star4(&mut c, x, y, size, accent, 1.0),
        _ => {
            c.fill_circle(x, y, size * 0.72, shade, 1.0);
            c.fill_circle(x, y, size * 0.48, accent, 1.0);
        }
    }
}

fn graveyard_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    let mut rand = seaweed_rng(seed);
    let scale = ((c.w - 2) as f32 / 46.0).clamp(0.28, 1.0);
    let outline = [28, 26, 34];
    let bark = [74, 68, 72];
    let bark_hi = [118, 112, 118];
    let mid = c.w as f32 * 0.5;

    // Slender gnarled rotting branch running vertically down the seam between 2 windows.
    let sway = |t: f32| {
        let fade = ((span as f32 - t) / 18.0).clamp(0.0, 1.0);
        (mid * 0.22).min(4.0) * (t * 0.032).sin() * fade
    };
    if alternate {
        let pt = |t: f32, dx: f32| (mid + sway(t) + dx, t);
        for (r, col) in [(1.75 * (0.65 + 0.35 * scale), outline), (1.05 * (0.65 + 0.35 * scale), bark)] {
            for y in (0..span).step_by(4) {
                let t = y as f32;
                line(c, pt(t, 0.0), pt(t + 4.0, 0.0), r, col);
            }
        }
        for y in (6..span).step_by(12) {
            let t = y as f32;
            line(c, pt(t, -0.5), pt(t + 4.0, -0.5), 0.38, bark_hi);
        }
    }

    // Crooked dead side twigs clinging out along the seam.
    let mut center = (34.0 + rand() * 44.0).min(span as f32 * 0.5);
    while center < span as f32 - 28.0 {
        if alternate { c.flip_x = !c.flip_x; }
        let mut reach = scale * (16.0 + rand() * 16.0);
        let root_x = if alternate {
            let root = mid + if c.flip_x { -sway(center) } else { sway(center) };
            reach = reach.min(c.w as f32 - root - 1.0);
            root
        } else { 1.0 };
        let bend = (root_x + reach * 0.58, center - 4.0 - rand() * 4.0);
        let tip = (root_x + reach, center - 10.0 - rand() * 6.0);
        for (r, col) in [(1.25 * (0.6 + 0.4 * scale), outline), (0.72 * (0.6 + 0.4 * scale), bark)] {
            line(c, (root_x, center), bend, r, col);
            line(c, bend, tip, r * 0.65, col);
        }
        if rand() < 0.42 && reach > 9.0 {
            c.fill_capsule(root_x, center + 7.0, bend.0, bend.1 + 1.0, 0.35, [196, 204, 218], 0.32);
        }
        center += if alternate { 54.0 + rand() * 98.0 } else { 78.0 + rand() * 130.0 };
    }
}

fn meadow_blossom(c: &mut Canvas, x: f32, y: f32, scale: f32, color_idx: usize) {
    let petal = match color_idx % 6 {
        0 => [255, 252, 246], // crisp white daisy
        1 => [255, 214, 58],  // bright buttercup
        2 => [252, 138, 178], // pink clover blossom
        3 => [128, 198, 255], // sky forget-me-not
        4 => [244, 82, 74],   // meadow red poppy
        _ => [186, 146, 252], // soft lavender
    };
    let center = match color_idx % 6 {
        4 => [42, 34, 34],
        1 => [212, 122, 24],
        _ => [252, 202, 52],
    };
    for i in 0..5 {
        let a = i as f32 * std::f32::consts::TAU / 5.0;
        c.fill_circle(x + a.cos() * 2.2 * scale, y + a.sin() * 2.2 * scale, 1.55 * scale, [38, 62, 34], 0.45);
        c.fill_circle(x + a.cos() * 2.1 * scale, y + a.sin() * 2.1 * scale, 1.45 * scale, petal, 0.98);
    }
    c.fill_circle(x, y, 1.25 * scale, center, 1.0);
}

fn meadow_dandelion(c: &mut Canvas, x: f32, y: f32, scale: f32) {
    c.fill_circle(x, y, 3.6 * scale, [255, 255, 250], 0.26);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        c.fill_capsule(
            x,
            y,
            x + a.cos() * 3.1 * scale,
            y + a.sin() * 3.1 * scale,
            0.4 * scale,
            [248, 250, 242],
            0.88,
        );
    }
    c.fill_circle(x, y, 1.15 * scale, [196, 210, 156], 0.95);
}

fn meadow_mushroom(c: &mut Canvas, x: f32, base_y: f32, scale: f32) {
    let stem_h = 4.6 * scale;
    c.fill_capsule(x, base_y, x, base_y - stem_h, 1.65 * scale, [54, 42, 34], 0.95);
    c.fill_capsule(x, base_y, x, base_y - stem_h, 1.1 * scale, [244, 236, 214], 1.0);
    let cy = base_y - stem_h - 0.6 * scale;
    c.fill_ellipse_rot(x, cy, 4.1 * scale, 2.7 * scale, 0.0, [54, 34, 30], 0.96);
    c.fill_ellipse_rot(x, cy - 0.2 * scale, 3.4 * scale, 2.1 * scale, 0.0, [224, 64, 56], 1.0);
    c.fill_circle(x - 1.3 * scale, cy - 0.5 * scale, 0.65 * scale, [255, 250, 240], 0.96);
    c.fill_circle(x + 1.2 * scale, cy - 0.2 * scale, 0.55 * scale, [255, 250, 240], 0.96);
    c.fill_circle(x, cy - 1.2 * scale, 0.5 * scale, [255, 250, 240], 0.92);
}

fn meadow_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    let mut rand = seaweed_rng(10453 + 619 * upright as u32 + span as u32 * 17);
    let deep_grass = [32, 92, 38];
    let dark_grass = [46, 126, 48];
    let mid_grass = [82, 172, 58];
    let light_grass = [142, 212, 72];
    let sunlit_tip = [188, 236, 98];
    let wheat_gold = [234, 198, 92];
    let soil = [78, 60, 42];

    if !upright {
        // Flush top of a window: lush overhanging grass tufts, clover & colorful blossoms.
        let mut cursor = (16.0 + rand() * 30.0).min(span as f32 * 0.45);
        while cursor < span as f32 - 20.0 {
            let tufts = 4 + (rand() * 4.0) as usize;
            let mut x = cursor;
            for t in 0..tufts {
                if x >= span as f32 - 10.0 { break; }
                let len = 8.0 + rand() * 12.0;
                let lean = (rand() - 0.5) * 8.0;
                let col = match t % 4 {
                    0 => dark_grass,
                    1 => mid_grass,
                    2 => light_grass,
                    _ => sunlit_tip,
                };
                let mid_p = (x + lean * 0.45, len * 0.55);
                c.fill_capsule(x, 0.0, mid_p.0, mid_p.1, 1.25, dark_grass, 0.94);
                c.fill_capsule(mid_p.0, mid_p.1, x + lean, len, 0.75, col, 0.94);
                if rand() < 0.28 {
                    meadow_blossom(c, x + lean, len + 1.0, 0.72, t + cursor as usize);
                }
                x += 4.5 + rand() * 5.5;
            }
            cursor = x + 42.0 + rand() * 98.0;
        }
        return;
    }

    let fit = ((avail_h - 4) as f32 / 50.0).clamp(0.28, 1.0);
    let base_y = (avail_h - 2) as f32;

    // 1. Background rolling sunlit hillocks + rich soil base
    let mut tx = 4.0;
    while tx < span as f32 - 2.0 {
        let rx = 16.0 + rand() * 20.0;
        let ry = (5.2 + rand() * 4.8) * fit.max(0.55);
        c.fill_ellipse_rot(tx, base_y + 1.5, rx, ry, 0.0, deep_grass, 0.96);
        c.fill_ellipse_rot(tx - 1.2, base_y - 0.3, rx * 0.86, ry * 0.78, 0.0, dark_grass, 0.95);
        c.fill_ellipse_rot(tx - 2.0, base_y - 1.3, rx * 0.65, ry * 0.52, 0.0, mid_grass, 0.88);
        // Subtle warm soil/pebble patch along the bottom rim
        if rand() < 0.35 {
            c.fill_ellipse_rot(tx + 3.0, base_y + 1.4, rx * 0.35, 1.8, 0.0, soil, 0.72);
        }
        tx += rx * 1.05;
    }

    // 2. Background tall swaying grass + golden wheat plumes + dandelions
    let mut cursor = (10.0 + rand() * 18.0).min(span as f32 * 0.35);
    while cursor < span as f32 - 10.0 {
        let blades = 7 + (rand() * 8.0) as usize;
        let cluster_h = (17.0 + rand() * 21.0) * fit;
        let wind = (rand() - 0.35) * 6.0; // gentle consistent breeze per clump
        for b in 0..blades {
            let bx = cursor + (rand() - 0.5) * 30.0;
            if bx < 3.0 || bx > span as f32 - 3.0 { continue; }
            let bh = (cluster_h * (0.48 + rand() * 0.62)).clamp(6.0, (avail_h - 4).max(6) as f32);
            let lean = wind + (rand() - 0.5) * 11.0;
            let base_col = if b % 3 == 0 { deep_grass } else { dark_grass };
            let tip_col = match b % 4 {
                0 => mid_grass,
                1 => light_grass,
                2 => sunlit_tip,
                _ => mid_grass,
            };
            let p1 = (bx + lean * 0.32, base_y - bh * 0.45);
            let p2 = (bx + lean * 0.72, base_y - bh * 0.78);
            let tip = (bx + lean, base_y - bh);
            let thick = 0.68 + 0.32 * fit;
            c.fill_capsule(bx, base_y, p1.0, p1.1, 1.45 * thick, base_col, 0.96);
            c.fill_capsule(p1.0, p1.1, p2.0, p2.1, 1.05 * thick, mid_grass, 0.96);
            c.fill_capsule(p2.0, p2.1, tip.0, tip.1, 0.62 * thick, tip_col, 0.94);

            // Golden meadow wheat/seed plume on occasional tall blades
            if b == 1 && rand() < 0.32 && bh >= 13.0 {
                for g in 0..3 {
                    let gx = p2.0 + (tip.0 - p2.0) * (g as f32 / 2.5);
                    let gy = p2.1 + (tip.1 - p2.1) * (g as f32 / 2.5);
                    c.fill_ellipse_rot(gx, gy, 1.55 * thick, 0.85 * thick, -0.45, wheat_gold, 0.92);
                }
            }
            // Wildflowers & fluffy white dandelions blooming on blade tips!
            if (b == blades - 1 || (b == blades / 2 && rand() < 0.42)) && bh >= 9.0 {
                let roll = rand();
                if roll < 0.22 {
                    meadow_dandelion(c, tip.0, tip.1 - 1.2, (0.76 + rand() * 0.3) * fit.max(0.68));
                } else if roll < 0.84 {
                    meadow_blossom(
                        c,
                        tip.0,
                        tip.1 - 1.0,
                        (0.75 + rand() * 0.38) * fit.max(0.66),
                        b + cursor as usize + (roll * 10.0) as usize,
                    );
                }
            }
        }

        // Occasional cute red meadow mushroom or smooth pebble nestled at clump base
        if avail_h >= 20 {
            let prop = rand();
            if prop < 0.20 {
                let mx = (cursor + (rand() - 0.5) * 14.0).clamp(8.0, span as f32 - 8.0);
                meadow_mushroom(c, mx, base_y, (0.75 + rand() * 0.32) * fit.max(0.68));
            } else if prop < 0.36 {
                let px = (cursor + (rand() - 0.5) * 16.0).clamp(8.0, span as f32 - 8.0);
                c.fill_ellipse_rot(px, base_y - 0.5, 4.2 * fit.max(0.65), 2.2 * fit.max(0.65), 0.0, [94, 98, 106], 0.92);
                c.fill_ellipse_rot(px - 0.8, base_y - 1.1, 2.4 * fit.max(0.65), 1.0 * fit.max(0.65), -0.1, [156, 162, 170], 0.82);
            }
        }

        // Little clover trio along the sunlit foreground turf
        if rand() < 0.55 {
            let cx = (cursor + 10.0 + rand() * 14.0).clamp(6.0, span as f32 - 6.0);
            let cy = base_y - 2.5 * fit.max(0.6);
            for k in 0..3 {
                let a = -0.3 + k as f32 * 2.1;
                c.fill_circle(cx + a.cos() * 1.6, cy + a.sin() * 1.3, 1.35, light_grass, 0.92);
            }
        }

        cursor += 20.0 + rand() * 34.0;
    }
}

fn draw_stair_step(c: &mut Canvas, cx: f32, y: f32, half_w: f32) {
    let outline = [54, 38, 26];
    let wood = [156, 118, 78];
    let hi = [218, 188, 142];
    c.fill_capsule(cx - half_w, y + 0.6, cx + half_w, y + 0.6, 1.45, outline, 0.96);
    c.fill_capsule(cx - half_w + 0.5, y + 0.5, cx + half_w - 0.5, y + 0.5, 0.85, wood, 1.0);
    c.fill_capsule(cx - half_w + 0.9, y - 0.1, cx + half_w - 0.9, y - 0.1, 0.38, hi, 0.82);
}

fn meadow_side(c: &mut Canvas, height: i32, right: bool) {
    let mut rand = seaweed_rng(10711 + 257 * right as u32);
    let rail_out = [54, 38, 26];
    let rail_wood = [122, 88, 56];
    let grass = [74, 156, 56];
    let grass_hi = [132, 198, 70];

    // Slim continuous zig-zagging stringer rail following stem(Style::Meadow, y).
    for (r, col) in [(1.45, rail_out), (0.82, rail_wood)] {
        for y in (0..height).step_by(4) {
            let a = y as f32;
            let b = (y + 4) as f32;
            line(c, (stem(Style::Meadow, a), a), (stem(Style::Meadow, b), b), r, col);
        }
    }

    // Slim horizontal wooden stair treads climbing up the zig-zag path.
    for (i, y) in (8..height - 8).step_by(12).enumerate() {
        let yf = y as f32;
        let sx = stem(Style::Meadow, yf);
        let at_turn = (y % 66) < 12 || (y % 66) > 54;
        let half_w = if at_turn { 6.2 } else { 4.8 };
        draw_stair_step(c, sx, yf, half_w);
        // Tiny grass tuft & flower at zig-zag switchbacks.
        if at_turn && i % 2 == 0 {
            c.fill_capsule(sx + half_w - 0.5, yf, sx + half_w + 2.0, yf - 4.2, 0.65, grass, 0.90);
            if rand() < 0.55 {
                meadow_blossom(c, sx + half_w + 1.4, yf - 4.6, 0.60, i);
            }
        }
    }

    // 3 slim grassy wooden landing platforms at branch_rows(height) for 4-legged animals to rest on.
    for row in branch_rows(height) {
        let y = row as f32;
        let sx = stem(Style::Meadow, y + 3.0);
        line(c, (sx, y + 10.5), (BRANCH_TIP - 5.0, y + 3.5), 1.15, rail_out);
        line(c, (sx, y + 10.5), (BRANCH_TIP - 5.0, y + 3.5), 0.62, rail_wood);
        line(c, (sx - 1.5, y + 3.2), (BRANCH_TIP, y + 3.2), 1.9, rail_out);
        line(c, (sx - 1.0, y + 3.2), (BRANCH_TIP - 0.5, y + 3.2), 1.1, [158, 120, 78]);
        line(c, (sx, y + 1.9), (BRANCH_TIP - 1.0, y + 1.9), 0.95, grass);
        line(c, (sx + 1.5, y + 1.4), (BRANCH_TIP - 2.0, y + 1.4), 0.5, grass_hi);
        meadow_blossom(c, BRANCH_TIP - 4.5, y - 0.2, 0.65, row as usize);
    }
}

fn meadow_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    let mut rand = seaweed_rng(seed);
    let scale = ((c.w - 2) as f32 / 46.0).clamp(0.30, 1.0);
    let rail_out = [54, 38, 26];
    let rail_wood = [122, 88, 56];
    let cw = c.w as f32;
    let mid = cw * 0.5;
    let amp = ((cw - 10.0) * 0.30).clamp(2.0, 7.5);

    let zig_x = |y: f32| {
        let phase = y.rem_euclid(112.0) / 112.0;
        let tri = if phase < 0.5 { phase * 2.0 } else { (1.0 - phase) * 2.0 };
        if alternate {
            mid + (tri * 2.0 - 1.0) * amp
        } else {
            3.5 + tri * (cw - 8.0).max(3.5)
        }
    };

    for (r, col) in [(1.15 * scale.max(0.65), rail_out), (0.65 * scale.max(0.65), rail_wood)] {
        for y in (0..span).step_by(4) {
            let a = y as f32;
            let b = (y + 4) as f32;
            line(c, (zig_x(a), a), (zig_x(b), b), r, col);
        }
    }
    let step_hw = (3.8 * scale.max(0.65)).min(cw * 0.30);
    for (i, y) in (10..span - 10).step_by(12).enumerate() {
        let yf = y as f32;
        let sx = zig_x(yf);
        draw_stair_step(c, sx, yf, step_hw);
        if i % 6 == 2 && rand() < 0.45 {
            meadow_blossom(c, sx + step_hw, yf - 2.6, 0.52, i);
        }
    }
}

fn fill_rect(c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, col: [u8; 3], alpha: f32) {
    for py in y0..y1 {
        for px in x0..x1 {
            c.blend_pixel(px, py, col[0], col[1], col[2], alpha);
        }
    }
}

fn cyberpunk_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    let mut rand = seaweed_rng(12917 + 631 * upright as u32 + span as u32 * 23);
    let dark = [18, 20, 32];
    let hull = [30, 34, 52];
    let steel = [52, 60, 86];
    let cyan = [0, 232, 255];
    let magenta = [255, 44, 168];
    let violet = [156, 72, 255];

    if !upright {
        // Flush top window edge: sleek neon PCB circuit traces & HUD nodes peeking down.
        let mut cursor = (20.0 + rand() * 40.0).min(span as f32 * 0.45);
        while cursor < span as f32 - 36.0 {
            let seg = 46.0 + rand() * 88.0;
            let end = (cursor + seg).min(span as f32 - 14.0);
            let neon = if rand() < 0.55 { cyan } else { magenta };
            let y1 = 4.0 + rand() * 4.0;
            let y2 = y1 + 5.0 + rand() * 5.0;
            let mid = cursor + (end - cursor) * (0.35 + rand() * 0.30);
            // Dark carbon backing + glowing circuit trace with 45-degree bend
            line(c, (cursor, y1), (mid, y1), 1.6, dark);
            line(c, (mid, y1), (mid + (y2 - y1), y2), 1.6, dark);
            line(c, (mid + (y2 - y1), y2), (end, y2), 1.6, dark);
            line(c, (cursor, y1), (mid, y1), 0.78, neon);
            line(c, (mid, y1), (mid + (y2 - y1), y2), 0.78, neon);
            line(c, (mid + (y2 - y1), y2), (end, y2), 0.78, neon);
            c.fill_circle(cursor, y1, 2.0, dark, 0.95);
            c.fill_circle(cursor, y1, 1.15, neon, 0.95);
            c.fill_circle(end, y2, 2.0, dark, 0.95);
            c.fill_circle(end, y2, 1.15, neon, 0.95);
            cursor = end + 54.0 + rand() * 120.0;
        }
        return;
    }

    let fit = ((avail_h - 4) as f32 / 50.0).clamp(0.28, 1.0);
    let base_y = avail_h;

    // Subtle neon baseline rail along the very bottom.
    fill_rect(c, 0, (base_y - 3).max(0), span, base_y, dark, 0.92);
    fill_rect(c, 0, (base_y - 2).max(0), span, (base_y - 1).max(0), cyan, 0.55);

    // Clustered neon cyberpunk skyscraper silhouettes!
    let mut cursor = (18.0 + rand() * 34.0).min(span as f32 * 0.4);
    while cursor < span as f32 - 24.0 {
        let cluster = 2 + (rand() * 3.0) as usize;
        let mut x = cursor;
        for b in 0..cluster {
            let bw = ((12.0 + rand() * 14.0) * fit.max(0.65)).round() as i32;
            let bh = ((16.0 + rand() * 28.0) * fit).round().clamp(8.0, (avail_h - 5).max(8) as f32) as i32;
            let x0 = x.round() as i32;
            let x1 = (x0 + bw).min(span - 4);
            if x1 - x0 < 6 { break; }
            let y0 = (base_y - bh).max(2);
            let neon = match (b + x0 as usize) % 3 { 0 => cyan, 1 => magenta, _ => violet };

            // Building outline + body + metallic right edge highlight
            fill_rect(c, x0 - 1, y0 - 1, x1 + 1, base_y, dark, 0.96);
            fill_rect(c, x0, y0, x1, base_y - 1, hull, 0.96);
            fill_rect(c, x0, y0, (x0 + 2).min(x1), base_y - 1, steel, 0.65);

            // Glowing neon rooftop trim bar
            fill_rect(c, x0, y0, x1, (y0 + 1).min(base_y), neon, 0.92);

            // Occasional spire/antenna on taller skyscrapers
            if bh >= 22 && rand() < 0.55 {
                let ax = (x0 + x1) / 2;
                let top_a = (y0 - (5.0 * fit).round() as i32).max(1);
                line(c, (ax as f32, y0 as f32), (ax as f32, top_a as f32), 0.65, steel);
                c.fill_circle(ax as f32, top_a as f32, 1.35, neon, 0.95);
            }

            // Lit cyberpunk window grid
            let mut wy = y0 + 3;
            while wy < base_y - 4 {
                let mut wx = x0 + 2;
                while wx < x1 - 2 {
                    if rand() < 0.48 {
                        let wcol = if rand() < 0.72 { neon } else { [255, 232, 148] };
                        fill_rect(c, wx, wy, (wx + 2).min(x1 - 1), (wy + 2).min(base_y - 2), wcol, 0.88);
                    }
                    wx += 4;
                }
                wy += 4;
            }
            x += (bw - 2) as f32 + rand() * 5.0;
        }
        cursor = x + 46.0 + rand() * 115.0;
    }
}

fn cyberpunk_side(c: &mut Canvas, height: i32, right: bool) {
    let mut rand = seaweed_rng(13109 + 293 * right as u32);
    let dark = [18, 20, 32];
    let steel = [48, 56, 78];
    let steel_hi = [92, 106, 138];
    let cyan = [0, 232, 255];
    let magenta = [255, 44, 168];

    let x = stem(Style::Cyberpunk, 0.0);
    // Vertical steel cyber-conduit / girder rail.
    line(c, (x, 0.0), (x, height as f32), 3.1, dark);
    line(c, (x, 0.0), (x, height as f32), 1.9, steel);
    line(c, (x - 0.8, 0.0), (x - 0.8, height as f32), 0.55, steel_hi);

    // Alternating glowing neon light segments & 45-degree PCB circuit offshoots.
    for (i, y) in (14..height - 14).step_by(34).enumerate() {
        let yf = y as f32;
        let neon = if i % 2 == 0 { cyan } else { magenta };
        line(c, (x + 0.9, yf), (x + 0.9, yf + 16.0), 0.68, neon);
        if i % 2 == 0 || rand() < 0.45 {
            let reach = 10.0 + (i % 3) as f32 * 5.0;
            let elbow = (x + reach * 0.55, yf + 4.0);
            let tip = (x + reach, yf + 4.0 - reach * 0.45);
            line(c, (x + 1.5, yf + 4.0), elbow, 1.15, dark);
            line(c, elbow, tip, 1.15, dark);
            line(c, (x + 1.5, yf + 4.0), elbow, 0.55, neon);
            line(c, elbow, tip, 0.55, neon);
            c.fill_circle(tip.0, tip.1, 1.9, dark, 0.96);
            c.fill_circle(tip.0, tip.1, 1.05, neon, 0.98);
        }
    }

    // 3 neon steel catwalk perches at branch_rows(height)
    for (idx, row) in branch_rows(height).enumerate() {
        let y = row as f32;
        let neon = if idx % 2 == 0 { cyan } else { magenta };
        // Diagonal steel truss brace
        line(c, (x, y + 12.0), (BRANCH_TIP - 5.0, y + 3.5), 1.55, dark);
        line(c, (x, y + 12.0), (BRANCH_TIP - 5.0, y + 3.5), 0.85, steel);
        // Catwalk platform
        line(c, (x - 1.0, y + 3.0), (BRANCH_TIP, y + 3.0), 2.5, dark);
        line(c, (x - 0.5, y + 3.0), (BRANCH_TIP - 0.5, y + 3.0), 1.55, steel);
        line(c, (x + 1.0, y + 1.8), (BRANCH_TIP - 1.5, y + 1.8), 0.55, steel_hi);
        // Glowing neon strip along underside of catwalk
        line(c, (x + 2.0, y + 4.4), (BRANCH_TIP - 2.0, y + 4.4), 0.72, neon);
        c.fill_circle(BRANCH_TIP - 1.0, y + 3.0, 1.6, neon, 0.95);
    }

    // Glowing cyber swing anchor
    let (ax, ay) = SWING_ANCHOR;
    line(c, (x, ay + 10.0), (ax, ay), 1.9, dark);
    line(c, (x, ay + 10.0), (ax, ay), 1.05, steel);
    c.fill_circle(ax, ay, 3.2, dark, 1.0);
    c.fill_circle(ax, ay, 1.9, cyan, 1.0);
}

fn cyberpunk_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    let mut rand = seaweed_rng(seed);
    let dark = [18, 20, 32];
    let steel = [48, 56, 78];
    let cyan = [0, 232, 255];
    let magenta = [255, 44, 168];
    let cw = c.w as f32;
    let cx = if alternate { cw * 0.5 } else { 3.0 };

    // Sleek vertical fiber-optic data bus down the seam between 2 windows.
    line(c, (cx, 0.0), (cx, span as f32), 1.65, dark);
    line(c, (cx, 0.0), (cx, span as f32), 0.85, steel);
    for (i, y) in (12..span - 12).step_by(36).enumerate() {
        let yf = y as f32;
        let neon = if i % 2 == 0 { cyan } else { magenta };
        line(c, (cx, yf), (cx, yf + 16.0), 0.62, neon);
        if rand() < 0.65 && cw >= 14.0 {
            let dir = if !alternate || i % 2 == 0 { 1.0 } else { -1.0 };
            let reach = ((cw * 0.35).min(12.0)).max(4.0);
            let tip = (cx + dir * reach, yf + 8.0);
            line(c, (cx, yf + 4.0), tip, 0.65, neon);
            c.fill_circle(tip.0, tip.1, 1.3, neon, 0.95);
        }
    }
}

fn draw_sunflower(c: &mut Canvas, x: f32, base_y: f32, h: f32, scale: f32) {
    let stem_col = [56, 124, 46];
    let top_y = base_y - h;
    line(c, (x, base_y), (x + 1.0, top_y), 1.05 * scale, stem_col);
    c.fill_ellipse_rot(x + 3.0 * scale, base_y - h * 0.45, 3.2 * scale, 1.3 * scale, -0.45, [76, 152, 54], 0.95);
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        c.fill_ellipse_rot(
            x + 1.0 + a.cos() * 3.2 * scale,
            top_y + a.sin() * 3.2 * scale,
            2.2 * scale,
            1.1 * scale,
            a,
            [252, 204, 44],
            0.98,
        );
    }
    c.fill_circle(x + 1.0, top_y, 2.2 * scale, [94, 58, 30], 1.0);
}

fn draw_hay_bale(c: &mut Canvas, cx: f32, base_y: f32, w: f32, h: f32) {
    let out = [118, 82, 32];
    let hay = [226, 184, 78];
    let hay_hi = [248, 222, 122];
    let x0 = (cx - w * 0.5).round() as i32;
    let x1 = (cx + w * 0.5).round() as i32;
    let y0 = (base_y - h).round() as i32;
    let y1 = base_y.round() as i32;
    fill_rect(c, x0 - 1, y0 - 1, x1 + 1, y1, out, 0.96);
    fill_rect(c, x0, y0, x1, y1 - 1, hay, 0.98);
    fill_rect(c, x0 + 1, y0, x1 - 1, (y0 + 3).min(y1), hay_hi, 0.78);
    // Two twine straps around the hay bale
    for f in [0.28, 0.72] {
        let sx = cx - w * 0.5 + w * f;
        line(c, (sx, y0 as f32), (sx, (y1 - 1) as f32), 0.55, [142, 72, 36]);
    }
}

fn farm_horizontal(c: &mut Canvas, span: i32, avail_h: i32, upright: bool) {
    let mut rand = seaweed_rng(14321 + 613 * upright as u32 + span as u32 * 29);
    let wood_out = [78, 52, 32];
    let fence_wood = [212, 178, 134];
    let fence_hi = [244, 226, 196];
    let grass = [74, 152, 54];
    let grass_hi = [128, 192, 68];

    if !upright {
        // Flush top of a window: charming rustic twine bunting & straw/leaves peeking down.
        let mut cursor = (24.0 + rand() * 44.0).min(span as f32 * 0.45);
        while cursor < span as f32 - 36.0 {
            let seg = 48.0 + rand() * 76.0;
            let end = (cursor + seg).min(span as f32 - 14.0);
            let mut prev = (cursor, 1.0);
            for i in 1..=6 {
                let t = i as f32 / 6.0;
                let px = cursor + (end - cursor) * t;
                let py = 1.0 + (t * std::f32::consts::PI).sin() * 9.5;
                line(c, prev, (px, py), 0.75, wood_out);
                if i < 6 {
                    let flag_col = match i % 3 { 0 => [226, 78, 66], 1 => [246, 202, 72], _ => [244, 236, 214] };
                    c.fill_triangle((px - 3.5, py), (px + 3.5, py), (px, py + 6.5), flag_col, 0.92);
                }
                prev = (px, py);
            }
            cursor = end + 64.0 + rand() * 130.0;
        }
        return;
    }

    let fit = ((avail_h - 4) as f32 / 50.0).clamp(0.28, 1.0);
    let base_y = (avail_h - 2) as f32;

    // Soft earthy grass strip along the bottom
    let mut gx = 8.0;
    while gx < span as f32 - 6.0 {
        let rx = 16.0 + rand() * 18.0;
        let ry = (3.8 + rand() * 3.0) * fit.max(0.55);
        c.fill_ellipse_rot(gx, base_y + 1.0, rx, ry, 0.0, [52, 118, 46], 0.95);
        c.fill_ellipse_rot(gx - 1.0, base_y - 0.3, rx * 0.8, ry * 0.7, 0.0, grass, 0.90);
        gx += rx * 1.2;
    }

    // Rustic farm clusters: wooden ranch fence sections, golden hay bales, and sunflowers!
    let mut cursor = (20.0 + rand() * 34.0).min(span as f32 * 0.4);
    while cursor < span as f32 - 28.0 {
        let seg_w = (36.0 + rand() * 58.0) * fit.max(0.65);
        let end = (cursor + seg_w).min(span as f32 - 14.0);
        let fh = (18.0 + rand() * 11.0) * fit;
        // Horizontal wooden fence rails
        for r in [0.35, 0.76] {
            let ry = base_y - fh * r;
            line(c, (cursor, ry), (end, ry), 1.8 * fit.max(0.65), wood_out);
            line(c, (cursor, ry), (end, ry), 1.05 * fit.max(0.65), fence_wood);
            line(c, (cursor, ry - 0.35), (end, ry - 0.35), 0.4, fence_hi);
        }
        // Vertical fence posts
        let mut px = cursor;
        while px <= end + 1.0 {
            line(c, (px, base_y), (px, base_y - fh - 2.0 * fit), 2.1 * fit.max(0.65), wood_out);
            line(c, (px, base_y), (px, base_y - fh - 2.0 * fit), 1.25 * fit.max(0.65), fence_wood);
            px += 16.0 + rand() * 6.0;
        }
        // Occasional golden hay bale tucked beside the fence
        if rand() < 0.52 && avail_h >= 22 {
            let bw = (16.0 + rand() * 8.0) * fit.max(0.7);
            let bh = (10.0 + rand() * 5.0) * fit.max(0.65);
            draw_hay_bale(c, cursor + seg_w * (0.25 + rand() * 0.5), base_y, bw, bh);
        }
        // Cheerful sunflowers & grass tufts beside the posts
        if rand() < 0.72 && avail_h >= 22 {
            let sx = end + 4.0 + rand() * 8.0;
            if sx < span as f32 - 10.0 {
                let sh = (20.0 + rand() * 14.0) * fit;
                draw_sunflower(c, sx, base_y, sh, fit.max(0.65));
            }
        }
        for _ in 0..3 {
            let tx = cursor + rand() * (end - cursor);
            c.fill_capsule(tx, base_y, tx + (rand() - 0.5) * 6.0, base_y - (6.0 + rand() * 6.0) * fit, 0.85, grass_hi, 0.90);
        }
        cursor = end + 46.0 + rand() * 110.0;
    }
}

fn farm_side(c: &mut Canvas, height: i32, right: bool) {
    let mut rand = seaweed_rng(14653 + 311 * right as u32);
    let wood_out = [78, 52, 32];
    let rail_wood = [174, 128, 78];
    let rail_hi = [228, 196, 146];
    let x = stem(Style::Farm, 0.0);
    let left_rail = x - 4.2;
    let right_rail = x + 4.2;

    // Slim wooden barn ladder rails running straight vertically.
    for rx in [left_rail, right_rail] {
        line(c, (rx, 0.0), (rx, height as f32), 1.45, wood_out);
        line(c, (rx, 0.0), (rx, height as f32), 0.82, rail_wood);
    }
    // Even wooden ladder rungs
    for (i, y) in (10..height - 10).step_by(12).enumerate() {
        let yf = y as f32;
        line(c, (left_rail - 0.5, yf), (right_rail + 0.5, yf), 1.35, wood_out);
        line(c, (left_rail, yf), (right_rail, yf), 0.75, rail_hi);
        if i % 9 == 3 && rand() < 0.55 {
            // Little straw wisp tucked on a rung
            line(c, (right_rail, yf), (right_rail + 5.5, yf - 2.5), 0.65, [238, 198, 84]);
        }
    }
    // 3 rustic wooden hay-loft perches at branch_rows(height).
    for row in branch_rows(height) {
        let y = row as f32;
        line(c, (right_rail, y + 11.0), (BRANCH_TIP - 5.0, y + 3.5), 1.2, wood_out);
        line(c, (right_rail, y + 11.0), (BRANCH_TIP - 5.0, y + 3.5), 0.65, rail_wood);
        line(c, (left_rail, y + 3.2), (BRANCH_TIP, y + 3.2), 2.1, wood_out);
        line(c, (left_rail + 0.5, y + 3.2), (BRANCH_TIP - 0.5, y + 3.2), 1.2, rail_wood);
        // Golden straw padding on top of the hay-loft landing
        line(c, (right_rail + 2.0, y + 1.8), (BRANCH_TIP - 2.0, y + 1.8), 0.95, [234, 192, 78]);
        line(c, (right_rail + 4.0, y + 1.2), (BRANCH_TIP - 3.0, y + 1.2), 0.5, [250, 226, 128]);
    }
}

fn farm_vertical_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    let mut rand = seaweed_rng(seed);
    let wood_out = [78, 52, 32];
    let rail_wood = [174, 128, 78];
    let rail_hi = [228, 196, 146];
    let cw = c.w as f32;
    let cx = if alternate { cw * 0.5 } else { 5.0 };
    let half_w = (3.4_f32).min((cw - 4.0) * 0.35).max(1.8);

    for rx in [cx - half_w, cx + half_w] {
        line(c, (rx, 0.0), (rx, span as f32), 1.15, wood_out);
        line(c, (rx, 0.0), (rx, span as f32), 0.65, rail_wood);
    }
    for (i, y) in (10..span - 10).step_by(12).enumerate() {
        let yf = y as f32;
        line(c, (cx - half_w, yf), (cx + half_w, yf), 1.05, wood_out);
        line(c, (cx - half_w + 0.3, yf), (cx + half_w - 0.3, yf), 0.55, rail_hi);
        if i % 8 == 2 && rand() < 0.45 {
            line(c, (cx + half_w, yf), (cx + half_w + 3.5, yf - 2.0), 0.55, [238, 198, 84]);
        }
    }
}

// Local coordinates are (distance along the edge, distance from the root).
// The same plant can grow up from a ledge or sideways into a window seam.
fn seaweed_fronds(
    c: &mut Canvas,
    origin: Point,
    sideways: bool,
    height: f32,
    spread: f32,
    lean: f32,
    rand: &mut impl FnMut() -> f32,
) {
    use std::f32::consts::{PI, TAU};
    #[derive(Clone, Copy)]
    enum Form {
        Grass,
        Kelp,
        Feather,
        Grape,
        Fork,
        Paddle,
    }
    use Form::*;
    let form = match (rand() * 10.) as u8 {
        0..=1 => Grass,
        2..=3 => Kelp,
        4..=5 => Feather,
        6 => Grape,
        7 => Fork,
        _ => Paddle,
    };
    // Root, blade and sunlit edge. Keep related hues together within a colony.
    let palette = match (rand() * 12.) as u8 {
        0..=1 => [[9, 57, 67], [22, 137, 139], [107, 221, 198]],
        2..=3 => [[12, 64, 56], [41, 151, 98], [149, 222, 129]],
        4 => [[34, 66, 43], [119, 155, 54], [219, 224, 112]],
        5 => [[75, 43, 31], [173, 102, 42], [242, 191, 92]],
        6 => [[71, 29, 53], [173, 57, 85], [244, 137, 137]],
        7 => [[51, 36, 76], [126, 75, 143], [218, 149, 191]],
        8 => [[11, 49, 77], [39, 124, 161], [114, 211, 219]],
        9 => [[66, 54, 28], [148, 132, 48], [222, 202, 100]],
        _ => [[10, 62, 62], [20, 147, 114], [108, 219, 157]],
    };
    let tone = |v: f32| {
        let t = v.clamp(0., 1.) * 2.;
        let k = usize::from(t >= 1.);
        std::array::from_fn(|j| {
            let a = palette[k][j] as f32;
            (a + (palette[k + 1][j] as f32 - a) * (t - k as f32)) as u8
        })
    };
    let pos = |s: f32, h: f32| {
        if sideways {
            (origin.0 + h, origin.1 + s)
        } else {
            (origin.0 + s, origin.1 - h)
        }
    };
    let scale = (height / 36.).clamp(0.48, 1.24);
    let count = match form {
        Grass => 10,
        Kelp => 6,
        Feather | Grape => 3,
        Fork => 4,
        Paddle => 5,
    } + (rand() * 3.) as usize;
    let current = rand() * TAU;
    for i in 0..count {
        // Paint from the outer, shaded fronds towards the central shoots.
        let side = if i % 2 == 0 { -1. } else { 1. };
        let f = side * (1. - i as f32 / (count - 1) as f32);
        let x0 = f * spread * 0.74 + (rand() - 0.5) * 3.;
        let len = height * (1. - 0.4 * f.abs()) * (0.72 + 0.28 * rand());
        let bend = f * (7. + 10. * rand()) * scale + lean;
        let phase = current + f * 1.7 + rand();
        let curl = scale * (1. + rand() * 2.5);
        let width = scale * (0.82 + rand() * 0.4);
        let light = 0.11 + 0.21 * (1. - f.abs()) + rand() * 0.1;
        let path = |u: f32| x0 + bend * u * u + curl * u * (6. * u + phase).sin();
        let steps = len.ceil().clamp(8., 36.) as usize;
        let mut prev = pos(x0, 0.);
        for j in 1..=steps {
            let u = j as f32 / steps as f32;
            let x = path(u);
            let p = pos(x, u * len);
            let swell = (PI * u).sin().max(0.);
            let radius = 0.2
                + width
                    * match form {
                        Grass => 1.15 * (1. - u * u),
                        Kelp => (2.35 + 0.72 * (u * 21. + phase).sin()) * swell.sqrt(),
                        Paddle => 4.8 * u * swell.sqrt(),
                        _ => 0.79 - 0.47 * u,
                    };
            let v = light + u * 0.33;
            c.fill_capsule(prev.0, prev.1, p.0, p.1, radius, tone(v), 0.98);
            if radius > 0.85 {
                let shift = radius * (0.35 + 0.18 * (6. * u + phase).sin());
                let (dx, dy) = if sideways { (0., shift) } else { (shift, 0.) };
                c.fill_capsule(
                    prev.0 - dx,
                    prev.1 - dy,
                    p.0 - dx,
                    p.1 - dy,
                    radius * 0.31,
                    tone(v + 0.27),
                    0.78,
                );
            }
            prev = p;
        }
        let nodes = match form {
            Feather => (len / 3.).clamp(3., 10.) as usize,
            Grape => (len / 4.).clamp(3., 8.) as usize,
            Fork => 3,
            _ => 0,
        };
        for j in 0..nodes {
            let u = 0.18 + 0.74 * j as f32 / nodes as f32;
            let x = path(u);
            let y = len * u;
            let a = pos(x, y);
            let v = light + 0.36 * u;
            let size = scale * (0.62 + 0.5 * (PI * u).sin()) * (0.82 + rand() * 0.32);
            for d in [-1., 1.] {
                match form {
                    Feather => {
                        let b = pos(x + d * 4.6 * size, y + 3.5 * size);
                        c.fill_capsule(a.0, a.1, b.0, b.1, 0.72 * size, tone(v + 0.1 * d), 1.);
                        c.fill_circle(b.0, b.1, 0.64 * size, tone(v + 0.26), 0.9);
                    }
                    Grape => {
                        let b = pos(x + d * 2.2 * size, y + (1.3 + d) * size);
                        c.fill_capsule(a.0, a.1, b.0, b.1, 0.52 * size, tone(v), 1.);
                        c.fill_circle(b.0, b.1, 1.82 * size, tone(v - 0.12), 1.);
                        c.fill_circle(b.0 - 0.22, b.1 - 0.32, 1.43 * size, tone(v + 0.14), 1.);
                        c.fill_circle(b.0 - 0.56, b.1 - 0.72, 0.57 * size, tone(v + 0.45), 0.95);
                    }
                    Fork => {
                        let bx = x + d * (5. - u * 2.) * size;
                        let by = y + (len * 0.14).min(5.);
                        let b = pos(bx, by);
                        c.fill_capsule(a.0, a.1, b.0, b.1, 1.07 * size, tone(v), 1.);
                        for split in [-1., 1.] {
                            let tip = pos(bx + (d + 1.7 * split) * size, by + 3.6 * size);
                            c.fill_capsule(b.0, b.1, tip.0, tip.1, 0.82 * size, tone(v + 0.15), 1.);
                            c.fill_circle(tip.0, tip.1, 0.82 * size, tone(v + 0.32), 1.);
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

fn seaweed_upright_clump(
    c: &mut Canvas,
    cx: f32,
    base_y: f32,
    height: f32,
    show_stones: bool,
    rand: &mut impl FnMut() -> f32,
) {
    let breadth = 8. + 9. * rand();
    let lean = (18. * rand() - 9.) * (height / 40.).clamp(0.55, 1.15);
    let spread_span = breadth * (height / 42.).clamp(0.6, 1.15);

    // Layer 1: deeper, softer background fronds for underwater depth.
    let bg_count = 2 + (rand() * 3.) as usize;
    for i in 0..bg_count {
        let spread = (i as f32 / (bg_count.max(2) - 1) as f32) * 2. - 1.;
        let root_x = cx + spread * spread_span * 0.9 + (rand() - 0.5) * 6.;
        let length = height * (0.72 + rand() * 0.32);
        let bend = spread * (8. + 10. * rand()) + lean * 0.8;
        let curl = 2.5 + rand() * 4.5;
        let freq = 4.5 + rand() * 2.5;
        let phase = rand() * std::f32::consts::TAU;
        let width = (1.1 + 1.4 * rand()) * (height / 42.).clamp(0.65, 1.1);
        let mut last = (root_x, base_y + 1.);
        for j in 1..=20 {
            let u = j as f32 / 20.;
            let x = root_x + bend * u + curl * u * (freq * u + phase).sin();
            let y = base_y + 1. - u * length;
            let r = 0.2 + width * (u * std::f32::consts::PI).sin().max(0.).powf(0.72);
            c.fill_capsule(last.0, last.1, x, y, r, [9, 58, 63], 0.62);
            last = (x, y);
        }
    }

    seaweed_fronds(c, (cx, base_y), false, height, spread_span, lean, rand);

    // Anchor the shoots with pebbles or moss.
    if show_stones {
        let pebbles = 3 + (rand() * 4.) as usize;
        let start = cx - spread_span * 1.05;
        let step = (spread_span * 2.1) / pebbles.max(2) as f32;
        for i in 0..pebbles {
            let x = start + i as f32 * step + (rand() - 0.5) * 5.;
            let y = base_y + (rand() - 0.5) * 2.4;
            let r = 1.7 + rand() * 2.9;
            let tilt = -0.3 + rand() * 0.6;
            c.fill_ellipse_rot(x, y, r * 1.55, r, tilt, [34, 76, 79], 0.98);
            c.fill_ellipse_rot(x - 0.35, y - 0.45, r * 1.18, r * 0.66, tilt, [74, 125, 115], 0.96);
            c.fill_ellipse_rot(x - 0.9, y - r * 0.7 + 0.8, r * 0.48, r * 0.26, tilt, [154, 190, 160], 0.78);
        }
    } else {
        let tufts = 3 + (rand() * 3.) as usize;
        for i in 0..tufts {
            let t = i as f32 / (tufts - 1).max(1) as f32 - 0.5;
            let x = cx + t * spread_span * 1.7 + (rand() - 0.5) * 5.;
            let y = base_y + (rand() - 0.5) * 3.0;
            let r = 2.0 + rand() * 2.6;
            c.fill_ellipse_rot(x, y, r * 1.35, r * 0.82, (rand() - 0.5) * 0.5, [20, 74, 65], 0.86);
            c.fill_ellipse_rot(x - 0.3, y - 0.6, r * 0.88, r * 0.55, (rand() - 0.5) * 0.5, [54, 128, 86], 0.76);
        }
    }
    // A separate seed keeps changes in the moss from moving nearby shells.
    let mut moss = seaweed_rng(cx.to_bits().rotate_left(13) ^ height.to_bits());
    if moss() < 0.72 {
        let (base, tip) = match (moss() * 3.) as u8 {
            0 => ([39, 95, 59], [154, 193, 91]),
            1 => ([19, 78, 74], [74, 170, 126]),
            _ => ([63, 91, 43], [183, 183, 76]),
        };
        let center = cx + (moss() - 0.5) * spread_span;
        let reach = spread_span * (0.45 + moss() * 0.6);
        let rise = (height * 0.24).min(7.);
        for _ in 0..(reach * 2.) as usize {
            let t = moss() * 2. - 1.;
            let x = center + t * reach;
            let y = base_y - 1. - (1. - t*t) * rise * moss();
            let r = 0.6 + moss() * 1.2;
            c.fill_capsule(x, base_y, x + t, y, r, base, 0.88);
            c.fill_circle(x + t, y, r * 0.68, tip, 0.48 + moss() * 0.45);
        }
    }
}

fn seaweed_shell(
    c: &mut Canvas,
    x: f32,
    y: f32,
    scale: f32,
    angle: f32,
    kind: usize,
    rand: &mut impl FnMut() -> f32,
) {
    let (sin, cos) = angle.sin_cos();
    let pt = |lx: f32, ly: f32| (x + (lx * cos - ly * sin) * scale, y + (lx * sin + ly * cos) * scale);
    let alt = rand() < 0.5;
    match kind % 6 {
        // 0: Sò điệp (fluted scallop)
        0 => {
            let (out, mid, hi) = if alt {
                ([142, 68, 66], [232, 146, 134], [252, 212, 194])
            } else {
                ([138, 94, 58], [236, 190, 140], [254, 236, 204])
            };
            let (hx, hy) = pt(0.0, 2.8);
            c.fill_ellipse_rot(hx, hy, 3.6 * scale, 1.3 * scale, angle, out, 0.96);
            c.fill_ellipse_rot(hx, hy, 2.8 * scale, 0.85 * scale, angle, mid, 0.96);
            for &rib in &[-0.62_f32, -0.31, 0.0, 0.31, 0.62] {
                let (rx, ry) = pt(rib.sin() * 3.1, 2.2 - rib.cos() * 3.1);
                c.fill_ellipse_rot(rx, ry, 1.55 * scale, 3.35 * scale, angle + rib, out, 0.97);
                c.fill_ellipse_rot(rx, ry, 1.15 * scale, 2.85 * scale, angle + rib, mid, 0.97);
                let (sx, sy) = pt(rib.sin() * 4.0, 2.2 - rib.cos() * 4.0);
                c.fill_circle(sx, sy, 0.72 * scale, hi, 0.85);
            }
        }
        // 1: Sò huyết / nghêu (plump ribbed clam)
        1 => {
            let (out, mid, band, hi) = if alt {
                ([108, 70, 50], [214, 168, 130], [176, 122, 90], [246, 224, 198])
            } else {
                ([66, 76, 98], [158, 168, 192], [116, 126, 152], [220, 228, 242])
            };
            let (cx, cy) = pt(0.0, 0.0);
            c.fill_ellipse_rot(cx, cy, 5.8 * scale, 4.1 * scale, angle, out, 0.97);
            c.fill_ellipse_rot(cx, cy, 5.0 * scale, 3.4 * scale, angle, mid, 0.98);
            let (bx, by) = pt(0.0, 0.5);
            c.fill_ellipse_rot(bx, by, 3.8 * scale, 2.3 * scale, angle, band, 0.62);
            let (sx, sy) = pt(-1.2, -1.2);
            c.fill_ellipse_rot(sx, sy, 2.1 * scale, 1.0 * scale, angle - 0.2, hi, 0.86);
        }
        // 2: Ốc xoắn nón (spiral turret / conch snail)
        2 => {
            let (out, mid, hi) = if alt {
                ([110, 70, 34], [222, 168, 92], [250, 226, 168])
            } else {
                ([112, 68, 74], [218, 158, 156], [248, 222, 216])
            };
            let whorls = [
                (-3.0_f32, 1.2_f32, 2.8_f32, 3.2_f32),
                (-0.9, 0.3, 2.3, 2.7),
                (1.1, -0.5, 1.85, 2.2),
                (2.8, -1.2, 1.4, 1.7),
                (4.2, -1.8, 0.95, 1.2),
            ];
            for (lx, ly, rx, ry) in whorls {
                let (wx, wy) = pt(lx, ly);
                c.fill_ellipse_rot(wx, wy, (rx + 0.5) * scale, (ry + 0.5) * scale, angle - 0.38, out, 0.97);
                c.fill_ellipse_rot(wx, wy, rx * scale, ry * scale, angle - 0.38, mid, 0.98);
                let (hx, hy) = pt(lx - 0.3, ly - ry * 0.32);
                c.fill_circle(hx, hy, (rx * 0.42).max(0.5) * scale, hi, 0.82);
            }
            let (ax, ay) = pt(-3.8, 2.0);
            c.fill_ellipse_rot(ax, ay, 1.3 * scale, 1.8 * scale, angle - 0.25, [54, 34, 24], 0.9);
        }
        // 3: Ốc biển tròn (coiled sea snail with tiny peeking antennae)
        3 => {
            let (out, mid, swirl, hi) = if alt {
                ([102, 68, 36], [228, 186, 118], [148, 98, 52], [252, 236, 194])
            } else {
                ([38, 82, 78], [116, 178, 166], [62, 118, 110], [198, 238, 228])
            };
            // Peeking soft body and tiny antennae
            let (fx, fy) = pt(1.4, 2.5);
            c.fill_ellipse_rot(fx, fy, 4.2 * scale, 1.35 * scale, angle, [232, 212, 174], 0.92);
            let (a0x, a0y) = pt(4.2, 2.0);
            let (a1x, a1y) = pt(6.2, 0.4);
            let (a2x, a2y) = pt(5.6, 2.9);
            c.fill_capsule(a0x, a0y, a1x, a1y, 0.42 * scale, [196, 170, 134], 0.9);
            c.fill_capsule(a0x, a0y, a2x, a2y, 0.38 * scale, [196, 170, 134], 0.85);
            // Coiled round shell
            let (cx, cy) = pt(-0.6, -0.3);
            c.fill_circle(cx, cy, 4.5 * scale, out, 0.98);
            c.fill_circle(cx, cy, 3.8 * scale, mid, 0.98);
            c.fill_circle(cx - 0.4 * scale, cy + 0.2 * scale, 2.3 * scale, swirl, 0.85);
            c.fill_circle(cx - 0.5 * scale, cy + 0.2 * scale, 1.45 * scale, mid, 0.95);
            c.fill_circle(cx - 0.6 * scale, cy + 0.2 * scale, 0.72 * scale, out, 0.92);
            let (hx, hy) = pt(-2.1, -1.9);
            c.fill_circle(hx, hy, 1.05 * scale, hi, 0.88);
        }
        // 4: Vẹm biển bám đôi (glossy blue-black mussel pair)
        4 => {
            let out = [22, 30, 50];
            let mid = if alt { [46, 62, 98] } else { [54, 74, 102] };
            let sheen = [156, 202, 224];
            for &(ox, oy, rot, len) in &[(-1.6_f32, 0.2_f32, -0.45_f32, 5.2_f32), (1.8, 0.5, 0.35, 4.4)] {
                let (mx, my) = pt(ox, oy);
                c.fill_ellipse_rot(mx, my, (len + 0.55) * scale, 2.55 * scale, angle + rot, out, 0.98);
                c.fill_ellipse_rot(mx, my, len * scale, 2.0 * scale, angle + rot, mid, 0.98);
                let (hx, hy) = pt(ox - 0.5, oy - 0.6);
                c.fill_ellipse_rot(hx, hy, (len * 0.52) * scale, 0.65 * scale, angle + rot, sheen, 0.78);
            }
        }
        // 5: Hà biển (barnacle cluster)
        _ => {
            let out = [96, 102, 96];
            let mid = [218, 216, 200];
            let hi = [246, 244, 232];
            let hole = [36, 44, 52];
            for &(bx, by, r) in &[(-2.2_f32, 0.6_f32, 2.3_f32), (1.3, 0.8, 2.7), (-0.2, -1.5, 1.9)] {
                let (px, py) = pt(bx, by);
                c.fill_circle(px, py, (r + 0.45) * scale, out, 0.96);
                c.fill_circle(px, py, r * scale, mid, 0.97);
                c.fill_circle(px - r * 0.25 * scale, py - r * 0.25 * scale, r * 0.52 * scale, hi, 0.85);
                c.fill_circle(px, py - r * 0.1 * scale, r * 0.36 * scale, hole, 0.92);
            }
        }
    }
}

fn seaweed_bottom_pebbles(c: &mut Canvas, span: i32, rand: &mut impl FnMut() -> f32) {
    // Organic scattered riverbed stones and pebbles along the bottom floor.
    let palettes: [([u8; 3], [u8; 3], [u8; 3]); 4] = [
        ([34, 68, 74], [74, 118, 114], [156, 192, 174]),  // sea-teal stone
        ([58, 56, 52], [116, 108, 96], [192, 182, 162]),  // warm river grey-beige
        ([44, 60, 78], [92, 114, 134], [174, 196, 210]),  // cool slate blue-grey
        ([68, 58, 48], [134, 116, 94], [212, 194, 164]),  // sandy ochre pebble
    ];
    let mut x = 8.0 + rand() * 14.0;
    while x < span as f32 - 8.0 {
        let cluster = 2 + (rand() * 4.0) as usize;
        for _ in 0..cluster {
            if x >= span as f32 - 6.0 { break; }
            let (out, mid, hi) = palettes[(rand() * palettes.len() as f32) as usize % palettes.len()];
            let r = 2.2 + rand() * 4.4;
            let aspect = 1.35 + rand() * 0.55;
            let y = (WIDTH - 2) as f32 - rand() * 5.2;
            let tilt = (rand() - 0.5) * 0.45;
            c.fill_ellipse_rot(x, y, r * aspect + 0.5, r + 0.45, tilt, out, 0.96);
            c.fill_ellipse_rot(x - 0.3, y - 0.4, r * aspect * 0.82, r * 0.78, tilt, mid, 0.96);
            c.fill_ellipse_rot(
                x - r * 0.35,
                y - r * 0.48,
                (r * aspect * 0.36).max(0.9),
                (r * 0.30).max(0.6),
                tilt,
                hi,
                0.76,
            );
            // Tiny mossy cap on some larger stones.
            if r > 4.4 && rand() < 0.45 {
                c.fill_ellipse_rot(x + 0.5, y - r * 0.58, r * 0.72, r * 0.28, tilt, [54, 124, 74], 0.78);
            }
            x += r * aspect * (1.1 + rand() * 1.15);
        }
        x += 12.0 + rand() * 38.0;
    }
}

fn seaweed_horizontal(c: &mut Canvas, span: i32, bottom: bool) {
    let mut rand = seaweed_rng(7919 + 997 * bottom as u32);
    if bottom {
        seaweed_bottom_pebbles(c, span, &mut rand);
    }
    let mut cursor = (28. + 42. * rand()).min(span as f32 * 0.45);
    while cursor < span as f32 - 28. {
        // Organic patches of 1..=3 overlapping clumps with varied heights, then wider open gaps.
        let patch = if rand() < 0.32 { 1 } else if rand() < 0.76 { 2 } else { 3 };
        let mut x = cursor;
        let patch_start = x;
        for k in 0..patch {
            if x >= span as f32 - 24. { break; }
            let scale = if k == 0 {
                (if bottom { 0.85 } else { 0.78 }) + rand() * 0.36
            } else {
                (if bottom { 0.50 } else { 0.52 }) + rand() * 0.44
            };
            let height = (scale * (28. + 22. * rand())).min(if bottom { 51. } else { 48. });
            // Bottom edge shows full upright clumps; top edge shows the lower portion of upright clumps.
            let base_y = if bottom {
                (WIDTH - 2) as f32 - rand() * 1.5
            } else {
                (height * (0.36 + rand() * 0.20)).clamp(10., 25.)
            };
            seaweed_upright_clump(c, x, base_y, height, bottom, &mut rand);
            x += 22. + rand() * 28.;
        }
        // Tuck shells/snails beside the seaweed patch.
        if rand() < 0.76 {
            let side_dir = if rand() < 0.5 { -1.0 } else { 1.0 };
            let sx = if side_dir < 0.0 { patch_start - 11. - rand() * 11. } else { x - 5. + rand() * 12. };
            if sx > 16. && sx < span as f32 - 16. {
                let kind = (rand() * 6.0) as usize;
                let (sy, sc, ang) = if bottom {
                    ((WIDTH - 7) as f32 - rand() * 4.5, 1.25 + rand() * 0.48, (rand() - 0.5) * 0.42)
                } else {
                    (11.0 + rand() * 9.0, 0.92 + rand() * 0.36, (rand() - 0.5) * 0.55)
                };
                seaweed_shell(c, sx, sy, sc, ang, kind, &mut rand);
            }
        }
        let gap = 68. + rand() * 145.;
        if bottom && gap > 96. && x + gap * 0.5 < span as f32 - 24. {
            let mx = x + gap * (0.32 + rand() * 0.36);
            if gap > 135. {
                seaweed_upright_clump(c, mx, (WIDTH - 2) as f32, 13. + rand() * 8., true, &mut rand);
            }
            if rand() < 0.84 {
                let sx = mx + (rand() - 0.5) * 28.0;
                if sx > 18. && sx < span as f32 - 18. {
                    let kind = (rand() * 6.0) as usize;
                    seaweed_shell(c, sx, (WIDTH - 7) as f32 - rand() * 4.0, 1.22 + rand() * 0.50, (rand() - 0.5) * 0.42, kind, &mut rand);
                }
            }
        }
        cursor = x + gap;
    }
}

fn seaweed_side(c: &mut Canvas, span: i32, right: bool) {
    let mut rand = seaweed_rng(7919 + 173 + 997 * right as u32);
    let mut cursor = (66. + 52. * rand()).min(span as f32 * 0.45);
    while cursor < span as f32 - 52. {
        let patch = if rand() < 0.40 { 1 } else if rand() < 0.82 { 2 } else { 3 };
        let mut y = cursor;
        for k in 0..patch {
            if y >= span as f32 - 48. { break; }
            let scale = if k == 0 { 0.78 + rand() * 0.34 } else { 0.48 + rand() * 0.42 };
            let height = (scale * (28. + 20. * rand())).min(46.);
            // Centered near the screen edge (x ≈ 0) so upright clumps rise vertically with ~1/2 visible.
            let cx = -3.0 + rand() * 6.0;
            seaweed_upright_clump(c, cx, y, height, false, &mut rand);
            y += 18. + rand() * 22.;
        }
        let gap = 76. + rand() * 150.;
        // Shells, sea snails, mussels, and barnacles clinging along the vertical screen edge between patches.
        if rand() < 0.85 {
            let count = if gap > 140. && rand() < 0.55 { 2 } else { 1 };
            for m in 0..count {
                let frac = if count == 1 { 0.35 + rand() * 0.35 } else { 0.25 + m as f32 * 0.42 + rand() * 0.14 };
                let sy = y + gap * frac;
                if sy < span as f32 - 44. {
                    let kind = (rand() * 6.0) as usize;
                    let sx = 6.5 + rand() * 6.0;
                    let ang = std::f32::consts::FRAC_PI_2 + (rand() - 0.5) * 0.55;
                    seaweed_shell(c, sx, sy, 1.10 + rand() * 0.44, ang, kind, &mut rand);
                }
            }
        }
        cursor = y + gap;
    }
}

fn seaweed_window_ledge(c: &mut Canvas, span: i32, avail_h: i32) {
    let mut rand = seaweed_rng(7919 + 523);
    let fit = ((avail_h - 4) as f32 / 50.).clamp(0.28, 1.0);
    let mut cursor = (24. + 38. * rand()).min(span as f32 * 0.45);
    while cursor < span as f32 - 24. {
        let patch = if rand() < 0.34 { 1 } else if rand() < 0.78 { 2 } else { 3 };
        let mut x = cursor;
        for k in 0..patch {
            if x >= span as f32 - 20. { break; }
            let scale = fit * if k == 0 { 0.80 + rand() * 0.30 } else { 0.48 + rand() * 0.40 };
            let height = (scale * (28. + 20. * rand())).min((avail_h - 3).max(8) as f32);
            seaweed_upright_clump(c, x, (avail_h - 2) as f32, height, false, &mut rand);
            x += 20. + rand() * 26.;
        }
        let gap = 64. + rand() * 140.;
        if avail_h >= 18 && rand() < 0.80 {
            let sx = x + gap * (0.25 + rand() * 0.45);
            if sx < span as f32 - 18. {
                let kind = (rand() * 6.0) as usize;
                let sc = ((1.02 + rand() * 0.42) * fit.clamp(0.58, 1.0)).min((avail_h - 4) as f32 / 11.0);
                seaweed_shell(c, sx, (avail_h - 6).max(4) as f32, sc, (rand() - 0.5) * 0.42, kind, &mut rand);
            }
        }
        cursor = x + gap;
    }
}

fn seaweed_seam(c: &mut Canvas, span: i32, alternate: bool, seed: u32) {
    // Clinging seaweed for seams between windows and window side edges.
    let mut rand = seaweed_rng(seed);
    let scale = ((c.w - 2) as f32 / 50.).clamp(0.22, 1.0);
    let mut center = if alternate {
        (32. + 42. * rand()).min(span as f32 * 0.5)
    } else {
        // Offset start so side-window clinging tufts weave between the monitor border's upright clumps.
        (36. + 38. * rand()).min(span as f32 * 0.5)
    };
    while center < span as f32 - 28. {
        if alternate { c.flip_x = !c.flip_x; }
        let height = scale * (24. + 25. * rand());
        let lean = 16. * rand() - 8.;
        seaweed_fronds(c, (1., center), true, height, 9. + rand() * 7., lean, &mut rand);
        for i in 0..4 {
            let y = center - 14. + i as f32 * 9. + rand() * 4.;
            let r = (1.6 + rand() * 2.4) * (0.55 + 0.45 * scale);
            c.fill_ellipse_rot(1., y, r, r * 1.55, 0.2, [24, 76, 68], 0.92);
            c.fill_ellipse_rot(1.4, y - 0.4, r * 0.68, r * 1.15, 0.2, [60, 130, 92], 0.86);
        }
        let step = if alternate { 48. + rand() * 105. } else { 72. + rand() * 135. };
        if rand() < 0.76 && center + step * 0.5 < span as f32 - 18. {
            let kind = (rand() * 6.0) as usize;
            let sc = ((0.78 + rand() * 0.40) * (0.55 + 0.45 * scale)).min((c.w as f32 - 2.0) / 11.0);
            let sx = (4.0 + rand() * 3.2).min((c.w as f32 - 4.0).max(3.0));
            let sy = center + step * (0.35 + rand() * 0.30);
            seaweed_shell(c, sx, sy, sc, std::f32::consts::FRAC_PI_2 + (rand() - 0.5) * 0.5, kind, &mut rand);
        }
        center += step;
    }
}

fn render_strip(buf: &mut [u8], height: i32, right: bool, style: Style, side: bool, missing_decorations: &[usize]) {
    let mut canvas = Canvas::new(buf, WIDTH, height, right);
    if style == Style::Seaweed { return seaweed_side(&mut canvas, height, right); }
    if style == Style::Graveyard { return graveyard_side(&mut canvas, height, right); }
    if style == Style::Meadow { return meadow_side(&mut canvas, height, right); }
    if style == Style::Cyberpunk { return cyberpunk_side(&mut canvas, height, right); }
    if style == Style::Farm { return farm_side(&mut canvas, height, right); }
    if style == Style::Space { return space_side(&mut canvas, height, right); }
    if style == Style::Snow { return snow_side(&mut canvas, height, right); }
    if style == Style::Beach { return beach_side(&mut canvas, height, right); }
    let (outline, base, light) = style.colors();
    let bark = style.is_trunk();
    let hemp = style == Style::Hemp;
    let mossy = style == Style::Mossy;
    let radius = if mossy { 5.2 } else if hemp { 3.5 } else { 3.1 };

    for (index, y) in (16..height).step_by(if bark { 83 } else { 31 }).enumerate() {
        if hemp {
            break;
        }
        let y = y as f32;
        let x = stem(style, y);
        let tip = twig_tip(style, index);
        let dx = tip.0 - x;
        let bend = (x + dx * 0.61, y - 7.0);
        if bark {
            let seed = index * 5 + index / 4 * 3 + usize::from(right) * 2 + usize::from(!side);
            let count = 1 + ((seed as u32 + 1).wrapping_mul(0x85ebca6b) >> 30);
            let lateral = count - u32::from(index > 0);
            for (width, color) in [(2.9, outline), (1.9, base)] {
                let radius = width * EDGE_STROKE_SCALE;
                line(&mut canvas, (x, y), bend, radius, color);
                line(&mut canvas, bend, tip, radius * 0.66, color);
                if lateral >= 1 {
                    line(&mut canvas, bend, (bend.0 + 7.0, bend.1 - 2.0), radius * 0.48, color);
                }
            }
            if lateral >= 1 {
                branch_leaf(&mut canvas, (bend.0 + 10.0, bend.1 - 1.0), 0.24, seed);
            }
            if lateral >= 2 {
                branch_leaf(&mut canvas, (bend.0 - 2.0, bend.1 - 5.0), -1.92, seed + 2);
            }
            if lateral >= 3 {
                branch_leaf(&mut canvas, (bend.0 + 3.0, bend.1 + 4.0), 0.95, seed + 1);
            }
            if lateral >= 4 {
                branch_leaf(&mut canvas, (tip.0 + 7.0, tip.1 - 5.0), -0.62, seed + 4);
            }
            if index > 0 && !missing_decorations.contains(&index) {
                branch_leaf(&mut canvas, tip, -0.88, seed + 3);
            }
        } else {
            line(&mut canvas, (x, y), bend, 1.25 * EDGE_STROKE_SCALE, base);
            let angle = (-10.0_f32).atan2(dx);
            let has_flower = style == Style::Flowering && index % 3 == 1;
            let missing = missing_decorations.contains(&index);
            if has_flower || !missing {
                canvas.fill_ellipse_rot(tip.0, tip.1, 9.0, 4.1, angle, outline, 1.0);
                canvas.fill_ellipse_rot(tip.0, tip.1, 7.8, 3.25, angle, light, 1.0);
            }
            line(&mut canvas, bend, tip, 0.62 * EDGE_STROKE_SCALE, base);
            if has_flower && !missing {
                flower(&mut canvas, tip, 0.0, index);
            }
        }
    }

    if mossy { ivy(&mut canvas, height, false); }
    for (offset, width, color) in [(0.0, radius, outline), (0.0, radius - 1.05, base), (-1.4, 0.82, light)] {
        let offset = offset * EDGE_STROKE_SCALE;
        let width = width * EDGE_STROKE_SCALE;
        for y in (0..height).step_by(5) {
            let start = y as f32;
            let end = start + 5.0;
            line(&mut canvas, (stem(style, start) + offset, start),
                (stem(style, end) + offset, end), width, color);
        }
    }
    if bark || hemp {
        for y in (8..height).step_by(if hemp { 7 } else { 37 }) {
            let y = y as f32;
            let x = stem(style, y);
            if hemp {
                line(&mut canvas, (x - 2.6 * EDGE_STROKE_SCALE, y + 3.0), (x + 2.7 * EDGE_STROKE_SCALE, y), 0.8 * EDGE_STROKE_SCALE, light);
            } else {
                line(&mut canvas, (x + 2.2 * EDGE_STROKE_SCALE, y), (stem(style, y + 12.0) + 3.0 * EDGE_STROKE_SCALE, y + 12.0), 0.9 * EDGE_STROKE_SCALE, outline);
            }
        }
    }
    if mossy {
        for (i, y) in (5..height).step_by(41).enumerate() {
            let y = (y + (i * 13 % 17) as i32) as f32;
            let offset = if i % 3 == 0 { -1.6 } else { 1.9 };
            moss(&mut canvas, (stem(style, y) + offset, y), 1.57, i * 3);
        }
        ivy(&mut canvas, height, true);
    }
    if side {
        for row in branch_rows(height) {
            let y = row as f32;
            let root = (stem(style, y + 9.0), y + 9.0);
            let bend = (23.0, y + 3.0);
            let tip = (BRANCH_TIP, y + 3.0);
            let offshoot = (45.0, y + 12.0);
            for (radius, color) in [(3.2, outline), (2.1, base)] {
                let radius = radius * EDGE_STROKE_SCALE;
                line(&mut canvas, root, bend, radius, color);
                line(&mut canvas, bend, tip, radius, color);
                line(&mut canvas, (36.0, y + 4.0), offshoot, radius * 0.63, color);
            }
            let highlight_y = y + 3.0 - 2.0 * EDGE_STROKE_SCALE;
            line(&mut canvas, (24.0, highlight_y), (BRANCH_TIP - 2.0, highlight_y), 0.75 * EDGE_STROKE_SCALE, light);
            if bark {
                branch_leaf(&mut canvas, (offshoot.0 - 5.0, offshoot.1 + 3.0), 2.54, row as usize + usize::from(right));
                moss(&mut canvas, (24.0, y + 1.8), 0.0, row as usize);
                branch_leaf(&mut canvas, (48.0, y + 16.0), 0.98, row as usize + 3);
                for (i, length) in [11, 19, 7].into_iter().enumerate() {
                    let x = 25.0 + 3.5 * i as f32;
                    for dy in 3..length {
                        let p = (x + (dy as f32 * 0.56).sin(), y + dy as f32);
                        canvas.fill_circle(p.0, p.1, 1.05, [83, 126, 39], 1.0);
                    }
                }
            } else if style == Style::Flowering {
                canvas.fill_ellipse_rot(offshoot.0, offshoot.1, 5.5, 2.7, 0.65, outline, 1.0);
                canvas.fill_ellipse_rot(offshoot.0, offshoot.1, 4.5, 1.9, 0.65, light, 1.0);
            } else if hemp {
                for x in (27..BRANCH_TIP as i32).step_by(5) {
                    line(&mut canvas, (x as f32 - 1.0, y + 3.0 + 2.0 * EDGE_STROKE_SCALE),
                        (x as f32 + 1.0, y + 3.0 - EDGE_STROKE_SCALE), 0.55 * EDGE_STROKE_SCALE, light);
                }
            }
        }
        let (ax, ay) = SWING_ANCHOR;
        let fork = (stem(style, ay + 11.0), ay + 11.0);
        line(&mut canvas, fork, (ax, ay), 3.35 * EDGE_STROKE_SCALE, outline);
        line(&mut canvas, fork, (ax, ay), 2.0 * EDGE_STROKE_SCALE, base);
        canvas.fill_circle(ax, ay, 3.8, outline, 1.0);
        canvas.fill_circle(ax, ay, 2.6, light, 1.0);
    }
}

pub fn render_edge_swing(buf: &mut [u8], style: Style, anchor: Point, grip: Point) {
    let mut canvas = Canvas::new(buf, SWING_WIDTH, SWING_HEIGHT, false);
    let (outline, base, light) = style.colors();
    let midpoint = (anchor.0 * 0.48 + grip.0 * 0.52, (anchor.1 + grip.1) * 0.5);
    line(&mut canvas, anchor, grip, 2.3, outline);
    line(&mut canvas, anchor, grip, 1.3, base);
    line(&mut canvas, (anchor.0 - 0.5, anchor.1), (grip.0 - 0.5, grip.1), 0.58, light);
    if style == Style::Flowering {
        canvas.fill_ellipse_rot(midpoint.0 + 3.3, midpoint.1, 4.7, 2.25, -0.52, light, 1.0);
    }
    line(&mut canvas, (grip.0 - 4.4, grip.1), (grip.0 + 4.4, grip.1), 2.05, outline);
    line(&mut canvas, (grip.0 - 4.4, grip.1), (grip.0 + 4.4, grip.1), 0.95, light);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seam_junctions_connect_only_the_three_visible_arms() {
        use crate::edge::{add_seam_junctions, seaweed_strips, SeaweedKind::Junction};
        use crate::win32::RECT;
        let work = RECT { left: 0, top: 0, right: 1000, bottom: 1000 };
        for (gap_x, gap_y) in [(0, 0), (8, 8), (17, 17), (24, 24), (64, 64), (63, 9), (2, 47)] {
            for transpose in [false, true] {
                for mirror in [false, true] {
                    let windows = [
                        RECT { right: 460, ..work },
                        RECT { left: 460 + gap_x, bottom: 460, ..work },
                        RECT { left: 460 + gap_x, top: 460 + gap_y, ..work },
                    ].map(|mut w| {
                        if mirror { (w.left, w.right) = (1000 - w.right, 1000 - w.left); }
                        if transpose { (w.left, w.top, w.right, w.bottom) = (w.top, w.left, w.bottom, w.right); }
                        w
                    });
                    let mut strips = seaweed_strips(work, &windows);
                    let count = strips.len();
                    add_seam_junctions(&mut strips);
                    assert_eq!(strips.len(), count + 1);
                    let (Junction { up, down, left, right }, rect) = strips[count] else { panic!() };
                    assert_eq!([up > 0, down > 0, left > 0, right > 0],
                        [!transpose || mirror, !transpose || !mirror, transpose || mirror, transpose || !mirror]);
                    let (w, h) = (rect.width(), rect.height());
                    let mut pixels = vec![0; (w * h * 4) as usize];
                    for (style, _, _) in Style::OPTIONS {
                        if !style.uses_window_strips() || style.is_cloud_bed() { continue; }
                        render_seam_junction(&mut pixels, w, h, style, [up, down, left, right]);
                        let alpha = |x, y| pixels[((y * w + x) * 4 + 3) as usize];
                        for gy in 460..460 + gap_y {
                            for gx in 460..460 + gap_x {
                                let gx = if mirror { 999 - gx } else { gx };
                                let (gx, gy) = if transpose { (gy, gx) } else { (gx, gy) };
                                assert_eq!(alpha(gx - rect.left, gy - rect.top), 255, "{style:?} {gap_x}x{gap_y} at {gx},{gy}");
                            }
                        }
                        for dy in -up..=down { assert!(alpha(w / 2, h / 2 + dy) > 0); }
                        for dx in -left..=right { assert!(alpha(w / 2 + dx, h / 2) > 0); }
                    }
                }
            }
        }
    }

    #[test]
    fn all_styles_fit_narrow_and_wide_gaps() {
        for (style, _, _) in Style::OPTIONS.into_iter().filter(|s| s.0 != Style::Off) {
            for width in [16, 21, 35, 91] {
                let mut pixels = vec![0; (width * 540 * 4) as usize];
                render_tree(&mut pixels, width, 540, style);
                for row in pixels.chunks_exact(width as usize * 4).skip(14) {
                    assert!(row.chunks_exact(4).any(|pixel| pixel[3] > 100));
                }
            }
        }
    }

    #[test]
    fn ropes_and_vines_fit_horizontal_gaps() {
        for style in [Style::Hemp, Style::Flowering] {
            let mut pixels = vec![0; (800 * crate::edge::LINK_HEIGHT * 4) as usize];
            render_link(&mut pixels, 800, style, 120, &[]);
            for x in 0..800 {
                assert!((0..crate::edge::LINK_HEIGHT).any(|y| pixels[((y * 800 + x) * 4 + 3) as usize] > 100));
            }
        }
    }

    #[test]
    fn mossy_tree_forms_continuous_links() {
        {
            let style = Style::Mossy;
            let width = 800;
            let mut pixels = vec![0; (WIDTH * width * 4) as usize];
            render_link(&mut pixels, width, style, 0, &[]);
            let mut thin = vec![0; (crate::edge::LINK_HEIGHT * width * 4) as usize];
            render_link(&mut thin, width, style, 120, &[]);
            let ink = |buf: &[u8]| buf.chunks_exact(4).map(|p| p[3] as usize).sum::<usize>();
            assert!(ink(&thin) < ink(&pixels));
            for x in 18..width - 19 {
                assert!((0..crate::edge::LINK_HEIGHT).any(|y| thin[((y * width + x) * 4 + 3) as usize] > 100));
            }
            for x in 18..width - 19 {
                assert!((0..WIDTH).any(|y| pixels[((y * width + x) * 4 + 3) as usize] > 100));
            }
        }
    }

    #[test]
    fn mossy_trunk_keeps_ivy_when_a_leaf_falls() {
        let mut full = vec![0; (WIDTH * 560 * 4) as usize];
        let mut missing = full.clone();
        render_edge(&mut full, 560, false, Style::Mossy, &[]);
        render_edge(&mut missing, 560, false, Style::Mossy, &[1]);
        assert!(full != missing);
        assert_eq!(&full[120 * WIDTH as usize * 4..], &missing[120 * WIDTH as usize * 4..]);
    }

    #[test]
    fn top_vine_hides_only_the_flower_that_fell() {
        let width = 350;
        let mut full = vec![0; (width * WIDTH * 4) as usize];
        let mut missing = full.clone();
        render_top_edge(&mut full, width, Style::Flowering, &[]);
        render_top_edge(&mut missing, width, Style::Flowering, &[1]);

        let (depth, x) = twig_tip(Style::Flowering, 1);
        let pixel = ((depth.round() as i32 * width + x.round() as i32) * 4) as usize;
        assert_ne!(&full[pixel..pixel + 4], &missing[pixel..pixel + 4]);
        let (depth, x) = twig_tip(Style::Flowering, 4);
        let neighbor = ((depth.round() as i32 * width + x.round() as i32) * 4) as usize;
        assert_eq!(&full[neighbor..neighbor + 4], &missing[neighbor..neighbor + 4]);
        render_top_edge(&mut missing, width, Style::Flowering, &[]);
        assert_eq!(full, missing);
    }

    #[test]
    fn seaweed_edges_orient_upright_and_only_seams_cling() {
        let w = 640;
        let h = 400;
        let mut top = vec![0; (w * WIDTH * 4) as usize];
        let mut bottom = vec![0; (w * WIDTH * 4) as usize];
        let mut left = vec![0; (WIDTH * h * 4) as usize];
        let mut right = vec![0; (WIDTH * h * 4) as usize];
        let mut seam = vec![0; (28 * 240 * 4) as usize];

        render_top_edge(&mut top, w, Style::Seaweed, &[]);
        render_horizontal_edge(&mut bottom, w, Style::Seaweed, &[], true);
        render_edge(&mut left, h, false, Style::Seaweed, &[]);
        render_edge(&mut right, h, true, Style::Seaweed, &[]);
        render_seaweed_seam(&mut seam, 28, 240);

        let alpha = |buf: &[u8], stride: i32, x: i32, y: i32| buf[((y * stride + x) * 4 + 3) as usize];
        // Top edge: upright blades clipped at y = 0, bottom portion visible below, nothing near y = WIDTH - 1.
        assert!((0..w).any(|x| alpha(&top, w, x, 0) > 100));
        assert!((0..w).all(|x| alpha(&top, w, x, WIDTH - 1) == 0));
        // Bottom edge: rooted near y = WIDTH - 2 and growing upward.
        assert!((0..w).any(|x| alpha(&bottom, w, x, WIDTH - 2) > 100));
        // Side edges: upright half-clumps clipped at x = 0 (left) and x = WIDTH - 1 (right).
        assert!((0..h).any(|y| alpha(&left, WIDTH, 0, y) > 100));
        assert!((0..h).any(|y| alpha(&right, WIDTH, WIDTH - 1, y) > 100));
        // Seam: clings to both left and right edges of the gap.
        assert!((0..240).any(|y| alpha(&seam, 28, 1, y) > 100));
        assert!((0..240).any(|y| alpha(&seam, 28, 26, y) > 100));

        // Horizontal seam: sized to fit height and clings to both upper and lower edges.
        let mut h_seam = vec![0; (320 * 24 * 4) as usize];
        render_seaweed_horizontal_seam(&mut h_seam, 320, 24);
        assert!((0..320).any(|x| alpha(&h_seam, 320, x, 1) > 100));
        assert!((0..320).any(|x| alpha(&h_seam, 320, x, 22) > 100));

        // Floating window top ledge: upright seaweed rooted on the window's top edge.
        let mut ledge = vec![0; (320 * 40 * 4) as usize];
        render_seaweed_window_top(&mut ledge, 320, 40, false);
        assert!((0..320).any(|x| alpha(&ledge, 320, x, 38) > 100));

        // Side window clinging strip: rooted on the window edge.
        let mut side_win = vec![0; (24 * 240 * 4) as usize];
        render_seaweed_side_window(&mut side_win, 24, 240, true);
        assert!((0..240).any(|y| alpha(&side_win, 24, 22, y) > 100));

        // Animated bubbles: different timestamps produce different frames on vertical strips.
        let bubbles = seaweed_bubbles_for_strip(WIDTH, h, None, Some(false), false);
        assert!(!bubbles.is_empty());
        let mut f0 = left.clone();
        let mut f1 = left.clone();
        draw_seaweed_bubbles(&mut f0, WIDTH, h, &bubbles, 0.0, Style::Seaweed);
        draw_seaweed_bubbles(&mut f1, WIDTH, h, &bubbles, 0.6, Style::Seaweed);
        assert_ne!(f0, f1);

        // Graveyard border renders tombstones on bottom, sides, and horizontal seams.
        let mut gy_bot = vec![0; (w * WIDTH * 4) as usize];
        render_horizontal_edge(&mut gy_bot, w, Style::Graveyard, &[], true);
        assert!((0..w).any(|x| alpha(&gy_bot, w, x, WIDTH - 6) > 100));
        let mut gy_side = vec![0; (WIDTH * h * 4) as usize];
        render_edge(&mut gy_side, h, false, Style::Graveyard, &[]);
        assert!((0..h).any(|y| alpha(&gy_side, WIDTH, 4, y) > 100));

        // Meadow border renders grass on bottom and zig-zag stairs on vertical edges.
        let mut md_bot = vec![0; (w * WIDTH * 4) as usize];
        render_horizontal_edge(&mut md_bot, w, Style::Meadow, &[], true);
        assert!((0..w).any(|x| alpha(&md_bot, w, x, WIDTH - 5) > 100));
        let mut md_side = vec![0; (WIDTH * h * 4) as usize];
        render_edge(&mut md_side, h, false, Style::Meadow, &[]);
        assert!((0..h).any(|y| alpha(&md_side, WIDTH, 15, y) > 100));
    }

    #[test]
    fn cloud_bed_junctions_stay_opaque_in_every_direction_and_z_order() {
        use crate::edge::{cloud_bed_strips, SeaweedKind::*};
        use crate::win32::RECT;
        let work = RECT { left: 0, top: 0, right: 600, bottom: 600 };
        for (gx, gy) in [(1, 7), (24, 17), (140, 96)] {
            for transpose in [false, true] {
                for mirror in [false, true] {
                    let mut windows = [
                        RECT { right: 220, ..work },
                        RECT { left: 220 + gx, bottom: 220, ..work },
                        RECT { left: 220 + gx, top: 220 + gy, ..work },
                    ];
                    let transform = |mut w: RECT| {
                        if mirror { (w.left, w.right) = (600 - w.right, 600 - w.left); }
                        if transpose { (w.left, w.top, w.right, w.bottom) = (w.top, w.left, w.bottom, w.right); }
                        w
                    };
                    let gap = transform(RECT { left: 220, right: 220 + gx, top: 220, bottom: 220 + gy });
                    for order in 0..6 {
                        windows.swap(0, 1 + order % 2);
                        let strips = cloud_bed_strips(work, &windows.map(transform));
                        let regions: Vec<_> = strips.iter().map(|&(_, r)| SnowCloudRegion::from_strip(r, work)).collect();
                        for style in [Style::Beach, Style::Snow] {
                            let mut alpha = vec![0; (gx * gy) as usize];
                            for (i, &(kind, r)) in strips.iter().enumerate() {
                                let (w, h) = (r.width(), r.height());
                                if r.left >= gap.right || r.right <= gap.left || r.top >= gap.bottom || r.bottom <= gap.top { continue; }
                                let mut buf = vec![0; (w * h * 4) as usize];
                                match (style, kind) {
                                    (Style::Snow, _) => { render_snow_cloud_strip(&mut buf, &regions, i, None); }
                                    (_, HorizontalSeam) => render_beach_horizontal_seam(&mut buf, w, h),
                                    (_, VerticalSeam) => render_beach_seam(&mut buf, w, h),
                                    _ => continue,
                                }
                                for y in gap.top.max(r.top)..gap.bottom.min(r.bottom) {
                                    for x in gap.left.max(r.left)..gap.right.min(r.right) {
                                        let a = &mut alpha[((y - gap.top) * gap.width() + x - gap.left) as usize];
                                        *a = (*a).max(buf[(((y - r.top) * w + x - r.left) * 4 + 3) as usize]);
                                    }
                                }
                            }
                            assert!(alpha.iter().all(|&a| a == 255), "{style:?} {gap:?} {order} {:?}", alpha.iter().min());
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn snow_cloud_strips_blend_seamlessly_without_overlap_or_square_ends() {
        use crate::win32::RECT;
        let work = RECT { left: 0, right: 1200, top: 0, bottom: 800 };
        let vert = RECT { left: 490, right: 530, top: 100, bottom: 410 };
        let horiz = RECT { left: 200, right: 800, top: 390, bottom: 430 };
        let regions = vec![
            SnowCloudRegion::from_strip(vert, work),
            SnowCloudRegion::from_strip(horiz, work),
        ];

        let mut v_buf = vec![0u8; (vert.width() * vert.height() * 4) as usize];
        let mut h_buf = vec![0u8; (horiz.width() * horiz.height() * 4) as usize];
        render_snow_cloud_strip(&mut v_buf, &regions, 0, None);
        render_snow_cloud_strip(&mut h_buf, &regions, 1, None);

        let alpha = |buf: &[u8], w: i32, x: i32, y: i32| buf[((y * w + x) * 4 + 3) as usize];

        // 1. Overlapping pixels belong exclusively to the first strip (no double-painted overlap).
        for gy in 390..410 {
            for gx in 490..530 {
                let ha = alpha(&h_buf, horiz.width(), gx - horiz.left, gy - horiz.top);
                assert_eq!(ha, 0, "second strip must not paint overlapped pixel ({gx}, {gy})");
            }
        }

        // 2. Junction center is solid opaque snow (seamless T-junction, no dark border between strips).
        assert_eq!(alpha(&v_buf, vert.width(), 510 - vert.left, 400 - vert.top), 255);
        assert_eq!(alpha(&h_buf, horiz.width(), 530 - horiz.left, 405 - horiz.top), 255);

        // 3. Open ends round off smoothly: extreme outer corners of the strip rect are transparent.
        assert_eq!(alpha(&v_buf, vert.width(), 0, 0), 0);
        assert_eq!(alpha(&v_buf, vert.width(), vert.width() - 1, 0), 0);
        assert_eq!(alpha(&h_buf, horiz.width(), 0, 0), 0);
        assert_eq!(alpha(&h_buf, horiz.width(), horiz.width() - 1, horiz.height() - 1), 0);

        // 4. T-junction between 1 tall left window and 2 stacked right windows has NO hole!
        let left_w = RECT { left: 20, right: 500, top: 20, bottom: 760 };
        let top_r = RECT { left: 520, right: 1180, top: 20, bottom: 380 };
        let bot_r = RECT { left: 520, right: 1180, top: 400, bottom: 760 };
        let strips = crate::edge::cloud_bed_strips(work, &[left_w, top_r, bot_r]);
        let tj_regions: Vec<_> = strips
            .iter()
            .map(|&(_, r)| SnowCloudRegion::from_strip(r, work))
            .collect();
        let mut tj_bufs: Vec<Vec<u8>> = tj_regions
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let mut b = vec![0u8; (r.rect.width() * r.rect.height() * 4) as usize];
                render_snow_cloud_strip(&mut b, &tj_regions, i, None);
                b
            })
            .collect();
        // Every pixel inside the T-junction square [500..520] x [380..400] must be opaque snow.
        for gy in 380..400 {
            for gx in 500..520 {
                let mut painted = 0u8;
                for (r, b) in tj_regions.iter().zip(tj_bufs.iter_mut()) {
                    if gx >= r.rect.left && gx < r.rect.right && gy >= r.rect.top && gy < r.rect.bottom {
                        let a = alpha(b, r.rect.width(), gx - r.rect.left, gy - r.rect.top);
                        if a > 0 {
                            assert_eq!(painted, 0, "duplicate paint at ({gx}, {gy})");
                            painted = a;
                        }
                    }
                }
                assert_eq!(painted, 255, "T-junction hole at ({gx}, {gy})");
            }
        }
    }
}
