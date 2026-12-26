use crate::pose::FacePose;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u32>,
}

impl Frame {
    pub fn new(width: u32, height: u32, fill: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; (width * height) as usize],
        }
    }

    pub fn checksum(&self) -> u64 {
        self.pixels.iter().fold(0xcbf29ce484222325, |hash, pixel| {
            hash.wrapping_mul(0x100000001b3) ^ u64::from(*pixel)
        })
    }

    pub fn encode_png(&self) -> io::Result<Vec<u8>> {
        let mut rgba = Vec::with_capacity(self.pixels.len() * 4);
        for pixel in &self.pixels {
            rgba.push(((pixel >> 16) & 0xff) as u8);
            rgba.push(((pixel >> 8) & 0xff) as u8);
            rgba.push((pixel & 0xff) as u8);
            rgba.push(255);
        }
        let image = image::RgbaImage::from_raw(self.width, self.height, rgba).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "frame buffer size mismatch")
        })?;
        let mut bytes = Vec::new();
        image
            .write_to(
                &mut std::io::Cursor::new(&mut bytes),
                image::ImageFormat::Png,
            )
            .map_err(io::Error::other)?;
        Ok(bytes)
    }

    pub fn write_ppm(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut file = File::create(path)?;
        write!(file, "P6\n{} {}\n255\n", self.width, self.height)?;
        for pixel in &self.pixels {
            let rgb = [
                ((pixel >> 16) & 0xff) as u8,
                ((pixel >> 8) & 0xff) as u8,
                (pixel & 0xff) as u8,
            ];
            file.write_all(&rgb)?;
        }
        Ok(())
    }
}

pub fn render_face(pose: &FacePose, width: u32, height: u32) -> Frame {
    let mut frame = Frame::new(width, height, rgb(16, 16, 24));
    let cx = width as f32 * 0.5;
    let cy = height as f32 * 0.52;
    draw_head(&mut frame, pose, cx, cy);
    draw_features(&mut frame, pose, cx, cy);
    draw_caption(&mut frame, pose);
    frame
}

fn draw_head(frame: &mut Frame, pose: &FacePose, cx: f32, cy: f32) {
    let stacks = 28;
    let slices = 36;
    let mut verts = Vec::with_capacity(((stacks + 1) * (slices + 1)) as usize);
    for i in 0..=stacks {
        let v = i as f32 / stacks as f32;
        let phi = v * std::f32::consts::PI;
        for j in 0..=slices {
            let u = j as f32 / slices as f32;
            let theta = u * std::f32::consts::TAU;
            let x = phi.sin() * theta.cos() * 0.92;
            let y = phi.cos() * 1.12;
            let z = phi.sin() * theta.sin() * 0.86;
            verts.push(transform(Vec3 { x, y, z }, pose));
        }
    }
    let light = normalize(Vec3 {
        x: -0.35,
        y: 0.55,
        z: 0.75,
    });
    for i in 0..stacks {
        for j in 0..slices {
            let i0 = (i * (slices + 1) + j) as usize;
            let i1 = i0 + 1;
            let i2 = i0 + (slices + 1) as usize;
            let i3 = i2 + 1;
            fill_triangle(frame, verts[i0], verts[i2], verts[i1], light, cx, cy);
            fill_triangle(frame, verts[i1], verts[i2], verts[i3], light, cx, cy);
        }
    }
}

fn draw_features(frame: &mut Frame, pose: &FacePose, cx: f32, cy: f32) {
    let left = project_face_point(-0.28, 0.18, 0.78, pose, cx, cy, frame);
    let right = project_face_point(0.28, 0.18, 0.78, pose, cx, cy, frame);
    draw_eye(frame, left, pose.eye_left, pose.gaze_x, pose.gaze_y, pose);
    draw_eye(frame, right, pose.eye_right, pose.gaze_x, pose.gaze_y, pose);
    if matches!(
        pose.expression.as_deref(),
        Some("expression.angry") | Some("expression.sad")
    ) {
        draw_brow(frame, left, pose, true);
        draw_brow(frame, right, pose, false);
    }
    if pose.expression.as_deref() == Some("expression.shy") {
        fill_ellipse(
            frame,
            left.0 - 18.0,
            left.1 + 28.0,
            16.0,
            8.0,
            rgb(214, 120, 120),
        );
        fill_ellipse(
            frame,
            right.0 + 18.0,
            right.1 + 28.0,
            16.0,
            8.0,
            rgb(214, 120, 120),
        );
    }
    let mouth = project_face_point(0.0, -0.32, 0.8, pose, cx, cy, frame);
    draw_mouth(frame, mouth, pose);
}

fn draw_eye(
    frame: &mut Frame,
    center: (f32, f32),
    open: f32,
    gaze_x: f32,
    gaze_y: f32,
    pose: &FacePose,
) {
    let open = open.clamp(0.0, 1.0);
    let surprised = pose.expression.as_deref() == Some("expression.surprised");
    let rx = if surprised { 26.0 } else { 22.0 };
    let ry = (if surprised { 20.0 } else { 16.0 }) * open.max(0.06);
    fill_ellipse(frame, center.0, center.1, rx, ry, rgb(245, 245, 245));
    if open > 0.12 {
        fill_ellipse(
            frame,
            center.0 + gaze_x * 8.0,
            center.1 + gaze_y * 6.0,
            7.0 * open.max(0.25),
            7.0 * open.max(0.25),
            rgb(32, 32, 36),
        );
    }
}

fn draw_brow(frame: &mut Frame, eye: (f32, f32), pose: &FacePose, left: bool) {
    let tilt = if pose.expression.as_deref() == Some("expression.angry") {
        if left {
            8.0
        } else {
            -8.0
        }
    } else if left {
        -6.0
    } else {
        6.0
    };
    for dx in -16..=16 {
        let x = eye.0 + dx as f32;
        let y = eye.1 - 22.0 + tilt * (dx as f32 / 16.0);
        put(frame, x as i32, y as i32, rgb(70, 42, 36));
        put(frame, x as i32, y as i32 + 1, rgb(70, 42, 36));
    }
}

fn draw_mouth(frame: &mut Frame, center: (f32, f32), pose: &FacePose) {
    let smile = pose.mouth_form.max(0.0)
        + if pose.expression.as_deref() == Some("expression.happy") {
            0.45
        } else {
            0.0
        };
    let frown = (-pose.mouth_form).max(0.0)
        + if pose.expression.as_deref() == Some("expression.sad") {
            0.4
        } else {
            0.0
        };
    let open = pose
        .mouth_open
        .max(pose.viseme_aa)
        .max(pose.viseme_oh * 0.75)
        .clamp(0.0, 1.0);
    let width = 28.0 + pose.viseme_ee * 10.0 - pose.viseme_ou * 8.0;
    let y_corner = center.1 + frown * 10.0 - smile * 6.0;
    let y_mid = center.1 + open * 26.0 + smile * 14.0 - frown * 12.0;
    for step in 0..=32 {
        let t = step as f32 / 32.0;
        let x = center.0 - width + t * width * 2.0;
        let y = quad(y_corner, y_mid, y_corner, t);
        put(frame, x as i32, y as i32, rgb(102, 51, 51));
        put(frame, x as i32, y as i32 + 1, rgb(102, 51, 51));
    }
    fill_ellipse(
        frame,
        center.0,
        center.1 + 4.0 + smile * 3.0,
        width * 0.85,
        5.0 + open * 18.0 + pose.viseme_oh * 6.0,
        rgb(196, 92, 92),
    );
}

fn draw_caption(frame: &mut Frame, pose: &FacePose) {
    let mouth = (pose.mouth_open.clamp(0.0, 1.0) * 180.0) as i32;
    for x in 12..220 {
        put(frame, x, 18, rgb(40, 40, 52));
    }
    for x in 12..(12 + mouth) {
        put(frame, x, 18, rgb(196, 92, 92));
    }
}

fn project_face_point(
    x: f32,
    y: f32,
    z: f32,
    pose: &FacePose,
    cx: f32,
    cy: f32,
    frame: &Frame,
) -> (f32, f32) {
    let point = transform(Vec3 { x, y, z }, pose);
    let (sx, sy, _) = project(point, frame.width, frame.height, cx, cy);
    (sx, sy)
}

fn fill_triangle(frame: &mut Frame, a: Vec3, b: Vec3, c: Vec3, light: Vec3, cx: f32, cy: f32) {
    let normal = normalize(cross(sub(b, a), sub(c, a)));
    if normal.z <= 0.02 {
        return;
    }
    let shade = (dot(normal, light).max(0.12) * 0.78 + 0.22).clamp(0.0, 1.0);
    let color = rgb(
        (242.0 * shade) as u8,
        (210.0 * shade) as u8,
        (182.0 * shade) as u8,
    );
    let pa = project(a, frame.width, frame.height, cx, cy);
    let pb = project(b, frame.width, frame.height, cx, cy);
    let pc = project(c, frame.width, frame.height, cx, cy);
    raster_triangle(frame, pa, pb, pc, color);
}

fn raster_triangle(
    frame: &mut Frame,
    a: (f32, f32, f32),
    b: (f32, f32, f32),
    c: (f32, f32, f32),
    color: u32,
) {
    let min_x = a.0.min(b.0).min(c.0).floor().max(0.0) as i32;
    let max_x = a.0.max(b.0).max(c.0).ceil().min(frame.width as f32 - 1.0) as i32;
    let min_y = a.1.min(b.1).min(c.1).floor().max(0.0) as i32;
    let max_y = a.1.max(b.1).max(c.1).ceil().min(frame.height as f32 - 1.0) as i32;
    let area = edge(a, b, c.0, c.1);
    if area.abs() < 0.001 {
        return;
    }
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = edge(b, c, px, py);
            let w1 = edge(c, a, px, py);
            let w2 = edge(a, b, px, py);
            if (w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0) {
                put(frame, x, y, color);
            }
        }
    }
}

fn fill_ellipse(frame: &mut Frame, cx: f32, cy: f32, rx: f32, ry: f32, color: u32) {
    let min_x = (cx - rx).floor() as i32;
    let max_x = (cx + rx).ceil() as i32;
    let min_y = (cy - ry).floor() as i32;
    let max_y = (cy + ry).ceil() as i32;
    let rx = rx.max(0.5);
    let ry = ry.max(0.5);
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = (x as f32 + 0.5 - cx) / rx;
            let dy = (y as f32 + 0.5 - cy) / ry;
            if dx * dx + dy * dy <= 1.0 {
                put(frame, x, y, color);
            }
        }
    }
}

fn put(frame: &mut Frame, x: i32, y: i32, color: u32) {
    if x < 0 || y < 0 || x >= frame.width as i32 || y >= frame.height as i32 {
        return;
    }
    frame.pixels[(y as u32 * frame.width + x as u32) as usize] = color;
}

fn transform(point: Vec3, pose: &FacePose) -> Vec3 {
    let yaw = pose.yaw.to_radians() * 0.7;
    let pitch = pose.pitch.to_radians() * 0.7;
    let roll = pose.roll.to_radians();
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let (sr, cr) = roll.sin_cos();
    let x1 = point.x * cy + point.z * sy;
    let z1 = -point.x * sy + point.z * cy;
    let y2 = point.y * cp - z1 * sp;
    let z2 = point.y * sp + z1 * cp;
    Vec3 {
        x: x1 * cr - y2 * sr,
        y: x1 * sr + y2 * cr,
        z: z2,
    }
}

fn project(point: Vec3, width: u32, height: u32, cx: f32, cy: f32) -> (f32, f32, f32) {
    let depth = (3.4 - point.z).max(0.4);
    let scale = (width.min(height) as f32) * 0.42 / depth * 3.4;
    let _ = height;
    (cx + point.x * scale, cy - point.y * scale, depth)
}

fn quad(a: f32, b: f32, c: f32, t: f32) -> f32 {
    let u = 1.0 - t;
    u * u * a + 2.0 * u * t * b + t * t * c
}

fn edge(a: (f32, f32, f32), b: (f32, f32, f32), x: f32, y: f32) -> f32 {
    (x - a.0) * (b.1 - a.1) - (y - a.1) * (b.0 - a.0)
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    Vec3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn normalize(v: Vec3) -> Vec3 {
    let len = dot(v, v).sqrt().max(1e-5);
    Vec3 {
        x: v.x / len,
        y: v.y / len,
        z: v.z / len,
    }
}
