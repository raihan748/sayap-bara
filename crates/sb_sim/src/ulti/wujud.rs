//! Naga raksasa, bayangan kembar, dan zirah wujud.
use super::pola::Cat;
use glam::{Quat, Vec3};
use sb_kontrak::Unsur;
use sb_kontrak::hitung::halus;
use sb_kontrak::tampil::{Benda, Bola, Papan, Sinar, Sosok};
use std::f32::consts::{PI, TAU};

/// Naga pertama tiap unsur di daftar naga, untuk rupa naga hantu.
fn naga_unsur(u: Unsur) -> u8 {
    match u {
        Unsur::Api => 0,
        Unsur::Es => 3,
        Unsur::Petir => 6,
        Unsur::Angin => 9,
        Unsur::Cahaya => 12,
        Unsur::Bayangan => 15,
        Unsur::Tanah => 18,
        Unsur::Air => 21,
    }
}

/// Naga raksasa turun dari mata badai dan menerkam lewat pusat.
pub(super) fn naga_hantu(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let n = c.jumlah.clamp(1, 3);
    let asal = c.arah.x.atan2(c.arah.z);
    for i in 0..n {
        let s = asal + i as f32 * TAU / n as f32;
        let luar = Vec3::new(s.sin(), 0.0, s.cos());
        // Lintasan: dari tinggi di satu sisi, menukik melewati pusat, naik di sisi lain.
        let letak = |f: f32| p + luar * r * 1.3 * (1.0 - 2.0 * f) + Vec3::Y * (14.0 + r * 1.4 * (2.0 * f - 1.0).powi(2)) + luar.cross(Vec3::Y) * (f * PI).sin() * r * 0.35;
        let f = halus(0.0, 1.0, c.f);
        let q = letak(f);
        let id = if n == 3 { naga_unsur(*Unsur::SEMUA.get((i * 3) as usize).unwrap_or(&Unsur::Api)) } else { naga_unsur(c.unsur) };
        c.naga(id, q, letak(f + 0.02) - q, 7.5 - i as f32, 0.65 + 0.35 * (1.0 - a), 0.0);
        for j in 1..16 {
            let jejak = letak((f - j as f32 * 0.018).max(0.0));
            c.papan(Papan::Cahaya, jejak, 12.0 - j as f32 * 0.6, c.w(j, a * (1.0 - j as f32 / 16.0)));
        }
        if c.unsur == Unsur::Petir {
            for j in 0..5 {
                let kaki = c.di_tanah(q + c.lingkar(j as f32 * 1.3 + t * 3.0, 30.0));
                c.sinar(Sinar::Petir, q, kaki, 1.8, c.w(j, a));
            }
        }
        c.cincin(letak(0.0), luar, r * 0.45 * halus(0.0, 0.2, c.f), 5.0, c.w(1, a * (1.0 - c.f)));
    }
    if (0.4..0.75).contains(&c.f) {
        let g = (c.f - 0.4) / 0.35;
        c.cincin(p + Vec3::Y * 8.0, Vec3::Y, r * 1.3 * g, 7.0 * (1.0 - g), c.w(1, 1.0 - g));
        c.guncang(0.8 * (1.0 - g));
    }
}

/// Empat bayangan (naga pemain dan tiga kembarannya) yang menirukan geraknya.
pub(super) fn kembar(c: &mut Cat) {
    let (p, r, t, a) = (c.pemilik, c.r, c.t, c.muncul());
    let samping = c.arah.cross(Vec3::Y).normalize_or(Vec3::X);
    let tempat = [samping * r, -samping * r, Vec3::Y * r * 0.7 - c.arah * r * 0.5];
    let id = if c.nomor < 24 { c.nomor } else { 15 };
    let lepas = halus(0.0, 0.12, c.f);
    for (i, geser) in tempat.into_iter().take(c.jumlah.clamp(1, 3) as usize).enumerate() {
        let q = p + geser * lepas + Vec3::Y * (t * 2.0 + i as f32 * 2.0).sin() * 3.0;
        c.naga(id, q, c.arah, 3.0, 0.65 + 0.35 * (1.0 - a), 1.0);
        c.sosok(Sosok::Topeng, q + Vec3::Y * 11.0, c.arah.x.atan2(c.arah.z), 3.5, c.w(1, a), 0.9);
        c.sinar(Sinar::Benang, p, q, 0.8, c.w(0, 0.6 * a));
        let sasaran = c.sasaran;
        let dekat = sasaran.iter().filter(|s| s.is_finite() && s.distance(q) < 110.0).min_by(|a, b| a.distance(q).total_cmp(&b.distance(q)));
        let fase = (t * 2.2 + i as f32 * 0.33).fract();
        let tuju = dekat.copied().unwrap_or(q + c.arah * 45.0);
        c.sinar(Sinar::Cahaya, q.lerp(tuju, (fase - 0.3).max(0.0)), q.lerp(tuju, fase), 2.2, c.w(1, a * (1.0 - fase)));
        if dekat.is_some() && fase > 0.7 {
            c.cincin(tuju, -c.arah, 30.0 * (fase - 0.7), 2.0, c.w(1, (1.0 - fase) * 3.0));
        }
    }
    for i in 0..18 {
        let q = p + c.lingkar(i as f32 * 2.4 - t * 2.0, r * (0.6 + 0.5 * c.acak(i, 0))) + Vec3::Y * (c.acak(i, 1) - 0.5) * r;
        c.papan(Papan::Asap, q, 3.0, c.w(0, 0.5 * a));
    }
    c.cincin(p, c.arah, r * 1.2, 1.2, c.w(0, 0.5 * a));
}

/// Zirah raksasa yang menyelubungi naga; rupanya mengikuti unsur.
pub(super) fn zirah(c: &mut Cat) {
    let (p, r, t, a) = (c.pemilik, c.r, c.t, c.muncul());
    let pasang = halus(0.0, 0.1, c.f);
    let hadap = c.arah.x.atan2(c.arah.z);
    let badan = Quat::from_rotation_y(hadap);
    c.cincin(p, c.arah, 17.0 + (t * 3.0).sin(), 1.6, c.w(1, a));
    c.papan(Papan::Cahaya, p, 24.0, c.w(0, 0.35 * a));
    let jumlah = c.jumlah.min(32);
    match c.unsur {
        Unsur::Tanah => {
            // Rangka purba: rusuk berpasangan dan tengkorak di depan.
            for i in 0..jumlah {
                let maju = (i / 2) as f32 / jumlah.max(2) as f32 * 2.0 - 0.5;
                let sisi = if i % 2 == 0 { 1.0 } else { -1.0 };
                let q = p + badan * Vec3::new(sisi * 9.0, -7.0, -maju * 30.0) * pasang;
                c.benda(Benda::Tulang, q, badan * Quat::from_rotation_z(-sisi * (0.45 + 0.08 * (t * 3.0 + maju * 4.0).sin())), Vec3::new(5.0, 17.0, 5.0) * pasang, [0.95, 0.9, 0.72, a], 0.7);
            }
            c.sosok(Sosok::WatuMurka, p + c.arah * 24.0, hadap, 6.0 * pasang, c.w(0, 0.8 * a), 0.6);
        }
        Unsur::Petir => {
            for i in 0..jumlah {
                let ekor = |j: f32| p - c.arah * j * 9.0 + c.lingkar(j * 1.9 + i as f32 + t * 6.0, 4.0 + j);
                let j = (i % 8) as f32;
                c.sinar(Sinar::Petir, ekor(j), ekor(j + 1.0), 2.6 - j * 0.2, c.w(i as usize, a));
            }
            c.bola(Bola::Petir, p, 13.0 * pasang, c.w(0, 0.45 * a));
        }
        Unsur::Air => {
            for i in 0..jumlah {
                let y = 1.0 - 2.0 * (i as f32 + 0.5) / jumlah.max(1) as f32;
                let q = p + (c.lingkar(i as f32 * 2.4 + t * 0.9, (1.0 - y * y).sqrt()) + Vec3::Y * y) * r * 0.55;
                c.benda(Benda::Batu, q, Quat::from_rotation_y(i as f32), Vec3::splat(4.5 * pasang), [1.0, 0.45, 0.5, a], 0.5);
                c.papan(Papan::Cahaya, q, 3.0, c.w(1, 0.7 * a));
            }
            c.bola(Bola::Perisai, p, r * 0.62 * pasang, c.w(1, 0.4 * a));
        }
        _ => {
            for i in 0..jumlah {
                let s = i as f32 / jumlah.max(1) as f32 * TAU + t * 1.3;
                let q = p + c.lingkar(s, r * 0.5) + Vec3::Y * ((s * 3.0).sin() * 6.0 - 6.0);
                c.benda(Benda::Kristal, q, Quat::from_rotation_y(-s) * Quat::from_rotation_z(-0.5), Vec3::new(3.5, 13.0, 3.5) * pasang, c.w(i as usize, 0.85 * a), 0.8);
            }
            c.bola(Bola::Es, p, 14.0 * pasang, c.w(0, 0.35 * a));
        }
    }
    // Tiap kepakan memukul sekeliling.
    let fase = (c.u / 1.3).fract();
    let dasar = c.di_tanah(p);
    c.cincin(p, Vec3::Y, r * 2.2 * fase, 4.0 * (1.0 - fase), c.w(0, a * (1.0 - fase)));
    c.lantai(dasar, r, t * 0.8, pasang, c.w(0, 0.5 * a));
    if c.detak(1.0 / 1.3) {
        let jenis = match c.unsur {
            Unsur::Es => Papan::Salju,
            Unsur::Air => Papan::Percik,
            _ => Papan::Bintang,
        };
        c.butir(jenis, p - Vec3::Y * 4.0, c.arah * 14.0 - Vec3::Y * 8.0, r * 0.6, 40, 1.8, 2.6, 14.0, c.w(1, 1.0));
        c.guncang(0.4);
    }
}
