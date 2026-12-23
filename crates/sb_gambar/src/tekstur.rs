//! Tekstur yang dibuat kode: derau umum dan rincian permukaan.
use sb_kontrak::hash2;
use sb_kontrak::hitung::{campur, halus};
use std::f32::consts::TAU;

/// Lapisan rincian: R terang, GB kemiringan, A tinggi. Warnanya diberi oleh shader.
pub const LAPIS: usize = 6;
pub const RUMPUT: usize = 0;
pub const BATU: usize = 1;
pub const TANAH: usize = 2;
pub const HUTAN: usize = 3;
pub const SAWAH: usize = 4;
pub const SISIK: usize = 5;

const N: usize = 256;

/// Derau halus yang tepinya bersambung. `f` banyak petak di satu sisi.
fn sambung(u: f32, v: f32, f: i32, benih: i32) -> f32 {
    let (x, y) = (u * f as f32, v * f as f32);
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let h = |i: i32, j: i32| hash2(i.rem_euclid(f) + benih * 131, j.rem_euclid(f) + benih * 57);
    let (i, j) = (xi as i32, yi as i32);
    campur(campur(h(i, j), h(i + 1, j), fx), campur(h(i, j + 1), h(i + 1, j + 1), fx), fy)
}

fn lapis(u: f32, v: f32, mut f: i32, oktaf: u32, benih: i32) -> f32 {
    let (mut s, mut a, mut total) = (0.0, 0.5, 0.0);
    for k in 0..oktaf {
        s += a * sambung(u, v, f, benih + k as i32);
        total += a;
        f *= 2;
        a *= 0.5;
    }
    s / total
}

/// Jarak ke titik acak terdekat di kisi `f`×`f`, dan nomor titik itu.
fn sel(u: f32, v: f32, f: i32, benih: i32) -> (f32, f32) {
    let (x, y) = (u * f as f32, v * f as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let mut dekat = (9.0f32, 0.0);
    for b in -1..=1 {
        for a in -1..=1 {
            let (p, q) = ((i + a).rem_euclid(f) + benih * 97, (j + b).rem_euclid(f) + benih * 41);
            let (cx, cy) = ((i + a) as f32 + 0.15 + 0.7 * hash2(p, q), (j + b) as f32 + 0.15 + 0.7 * hash2(q + 7, p + 3));
            let d = (x - cx).hypot(y - cy);
            if d < dekat.0 {
                dekat = (d, hash2(p + 11, q + 19));
            }
        }
    }
    dekat
}

/// Empat derau berbeda kerapatan, dipakai untuk warna besar, awan tipis, dan ombak.
pub fn derau() -> Vec<u8> {
    let mut d = vec![0u8; N * N * 4];
    for j in 0..N {
        for i in 0..N {
            let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
            let q = (j * N + i) * 4;
            let k = |x: f32| (halus(0.12, 0.88, x) * 255.0) as u8;
            d[q] = k(lapis(u, v, 4, 5, 1));
            d[q + 1] = k(lapis(u, v, 8, 5, 9));
            d[q + 2] = k(lapis(u, v, 16, 4, 17));
            d[q + 3] = k(1.0 - (lapis(u, v, 6, 5, 25) * 2.0 - 1.0).abs() * 1.7);
        }
    }
    d
}

/// Riak air: RG kemiringan, B tinggi.
pub fn riak() -> Vec<u8> {
    const G: [(f32, f32, f32, f32); 7] =
        [(1.0, 2.0, 1.0, 0.0), (3.0, 1.0, 0.6, 1.0), (-2.0, 3.0, 0.55, 2.0), (4.0, 3.0, 0.4, 4.0), (-5.0, 2.0, 0.35, 5.0), (6.0, -5.0, 0.22, 3.0), (3.0, 8.0, 0.2, 1.4)];
    let t: Vec<f32> = (0..N * N)
        .map(|k| {
            let (u, v) = ((k % N) as f32 / N as f32, (k / N) as f32 / N as f32);
            let g = lapis(u, v, 4, 3, 33) * 1.4;
            G.iter().map(|&(a, b, f, p)| f * (0.5 + 0.5 * ((a * u + b * v) * TAU + p + g).sin()).powf(1.7)).sum::<f32>() * 0.3
        })
        .collect();
    rangkai(&t, 6.0, |h| h)
}

/// Ubah medan tinggi menjadi terang, kemiringan, dan tinggi.
fn rangkai(t: &[f32], kuat: f32, terang: impl Fn(f32) -> f32) -> Vec<u8> {
    let mut d = vec![0u8; N * N * 4];
    for j in 0..N {
        for i in 0..N {
            let at = |a: usize, b: usize| t[(b % N) * N + a % N];
            let gx = (at(i + N - 1, j) - at(i + 1, j)) * kuat;
            let gy = (at(i, j + N - 1) - at(i, j + 1)) * kuat;
            let l = 1.0 / (gx * gx + gy * gy + 1.0).sqrt();
            let q = (j * N + i) * 4;
            let h = at(i, j);
            for (k, v) in [terang(h), gx * l * 0.5 + 0.5, gy * l * 0.5 + 0.5, h].into_iter().enumerate() {
                d[q + k] = (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    d
}

pub fn rinci() -> Vec<u8> {
    let peta = |f: &dyn Fn(f32, f32) -> f32| -> Vec<f32> { (0..N * N).map(|k| f((k % N) as f32 / N as f32, (k / N) as f32 / N as f32)).collect() };
    let mut d = Vec::with_capacity(N * N * 4 * LAPIS);
    // rumput: rumpun kecil di atas gumpalan besar
    let t = peta(&|u, v| {
        let rumpun = 1.0 - sel(u, v, 22, 3).0;
        0.30 * lapis(u, v, 6, 3, 2) + 0.38 * rumpun.max(0.0) + 0.34 * lapis(u, v, 48, 2, 5)
    });
    d.extend(rangkai(&t, 5.0, |h| 0.28 + h * 0.95));
    // batu: retakan bersudut di atas lapisan
    let t = peta(&|u, v| {
        let w = lapis(u, v, 4, 3, 41) * 0.16;
        let (a, na) = sel(u + w, v * 1.0 + w, 7, 4);
        let (b, nb) = sel(u - w, v + w, 17, 6);
        0.42 * (1.0 - a).max(0.0) + 0.16 * na + 0.18 * (1.0 - b).max(0.0) + 0.08 * nb + 0.24 * lapis(u, v, 12, 4, 8)
    });
    d.extend(rangkai(&t, 7.0, |h| 0.22 + h * 1.05));
    // tanah: kerikil jarang
    let t = peta(&|u, v| {
        let (a, na) = sel(u, v, 30, 12);
        0.5 * lapis(u, v, 8, 5, 13) + if na > 0.72 { 0.4 * halus(0.42, 0.12, a) } else { 0.0 } + 0.14
    });
    d.extend(rangkai(&t, 4.0, |h| 0.45 + h * 0.75));
    // lantai hutan: serasah dan semak
    let t = peta(&|u, v| {
        let (a, na) = sel(u, v, 13, 21);
        let (b, _) = sel(u, v, 34, 22);
        0.45 * (1.0 - a).max(0.0) * (0.5 + na * 0.5) + 0.3 * (1.0 - b).max(0.0) + 0.25 * lapis(u, v, 24, 3, 23)
    });
    d.extend(rangkai(&t, 6.0, |h| 0.18 + h * 1.2));
    // sawah: barisan rumpun padi
    let t = peta(&|u, v| {
        let (x, y) = (u * 20.0 + (sambung(u, v, 10, 51) - 0.5) * 0.35, v * 20.0 + (sambung(u, v, 10, 52) - 0.5) * 0.35);
        let (fx, fy) = (x - x.floor() - 0.5, y - y.floor() - 0.5);
        halus(0.52, 0.05, fx.hypot(fy)) * (0.75 + 0.25 * sambung(u, v, 20, 53)) + 0.15 * lapis(u, v, 32, 2, 54)
    });
    d.extend(rangkai(&t, 5.0, |h| 0.25 + h * 0.9));
    // sisik bertumpuk seperti genteng, untuk kulit naga dan atap
    let t = peta(&|u, v| {
        let n = 8.0;
        let mut atas = 0.0f32;
        for r in -1..=n as i32 {
            for c in -1..=n as i32 {
                let (cx, cy) = ((c as f32 + if r & 1 == 1 { 1.0 } else { 0.5 }) / n, (r as f32 + 0.2) / n);
                let (dx, dy) = (u - cx - (u - cx).round(), v - cy - (v - cy).round());
                let (ax, ay) = (dx * n * 1.02, dy * n);
                let q = ax.hypot(if ay > 0.0 { ay * 0.78 } else { ay * 2.2 });
                if q < 0.82 {
                    atas = atas.max((1.0 - (q / 0.82).powi(3)) * 0.55 + (ay + 0.3) * 0.28 + 0.1);
                }
            }
        }
        atas
    });
    d.extend(rangkai(&t, 3.4, |h| 0.45 + h * 0.8));
    d
}

pub const SISI: usize = N;
