//! Jurus yang mengubah medan dan menetap.
use super::pola::Cat;
use glam::{Quat, Vec3};
use sb_kontrak::hitung::{campur, halus};
use sb_kontrak::tampil::{Benda, Bola, Gambar, Papan, Sinar};
use std::f32::consts::TAU;

fn corong(c: &mut Cat, pos: Vec3, jari: f32, tinggi: f32, a: f32) {
    let putar = c.t * 7.0;
    c.taruh(Gambar::Corong { pos, jari, tinggi, putar, warna: c.w(0, 0.75 * a) });
    c.taruh(Gambar::Corong { pos, jari: jari * 0.55, tinggi: tinggi * 1.1, putar: -putar * 1.4, warna: c.w(1, 0.6 * a) });
}

/// Topan dengan seribu tebasan, lalu langit terbuka.
pub(super) fn topan(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    corong(c, p, r * 0.6 * halus(0.0, 0.3, c.f), r * 1.8, a);
    for i in 0..c.jumlah.min(48) {
        let h = c.acak(i, 0);
        let s = t * (4.0 + 3.0 * c.acak(i, 1)) + i as f32;
        let jauh = r * (0.2 + 0.55 * h);
        let q = p + Vec3::Y * r * 1.5 * h;
        c.sinar(Sinar::Cahaya, q + c.lingkar(s, jauh), q + c.lingkar(s + 0.55, jauh) + Vec3::Y * 4.0, 1.0, c.w(1, a * (0.5 + 0.5 * (t * 17.0 + i as f32).sin())));
        if i % 2 == 0 {
            c.papan(Papan::Kelopak, p + c.lingkar(-s * 0.7, jauh * 1.2) + Vec3::Y * r * h, 1.8, c.w(0, a));
        }
    }
    if c.f > 0.75 {
        let g = (c.f - 0.75) / 0.25;
        let atas = p + Vec3::Y * r * 1.8;
        c.cincin(atas, Vec3::Y, r * 1.4 * g, 8.0 * (1.0 - g), c.w(1, 1.0 - g));
        c.sinar(Sinar::Cahaya, p, atas + Vec3::Y * r, r * 0.12 * (1.0 - g), [1.0, 0.92, 0.7, 1.0 - g]);
        c.guncang(0.6 * (1.0 - g));
    }
}

/// Empat beliung dari empat penjuru menyeret semuanya ke tengah.
pub(super) fn empat_topan(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let rapat = halus(0.1, 0.9, c.f);
    let mut titik = [Vec3::ZERO; 4];
    for (i, q) in titik.iter_mut().enumerate() {
        *q = c.di_tanah(p + c.lingkar(i as f32 * TAU / 4.0 + t * (0.3 + rapat * 0.9), r * (1.0 - 0.8 * rapat)));
    }
    for (i, q) in titik.into_iter().enumerate() {
        corong(c, q, r * 0.17, r * 0.95, a);
        let lanjut = titik.get((i + 1) % 4).copied().unwrap_or(q);
        c.sinar(Sinar::Cahaya, q + Vec3::Y * 30.0, lanjut + Vec3::Y * 30.0, 1.5, c.w(1, 0.55 * a));
        for j in 0..10 {
            let jalan = (c.u * 0.8 + j as f32 / 10.0).fract();
            let luar = c.lingkar(j as f32 * 2.0 + i as f32, r * (1.0 - jalan));
            c.papan(Papan::Asap, c.di_tanah(p + luar) + Vec3::Y * (3.0 + jalan * 25.0), 2.0 + 3.0 * jalan, c.w(0, 0.5 * a));
        }
    }
    c.lantai(p, r, -t * 1.2, halus(0.0, 0.2, c.f), c.w(0, 0.6 * a));
    c.guncang(0.25 * a);
}

/// Hutan tumbuh seketika dan akar mengikat musuh.
pub(super) fn hutan(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let layu = halus(1.0, 0.9, c.f);
    for i in 0..c.jumlah.min(48) {
        let g = ((c.u - c.acak(i, 0) * 1.6) / 0.7).clamp(0.0, 1.0);
        // Melampaui sedikit lalu mantap.
        let tumbuh = (g * (1.0 + 0.6 * (1.0 - g) * 2.0)).min(1.25) * layu;
        if tumbuh <= 0.0 {
            continue;
        }
        let s = (10.0 + 18.0 * c.acak(i, 1)) * tumbuh;
        let q = c.sebar(i, r);
        c.benda(Benda::Pohon, q, Quat::from_rotation_y(c.acak(i, 2) * TAU), Vec3::splat(s), [0.3, 0.62, 0.24, 1.0], 0.15);
        if i % 3 == 0 {
            c.papan(Papan::Kunang, q + Vec3::Y * (s + (t * 2.0 + i as f32).sin() * 4.0), 1.6, c.w(1, a));
        }
    }
    let sasaran = c.sasaran;
    for s in sasaran.iter().filter(|s| s.is_finite() && s.distance(p) < r * 1.5).take(16) {
        let akar = c.di_tanah(*s);
        let ujung = akar.lerp(*s, halus(0.1, 0.35, c.f));
        c.sinar(Sinar::Benang, akar, ujung, 2.4, [0.5, 0.75, 0.25, layu]);
        c.benda(Benda::Akar, akar, Quat::from_rotation_y(s.x), Vec3::new(6.0, 4.0 + (s.y - akar.y) * 0.6, 6.0) * layu, [0.45, 0.32, 0.18, 1.0], 0.1);
        c.cincin(ujung, Vec3::Y, 5.0, 1.0, c.w(1, a));
    }
    c.lantai(p, r, t * 0.15, halus(0.0, 0.25, c.f), c.w(1, 0.55 * a));
    if c.detak(2.0) {
        c.butir(Papan::Kelopak, p + Vec3::Y * 12.0, Vec3::Y * 3.0, r * 0.8, 14, 3.0, 1.6, 2.0, c.w(1, 0.9));
    }
}

/// Candi muncul dari tanah; stupanya melayang, menghantam, lalu kembali berjaga.
pub(super) fn candi(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let bangkit = halus(0.0, 0.25, c.f) * halus(1.0, 0.92, c.f);
    let s = r * 0.5;
    c.benda(Benda::Candi, p - Vec3::Y * s * 1.6 * (1.0 - bangkit), Quat::IDENTITY, Vec3::splat(s), [0.72, 0.62, 0.48, 1.0], 0.2);
    let n = c.jumlah.clamp(1, 16);
    for i in 0..n {
        let sudut = i as f32 / n as f32 * TAU + t * 0.45;
        let fase = (c.u * 0.45 + i as f32 / n as f32).fract();
        let hantam = halus(0.7, 0.85, fase) * halus(1.0, 0.9, fase);
        let tanah = c.di_tanah(p + c.lingkar(sudut, r));
        let q = tanah + Vec3::Y * campur(campur(-12.0, 30.0, bangkit), 0.0, hantam);
        c.benda(Benda::Stupa, q, Quat::from_rotation_y(-sudut), Vec3::splat(r * 0.15), [0.8, 0.7, 0.5, 1.0], 0.35);
        c.papan(Papan::Cahaya, q + Vec3::Y * r * 0.16, 4.0, c.w(1, a));
        if (0.85..1.0).contains(&fase) {
            let g = (fase - 0.85) / 0.15;
            c.cincin(tanah + Vec3::Y, Vec3::Y, 22.0 * g, 3.0, c.w(0, 1.0 - g));
            c.guncang(0.4 * (1.0 - g));
        }
    }
    c.lantai(p, r * 1.15, t * 0.2, bangkit, c.w(0, 0.7 * a));
    c.cincin(p + Vec3::Y * s * 1.3, Vec3::Y, s * 0.5, 2.0, c.w(1, a));
    c.sinar(Sinar::Cahaya, p + Vec3::Y * s, p + Vec3::Y * s * 3.0, 3.0, c.w(1, 0.5 * a));
    if c.f < 0.25 && c.detak(8.0) {
        c.butir(Papan::Asap, p + Vec3::Y * 3.0, Vec3::Y * 10.0, s, 16, 1.8, 5.0, 4.0, [0.6, 0.5, 0.4, 0.7]);
        c.guncang(0.6);
    }
}

/// Gunung api kecil tumbuh dan terus meletus.
pub(super) fn gunung_api(c: &mut Cat) {
    let (p, r, a) = (c.pusat, c.r, c.muncul());
    let tumbuh = halus(0.0, 0.18, c.f) * halus(1.0, 0.9, c.f);
    let tinggi = r * 0.55 * tumbuh;
    for lapis in 0..4u32 {
        let l = lapis as f32 / 4.0;
        for i in 0..9u32 {
            let q = p + c.lingkar(i as f32 / 9.0 * TAU + l * 2.0, r * 0.42 * (1.0 - l)) + Vec3::Y * (tinggi * l - 3.0);
            let s = r * 0.2 * (1.0 - l * 0.5) * tumbuh.max(0.02);
            c.benda(Benda::Batu, q, Quat::from_rotation_y((i + lapis * 5) as f32), Vec3::splat(s), [0.22, 0.14, 0.12, 1.0], 0.05);
        }
    }
    let kawah = p + Vec3::Y * tinggi;
    c.bola(Bola::Surya, kawah, r * 0.12 * tumbuh, [1.0, 0.35, 0.05, 1.0]);
    c.lantai(p, r * 1.1, c.t * 0.1, tumbuh, c.w(0, 0.6 * a));
    for i in 0..c.jumlah.min(20) {
        let fase = (c.u / 1.8 + c.acak(i, 0)).fract();
        let luar = c.lingkar(c.acak(i, 1) * TAU, r * (0.35 + 0.8 * c.acak(i, 2)));
        let q = kawah + luar * fase + Vec3::Y * (r * 4.0 * fase * (1.0 - fase) - tinggi * fase * fase);
        c.benda(Benda::Batu, q, Quat::from_rotation_x(fase * 9.0), Vec3::splat(3.0 * a + 0.1), [1.0, 0.4, 0.1, a], 1.0);
        c.papan(Papan::Api, q, 5.0, c.w(0, a));
        if fase > 0.9 {
            c.cincin(c.di_tanah(p + luar) + Vec3::Y, Vec3::Y, 140.0 * (fase - 0.9), 2.5, c.w(1, (1.0 - fase) * 10.0));
        }
    }
    if c.detak(3.0) && c.f > 0.12 {
        c.butir(Papan::Api, kawah, Vec3::Y * 45.0, r * 0.12, 24, 1.8, 3.0, 25.0, c.w(1, 1.0));
        c.butir(Papan::Asap, kawah + Vec3::Y * 8.0, Vec3::Y * 16.0, r * 0.1, 8, 3.0, 9.0, -3.0, [0.25, 0.18, 0.2, 0.7]);
        c.guncang(0.35);
    }
}

/// Lentera naik berpilin, lalu sebagian melesat mencari musuh.
pub(super) fn lentera(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let sasaran = c.sasaran;
    for i in 0..c.jumlah.min(110) {
        let naik = ((c.u - c.acak(i, 0) * c.lama * 0.3) * 0.22).clamp(0.0, 1.0);
        if naik <= 0.0 {
            continue;
        }
        let dasar = p + c.lingkar(i as f32 * 2.4 + t * 0.15 + naik, r * c.acak(i, 1).sqrt());
        let mut q = c.di_tanah(dasar) + Vec3::Y * (2.0 + naik * r * (0.4 + 0.9 * c.acak(i, 2)));
        if i % 5 == 0 && !sasaran.is_empty() && c.f > 0.5 {
            let fase = (c.u * 0.8 + c.acak(i, 3)).fract();
            if let Some(s) = sasaran.get(i as usize / 5 % sasaran.len()).filter(|s| s.is_finite()) {
                let dari = q;
                q = dari.lerp(*s, fase * fase);
                c.sinar(Sinar::Cahaya, dari.lerp(*s, (fase - 0.15).max(0.0).powi(2)), q, 1.0, c.w(0, a));
            }
        }
        c.papan(Papan::Cahaya, q, 2.6, [1.0, 0.62, 0.22, 0.8 * a]);
        if i % 2 == 0 {
            c.benda(Benda::Lentera, q, Quat::from_rotation_y(i as f32 + t * 0.4), Vec3::splat(2.6 * a + 0.1), [1.0, 0.7, 0.35, a], 1.0);
        }
    }
    c.lantai(p, r, t * 0.1, halus(0.0, 0.2, c.f), c.w(0, 0.6 * a));
    c.cincin(p + Vec3::Y * 8.0, Vec3::Y, r, 1.5, c.w(1, 0.6 * a));
}

/// Taman bunga es: musuh membeku, kawan dipulihkan.
pub(super) fn taman_es(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    for i in 0..c.jumlah.min(48) {
        let g = halus(0.0, 0.8, c.u - c.acak(i, 0) * 2.0) * halus(1.0, 0.9, c.f);
        if g <= 0.0 {
            continue;
        }
        let q = c.sebar(i, r);
        let s = (4.0 + 7.0 * c.acak(i, 1)) * g;
        for daun in 0..3 {
            let putar = Quat::from_rotation_y(daun as f32 * TAU / 3.0 + i as f32) * Quat::from_rotation_x(0.55);
            c.benda(Benda::Kristal, q, putar, Vec3::new(s * 0.35, s, s * 0.35), c.w(daun, 0.85), 0.7);
        }
        c.papan(Papan::Bintang, q + Vec3::Y * s, 1.4 + (t * 3.0 + i as f32).sin(), c.w(1, a));
    }
    let sasaran = c.sasaran;
    for s in sasaran.iter().filter(|s| s.is_finite() && s.distance(p) < r * 1.5).take(12) {
        c.bola(Bola::Es, *s, 6.0 * halus(0.1, 0.3, c.f), c.w(0, 0.55 * a));
    }
    c.lantai(p, r, -t * 0.12, halus(0.0, 0.3, c.f), c.w(0, 0.8 * a));
    c.cincin(p + Vec3::Y * 2.0, Vec3::Y, r, 2.5, c.w(1, a));
    if c.detak(5.0) {
        let q = p + c.lingkar(t * 2.0, r * 0.5) + Vec3::Y * 35.0;
        c.butir(Papan::Salju, q, -Vec3::Y * 6.0, r * 0.7, 16, 3.0, 1.4, 1.0, c.w(1, 0.9));
    }
}
