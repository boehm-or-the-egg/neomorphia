//! The Neomorphia shadow baker: the four heights (tokens/tokens.json `height`) as premultiplied RGBA nine-slice
//! pictures, made once at start-up. Pure Rust, no dependencies, no UI-toolkit types: drop the file into any crate.
//!
//! For renderers without a cheap runtime blur (Slint's software renderer, embedded targets, immediate-mode GUIs),
//! every soft shadow is a picture. The blur is three box passes per axis (a Gaussian within about 3 %), so all
//! pictures bake in well under 10 ms. A picture is the
//! smallest box that shows both corners (body = `2 * radius + 2`), so a nine-slice stretches its two-pixel
//! middle across any element size. The error of stretching a narrow body is the lost horizontal blur mass at
//! the centre column, 3 % at worst for the island pair.
//!
//! Outer shadows are cut out under the body (as CSS does), so a translucent element shows no shadow through
//! itself. Inset shadows are the blurred inverse of the shifted body, clipped to the body.

/// One shadow of a CSS list.
#[derive(Clone, Copy, Debug)]
pub struct Layer {
    pub dx: f32,
    pub dy: f32,
    /// CSS blur radius; the Gaussian sigma is half of it.
    pub blur: f32,
    /// Red, green, blue in 0..255 and alpha in 0..1.
    pub rgba: [f32; 4],
}

/// What to bake: the layers in CSS order (the first one is painted on top).
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub radius: u32,
    pub inset: bool,
    pub layers: &'static [Layer],
}

/// A baked picture.
#[derive(Clone, Debug)]
pub struct Baked {
    pub width: u32,
    pub height: u32,
    /// Nine-slice size in picture pixels.
    pub slice: u32,
    /// How far the picture reaches beyond the element it belongs to (0 for inset overlays).
    pub reach: u32,
    /// Premultiplied RGBA8, row-major.
    pub rgba: Vec<u8>,
}

const fn l(dx: f32, dy: f32, blur: f32, r: f32, g: f32, b: f32, a: f32) -> Layer {
    Layer { dx, dy, blur, rgba: [r, g, b, a] }
}

// grammar/03-depth.md: one pair, lit top-left and shaded bottom-right, at three heights plus the same pair inset.
// Shade colour (150, 155, 162). tokens/tokens.json is the source of every number; keep the two in step.
const WHITE: [f32; 3] = [255.0, 255.0, 255.0];
const SHADE: [f32; 3] = [150.0, 155.0, 162.0];
/// (dx, dy, blur, alpha) of one shadow layer.
type Lay = (f32, f32, f32, f32);
const fn white(t: Lay) -> Layer {
    l(t.0, t.1, t.2, WHITE[0], WHITE[1], WHITE[2], t.3)
}
const fn shade(t: Lay) -> Layer {
    l(t.0, t.1, t.2, SHADE[0], SHADE[1], SHADE[2], t.3)
}
const fn pair(light: Lay, dark: Lay) -> [Layer; 2] {
    [white(light), shade(dark)]
}
const fn inset_pair(dark: Lay, light: Lay) -> [Layer; 2] {
    [shade(dark), white(light)]
}
const LOW: [Layer; 2] = pair((-2.0, -2.0, 5.0, 0.85), (2.0, 3.0, 7.0, 0.30));
const LIFT: [Layer; 2] = pair((-4.0, -4.0, 10.0, 0.85), (4.0, 6.0, 13.0, 0.32));
const RAISED: [Layer; 2] = pair((-8.0, -8.0, 20.0, 0.80), (8.0, 10.0, 22.0, 0.28));
const INSET: [Layer; 2] = inset_pair((2.0, 2.0, 5.0, 0.30), (-2.0, -2.0, 4.0, 0.85));

/// Islands, the hero object's body, popovers (16 px): `raised`.
pub const ISLAND: Spec = Spec { radius: 16, inset: false, layers: &RAISED };
/// An island that recedes: the `low` pair.
pub const RECEDE: Spec = Spec { radius: 16, inset: false, layers: &LOW };
/// A cell at rest (8 px): `low`.
pub const CELL: Spec = Spec { radius: 8, inset: false, layers: &LOW };
/// A selected cell: `lift`.
pub const CELL_LIFT: Spec = Spec { radius: 8, inset: false, layers: &LIFT };
/// A cell pressed in: `inset`.
pub const CELL_IN: Spec = Spec { radius: 8, inset: true, layers: &INSET };
/// Chips and raised controls (8 px): `low`.
pub const CONTROL: Spec = Spec { radius: 8, inset: false, layers: &LOW };
/// The selected segment of a segmented control (5 px): `low`.
pub const SEGMENT: Spec = Spec { radius: 5, inset: false, layers: &LOW };
/// Wells, tracks and channels (8 px): `inset`.
pub const WELL: Spec = Spec { radius: 8, inset: true, layers: &INSET };
/// A knob (12 px): `low`.
pub const KNOB: Spec = Spec { radius: 12, inset: false, layers: &LOW };

/// Every picture the Slint adapter's `Shadows` global expects, by its property name.
pub const ALL: [(&str, Spec); 9] = [
    ("island", ISLAND),
    ("recede", RECEDE),
    ("cell", CELL),
    ("cell-lift", CELL_LIFT),
    ("cell-in", CELL_IN),
    ("control", CONTROL),
    ("segment", SEGMENT),
    ("well", WELL),
    ("knob", KNOB),
];

fn reach_of(spec: &Spec) -> f32 {
    spec.layers.iter().map(|y| y.dx.abs().max(y.dy.abs()) + 1.5 * y.blur).fold(0.0, f32::max)
}

/// Coverage of a rounded rectangle at the centre of pixel (`x`, `y`), antialiased over one pixel.
fn cover(x: f32, y: f32, cx: f32, cy: f32, half: f32, r: f32) -> f32 {
    let qx = (x + 0.5 - cx).abs() - (half - r);
    let qy = (y + 0.5 - cy).abs() - (half - r);
    let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
    (0.5 - d).clamp(0.0, 1.0)
}

/// Widths of three successive box blurs that approximate a Gaussian of `sigma` (Kutskir's construction).
fn box_sizes(sigma: f32) -> [usize; 3] {
    let ideal = (12.0 * sigma * sigma / 3.0 + 1.0).sqrt();
    let mut wl = ideal.floor() as usize;
    if wl.is_multiple_of(2) {
        wl = wl.saturating_sub(1);
    }
    let wl = wl.max(1);
    let wu = wl + 2;
    let wlf = wl as f32;
    let m = ((12.0 * sigma * sigma - 3.0 * wlf * wlf - 12.0 * wlf - 9.0) / (-4.0 * wlf - 4.0)).round().clamp(0.0, 3.0) as usize;
    [if m > 0 { wl } else { wu }, if m > 1 { wl } else { wu }, if m > 2 { wl } else { wu }]
}

/// One box blur pass along rows (`vertical == false`) or columns, zero outside the canvas.
fn box_pass(src: &[f32], dst: &mut [f32], n: usize, r: usize, vertical: bool) {
    let norm = 1.0 / (2 * r + 1) as f32;
    let mut pre = vec![0.0f32; n + 1];
    for line in 0..n {
        for i in 0..n {
            let v = if vertical { src[i * n + line] } else { src[line * n + i] };
            pre[i + 1] = pre[i] + v;
        }
        for i in 0..n {
            let hi = (i + r + 1).min(n);
            let lo = i.saturating_sub(r);
            let v = (pre[hi] - pre[lo]) * norm;
            if vertical {
                dst[i * n + line] = v;
            } else {
                dst[line * n + i] = v;
            }
        }
    }
}

/// Gaussian blur as three box blurs in each direction, zero outside the canvas.
fn blur(src: &[f32], n: usize, sigma: f32) -> Vec<f32> {
    if sigma <= 0.01 {
        return src.to_vec();
    }
    let mut a = src.to_vec();
    let mut b = vec![0.0f32; n * n];
    for w in box_sizes(sigma) {
        let r = w / 2;
        box_pass(&a, &mut b, n, r, false);
        box_pass(&b, &mut a, n, r, true);
    }
    a
}

/// Bake one spec.
pub fn bake(spec: &Spec) -> Baked {
    let r = spec.radius as f32;
    let reach = reach_of(spec).ceil() as u32;
    // The picture: outer = body plus reach on every side; inset = the body itself.
    let slice = if spec.inset { spec.radius.max(reach) } else { reach + spec.radius };
    let body = if spec.inset { 2 * slice + 2 } else { 2 * spec.radius + 2 } as usize;
    let margin = if spec.inset { reach as usize + 2 } else { reach as usize };
    let n = body + 2 * margin;
    let c = n as f32 / 2.0;
    let half = body as f32 / 2.0;

    // premultiplied accumulator, painted bottom to top: the CSS list reversed
    let mut acc = vec![[0.0f32; 4]; n * n];
    for layer in spec.layers.iter().rev() {
        let mut mask = vec![0.0f32; n * n];
        for y in 0..n {
            for x in 0..n {
                mask[y * n + x] = cover(x as f32, y as f32, c + layer.dx, c + layer.dy, half, r);
            }
        }
        let soft = blur(&mask, n, layer.blur / 2.0);
        for y in 0..n {
            for x in 0..n {
                let body_cover = cover(x as f32, y as f32, c, c, half, r);
                let m = soft[y * n + x];
                let a = if spec.inset { (1.0 - m) * body_cover } else { m * (1.0 - body_cover) } * layer.rgba[3];
                let src = [layer.rgba[0] / 255.0 * a, layer.rgba[1] / 255.0 * a, layer.rgba[2] / 255.0 * a, a];
                let dst = &mut acc[y * n + x];
                for i in 0..4 {
                    dst[i] = src[i] + dst[i] * (1.0 - a);
                }
            }
        }
    }

    // crop: outer keeps the whole canvas; inset keeps the body
    let (x0, size) = if spec.inset { (margin, body) } else { (0, n) };
    let mut rgba = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let p = acc[(y + x0) * n + (x + x0)];
            for v in p {
                rgba.push((v.clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
    }
    Baked { width: size as u32, height: size as u32, slice, reach: if spec.inset { 0 } else { reach }, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn px(b: &Baked, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * b.width + x) * 4) as usize;
        [b.rgba[i], b.rgba[i + 1], b.rgba[i + 2], b.rgba[i + 3]]
    }

    #[test]
    fn outer_size_and_slice_follow_the_spec() {
        let b = bake(&CELL);
        // reach = max(2 + 1.5 * 5, 3 + 1.5 * 7) = 13.5 -> 14
        assert_eq!(b.reach, 14);
        assert_eq!(b.slice, 14 + 8);
        assert_eq!(b.width, 2 * 8 + 2 + 2 * 14);
        assert_eq!(b.rgba.len(), (b.width * b.height * 4) as usize);
    }

    #[test]
    fn the_light_comes_from_the_top_left() {
        let b = bake(&ISLAND);
        let mid = b.width / 2;
        let e = b.reach;
        // just outside the left edge, and just outside the right edge, at mid height
        let left = px(&b, e - 3, mid);
        let right = px(&b, b.width - e + 2, mid);
        // left: white highlight (bright, alpha well above 0); right: dark shadow (darker than the highlight)
        assert!(left[3] > 40, "highlight alpha {}", left[3]);
        assert!(right[3] > 40, "shadow alpha {}", right[3]);
        let left_luma = f32::from(left[0]) / f32::from(left[3]);
        let right_luma = f32::from(right[0]) / f32::from(right[3]);
        assert!(left_luma > right_luma + 0.15, "left {left_luma} right {right_luma}");
    }

    #[test]
    fn outer_shadows_are_cut_out_under_the_body() {
        let b = bake(&ISLAND);
        let c = b.width / 2;
        assert_eq!(px(&b, c, c)[3], 0);
    }

    #[test]
    fn outer_shadow_fades_to_nothing_at_the_edge_of_the_picture() {
        for spec in [ISLAND, RECEDE, CELL, CELL_LIFT, KNOB] {
            let b = bake(&spec);
            let mid = b.width / 2;
            for (x, y) in [(0, mid), (mid, 0), (b.width - 1, mid), (mid, b.height - 1)] {
                assert!(px(&b, x, y)[3] <= 6, "{spec:?} edge alpha {}", px(&b, x, y)[3]);
            }
        }
    }

    #[test]
    fn inset_darkens_the_top_left_and_lights_the_bottom_right() {
        let b = bake(&WELL);
        let mid = b.width / 2;
        let top = px(&b, mid, 2);
        let bottom = px(&b, mid, b.height - 3);
        assert!(top[3] > 20 && bottom[3] > 20, "{top:?} {bottom:?}");
        let top_luma = f32::from(top[0]) / f32::from(top[3]);
        let bottom_luma = f32::from(bottom[0]) / f32::from(bottom[3]);
        assert!(bottom_luma > top_luma + 0.15);
        // the centre of an inset overlay stays clear
        assert_eq!(px(&b, mid, mid)[3], 0);
        assert_eq!(b.reach, 0);
        assert!(b.slice >= 8);
    }

    #[test]
    fn a_body_of_two_slices_fits_the_smallest_element() {
        // the smallest well is 24 px high and the smallest cell 30 px: both are at least two slices
        assert!(2 * bake(&WELL).slice <= 24);
        assert!(2 * bake(&CELL_IN).slice <= 30);
        assert!(2 * (bake(&CELL).slice - bake(&CELL).reach) <= 30);
    }
}
