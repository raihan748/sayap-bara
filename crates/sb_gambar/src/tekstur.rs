//! Tekstur yang dibuat kode: derau umum dan rincian permukaan.
use sb_kontrak::hash2;
use sb_kontrak::hitung::{campur, halus};
use std::f32::consts::TAU;

/// Lapisan rincian: R terang, GB kemiringan, A tinggi. Warnanya diberi oleh shader.
pub const LAPIS: usize = 10;
pub const RUMPUT: usize = 0;
pub const BATU: usize = 1;
pub const TANAH: usize = 2;
pub const HUTAN: usize = 3;
pub const SAWAH: usize = 4;
/// Sisik naga dan genteng.
pub const SISIK: usize = 5;
pub const KAYU: usize = 6;
pub const JERAMI: usize = 7;
/// Ukiran kayu dan pahatan batu; terangnya bertingkat tiga: dasar, bidang, dan garis emas.
pub const UKIRAN: usize = 8;
/// Kain tenun ikat; u menjauh dari palang atau tiangnya.
pub const TENUN: usize = 9;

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

/// Rumput: ribuan helai kecil yang ditumpuk, bukan titik-titik yang berjajar.
fn helai() -> Vec<f32> {
    let mut t = vec![0.0f32; N * N];
    let mut r = sb_kontrak::Acak::baru(61);
    for k in 0..5200 {
        let (mut x, mut y) = (r.f() * N as f32, r.f() * N as f32);
        let a = r.antara(-1.1, 1.1) + if r.f() < 0.25 { 1.6 } else { 0.0 };
        let (panjang, dasar) = (r.antara(9.0, 24.0), 0.10 + 0.42 * k as f32 / 5200.0 + 0.2 * r.f());
        let n = panjang as usize;
        for i in 0..n {
            let q = i as f32 / n as f32;
            let lengkung = a + q * 0.7 * (a * 3.0).sin();
            x += lengkung.sin();
            y += lengkung.cos();
            let h = dasar + 0.32 * q;
            for (dx, turun) in [(0, 0.0), (1, 0.10)] {
                let p = &mut t[(y as i32).rem_euclid(N as i32) as usize * N + (x as i32 + dx).rem_euclid(N as i32) as usize];
                *p = p.max(h - turun);
            }
        }
    }
    t
}

pub fn rinci() -> Vec<u8> {
    let peta = |f: &dyn Fn(f32, f32) -> f32| -> Vec<f32> { (0..N * N).map(|k| f((k % N) as f32 / N as f32, (k / N) as f32 / N as f32)).collect() };
    let mut d = Vec::with_capacity(N * N * 4 * LAPIS);
    d.extend(rangkai(&helai(), 2.6, |h| 0.20 + h * 1.0));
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
    // sawah: helai padi yang tumbuh dalam barisan
    let h = helai();
    let t = peta(&|u, v| {
        let k = (v * N as f32) as usize * N + (u * N as f32) as usize;
        let baris = 0.5 + 0.5 * ((u * 14.0 + (sambung(u, v, 9, 51) - 0.5) * 0.7) * TAU).cos();
        h[k] * (0.55 + 0.45 * baris) + 0.12 * lapis(u, v, 16, 2, 54)
    });
    d.extend(rangkai(&t, 2.4, |h| 0.30 + h * 0.95));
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
    // papan kayu tegak dengan serat memanjang
    let t = peta(&|u, v| {
        let x = u * 5.0;
        let papan = x.floor();
        let tepi = halus(0.0, 0.07, (x - papan).min(1.0 - (x - papan)));
        let serat = sambung(u + 0.004 * (v * TAU * 2.0 + papan).sin(), v, 64, 61) * 0.6 + sambung(u, v, 8, 62) * 0.4;
        tepi * (0.55 + 0.25 * hash2(papan as i32 % 5, 63) + 0.2 * serat)
    });
    d.extend(rangkai(&t, 4.0, |h| 0.30 + h * 0.95));
    // jerami dan ijuk: helaian rebah yang bertumpuk
    let t = peta(&|u, v| {
        let baris = (v * 6.0 + sambung(u, v, 16, 71) * 0.35).fract();
        let helai = lapis(u * 3.0, v * 0.5, 32, 2, 72);
        0.45 * baris + 0.55 * helai
    });
    d.extend(rangkai(&t, 4.5, |h| 0.35 + h * 0.95));
    d.extend(rangkai(&peta(&ukiran), 5.0, |h| h));
    d.extend(rangkai(&peta(&tenun), 0.6, |h| h));
    d
}

/// Sulur berpilin di dalam bingkai belah ketupat, dua kali dua ragam per ubin.
fn ukiran(u: f32, v: f32) -> f32 {
    let (a, b) = (u * 2.0, v * 2.0);
    let (x, y) = ((a.fract() - 0.5) * 2.0, (b.fract() - 0.5) * 2.0);
    let cermin = if (a.floor() + b.floor()) as i32 & 1 == 0 { 1.0 } else { -1.0 };
    let r = x.hypot(y);
    let pilin = (y.atan2(x * cermin) + (r + 0.05).ln() * 4.2).cos();
    let dalam = halus(0.90, 0.80, r);
    let sulur = halus(-0.05, 0.45, pilin) * dalam;
    let garis = halus(0.62, 0.92, pilin) * dalam * halus(0.06, 0.16, r);
    // kelopak kecil di sudut dan bingkai di tepi
    let sudut = (1.0 - x.abs()) + (1.0 - y.abs());
    let kelopak = halus(0.52, 0.44, sudut);
    let inti = halus(0.24, 0.16, sudut);
    let bingkai = halus(0.93, 0.97, x.abs().max(y.abs()));
    (0.12 + 0.42 * sulur.max(kelopak).max(bingkai) + 0.42 * garis.max(inti)).min(1.0)
}

/// Jalur melintang: garis, belah ketupat berundak, dan kait, dengan tepi ikat yang sedikit goyah.
fn tenun(u: f32, v: f32) -> f32 {
    let k = 64.0;
    let goyah = (hash2((v * k) as i32, 5) - 0.5) * 0.012;
    let (p, q) = (((u + goyah) * k).floor() / k, (v * k).floor() / k);
    let belah = |awal: f32, lebar: f32, n: f32| {
        let (x, y) = (((q * n).fract() - 0.5).abs() * 2.0, ((p - awal) / lebar - 0.5).abs() * 2.0);
        x + y
    };
    let garis = |a: f32, b: f32| p >= a && p < b;
    if garis(0.02, 0.05) || garis(0.44, 0.47) || garis(0.94, 0.97) {
        return 1.0;
    }
    if garis(0.07, 0.10) || garis(0.39, 0.42) || garis(0.49, 0.52) || garis(0.89, 0.92) {
        return 0.12;
    }
    let (d, lebar) = if garis(0.10, 0.39) { (belah(0.10, 0.29, 4.0), 0.0) } else if garis(0.52, 0.89) { (belah(0.52, 0.37, 2.0), 1.0) } else { return 0.5 };
    match d {
        d if d < 0.22 => 1.0,
        d if d < 0.48 => 0.12,
        d if d < 0.72 => 1.0 - 0.5 * lebar,
        d if d < 0.94 => 0.5 + 0.5 * lebar,
        d if d > 1.62 => 0.95,
        _ => 0.5,
    }
}

pub const SISI: usize = N;
