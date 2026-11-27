#[path = "../../../adapters/rust/bake.rs"]
mod bake;

use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Image, Rgb8Pixel, Rgba8Pixel, SharedPixelBuffer};

slint::include_modules!();

struct Offscreen {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for Offscreen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
}

fn nine(b: &bake::Baked) -> Nine {
    let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&b.rgba, b.width, b.height);
    Nine { img: Image::from_rgba8_premultiplied(buf), s: b.slice as i32, e: b.reach as i32 }
}

fn fill_shadows(ui: &Demo) {
    let s = ui.global::<Shadows>();
    let t0 = std::time::Instant::now();
    for (name, spec) in bake::ALL {
        let n = nine(&bake::bake(&spec));
        match name {
            "island" => s.set_island(n),
            "recede" => s.set_recede(n),
            "cell" => s.set_cell(n),
            "cell-lift" => s.set_cell_lift(n),
            "cell-in" => s.set_cell_in(n),
            "control" => s.set_control(n),
            "segment" => s.set_segment(n),
            "well" => s.set_well(n),
            "knob" => s.set_knob(n),
            other => panic!("unknown shadow {other}"),
        }
    }
    println!("baked {} pictures in {:.1} ms", bake::ALL.len(), t0.elapsed().as_secs_f64() * 1e3);
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

/// RGB8 to PNG with stored (uncompressed) deflate blocks.
fn png(rgb: &[u8], w: u32, h: u32) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) as usize * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w as usize * 3..(y + 1) * w as usize * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() {
        z.push(u8::from(i + 1 == chunks.len()));
        let len = c.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw {
        a = (a + u32::from(v)) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn main() {
    let out_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../reference");
    std::fs::create_dir_all(&out_dir).expect("out dir");
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Offscreen { window: window.clone() })).expect("platform");
    let ui = Demo::new().expect("demo");
    fill_shadows(&ui);
    ui.show().expect("show");
    for (scale, name) in [(1.0f32, "slint-demo.png"), (2.0, "slint-demo@2x.png")] {
        window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
        let (w, h) = ((1200.0 * scale) as u32, (760.0 * scale) as u32);
        window.set_size(slint::PhysicalSize::new(w, h));
        // let animations settle
        let t0 = std::time::Instant::now();
        while t0.elapsed() < std::time::Duration::from_millis(300) {
            slint::platform::update_timers_and_animations();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        slint::platform::update_timers_and_animations();
        let mut buf = vec![Rgb8Pixel::new(0, 0, 0); (w * h) as usize];
        window.request_redraw();
        window.draw_if_needed(|r| {
            r.render(&mut buf, w as usize);
        });
        let rgb: Vec<u8> = buf.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        std::fs::write(out_dir.join(name), png(&rgb, w, h)).expect("write");
        println!("{name} {w}x{h}");
    }
}
