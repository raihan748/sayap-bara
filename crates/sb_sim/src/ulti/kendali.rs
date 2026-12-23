//! Jurus yang dikemudikan pemain. Titik kemudinya `Cat::inti`.
use super::pola::Cat;
use glam::{Quat, Vec3};
use sb_kontrak::hitung::halus;
use sb_kontrak::tampil::{Benda, Gambar, Papan, Sinar};
use std::f32::consts::TAU;

const HITUNGAN: f32 = 0.8;

/// Jarak waktu ke ketukan gong terdekat.
pub(super) fn selisih_hitungan(t: f32) -> f32 {
    let f = (t / HITUNGAN).fract();
    f.min(1.0 - f) * HITUNGAN
}

/// Kawanan kunang api berbentuk naga yang mengikuti kemudi.
pub(super) fn kawanan(c: &mut Cat) {
    let (kepala, r, t, a) = (c.inti, c.r, c.t, c.muncul());
    let depan = Vec3::new(c.ingat.hadap.sin(), 0.0, c.ingat.hadap.cos());
    let samping = depan.cross(Vec3::Y);
    let pecah = halus(0.0, 0.2, c.f);
    for i in 0..c.jumlah.min(190) {
        let badan = c.acak(i, 0);
        let liuk = samping * (t * 4.0 - badan * 7.0).sin() * r * 0.25 * badan + Vec3::Y * (t * 3.0 - badan * 5.0).cos() * r * 0.15;
        // Sayap: sepertiga kawanan mengembang ke samping dan mengepak.
        let sayap = if i % 3 == 0 {
            let s = c.acak(i, 1) * 2.0 - 1.0;
            samping * s * r * 0.9 + Vec3::Y * s.abs() * (t * 6.0).sin() * r * 0.35 - depan * r * 0.3
        } else {
            -depan * badan * r * 1.6 + liuk
        };
        let dengung = Vec3::new((t * 9.0 + i as f32).sin(), (t * 7.0 + i as f32 * 2.0).cos(), (t * 8.0 + i as f32 * 3.0).sin()) * (1.5 + 3.0 * badan);
        let q = c.pemilik.lerp(kepala + sayap, pecah) + dengung;
        let jenis = if i % 4 == 0 { Papan::Api } else { Papan::Kunang };
        c.papan(jenis, q, 1.0 + 1.6 * c.acak(i, 2), c.w(i as usize, a));
    }
    c.papan(Papan::Cahaya, kepala, r * 0.4, c.w(0, 0.7 * a));
    c.cincin(c.di_tanah(kepala) + Vec3::Y, Vec3::Y, r * 0.5, 2.0, c.w(1, 0.6 * a));
    if c.detak(8.0) {
        c.butir(Papan::Percik, kepala, -depan * 12.0, r * 0.2, 12, 0.8, 1.2, 6.0, c.w(0, 1.0));
    }
    if let Some(w) = c.ingat.ketuk.filter(|w| c.t - w < 0.5) {
        let g = (c.t - w) / 0.5;
        c.cincin(kepala, Vec3::Y, r * 1.6 * g, 6.0 * (1.0 - g), c.w(1, 1.0 - g));
    }
}

/// Waktu melambat: tandai musuh dengan bidikan, lalu tebas semuanya dalam satu garis.
pub(super) fn tebas(c: &mut Cat) {
    let (bidik, r, t, a) = (c.inti, c.r, c.t, c.muncul());
    let tebas = c.f >= 0.65;
    if !tebas {
        for s in c.sasaran.iter().filter(|s| s.is_finite() && s.distance(bidik) < r * 0.6) {
            // Sasaran bergerak sedikit tidak boleh ditandai dua kali.
            if c.ingat.tanda.len() < c.jumlah.min(28) as usize && c.ingat.tanda.iter().all(|q| q.distance(*s) > 9.0) {
                c.ingat.tanda.push(*s);
            }
        }
        c.cincin(bidik, -c.arah, r * 0.6, 1.4, c.w(1, a));
        c.cincin(bidik, -c.arah, 5.0 + (t * 8.0).sin(), 0.8, c.w(0, a));
        c.tegak(bidik, r * 0.3, t * 2.0, 1.0, c.w(0, 0.45 * a));
    }
    let tanda = c.ingat.tanda.clone();
    let mut dari = c.pemilik;
    let n = tanda.len().max(1) as f32;
    let jalan = halus(0.65, 0.85, c.f) * (n + 1.0);
    for (i, q) in tanda.iter().enumerate() {
        c.cincin(*q, -c.arah, 7.0 - (t * 6.0 + i as f32).sin(), 1.0, c.w(1, a));
        c.papan(Papan::Bintang, *q, 3.0, c.w(0, a));
        if tebas && jalan > i as f32 {
            let ujung = dari.lerp(*q, (jalan - i as f32).min(1.0));
            c.sinar(Sinar::Cahaya, dari, ujung, 2.8 * a + 0.3, [1.0, 0.97, 0.85, a]);
            c.sinar(Sinar::Petir, dari, ujung, 1.4, c.w(0, a));
            c.papan(Papan::Cahaya, ujung, 10.0 * a, c.w(1, a));
            dari = *q;
        }
    }
    if tebas {
        // Tanpa tanda pun garis tebasan tetap terlihat.
        let sisi = c.arah.cross(Vec3::Y) * r;
        c.sinar(Sinar::Cahaya, bidik - sisi - Vec3::Y * 20.0, bidik + sisi + Vec3::Y * 20.0, 4.0 * a, c.w(1, a));
        c.guncang(0.8 * (1.0 - c.f) * 2.0);
    }
}

/// Adu layangan: benang cahaya melilit musuh di sekitar layangan, ditarik dengan tombol.
pub(super) fn benang(c: &mut Cat) {
    let (kail, r, t, a) = (c.inti, c.r, c.t, c.muncul());
    let tarik = c.ingat.ketuk.map_or(0.0, |w| (1.0 - (c.t - w) / 0.5).clamp(0.0, 1.0));
    let samping = c.arah.cross(Vec3::Y);
    let goyang = Vec3::Y * (t * 3.0).sin() * 3.0;
    let ujung = [kail + Vec3::Y * 18.0 + goyang, kail + samping * 13.0, kail - Vec3::Y * 20.0, kail - samping * 13.0];
    for (i, q) in ujung.into_iter().enumerate() {
        let lanjut = ujung.get((i + 1) % 4).copied().unwrap_or(q);
        c.sinar(Sinar::Cahaya, q, lanjut, 1.6, c.w(1, a));
    }
    c.tegak(kail, 11.0, t, 1.0, c.w(0, 0.8 * a));
    c.sinar(Sinar::Benang, c.pemilik, kail, 0.9, c.w(1, a));
    for j in 1..10 {
        let q = kail - Vec3::Y * (20.0 + j as f32 * 3.5) + samping * (t * 5.0 - j as f32 * 0.7).sin() * j as f32 * 0.8;
        c.papan(Papan::Kelopak, q, 2.0, c.w(j, a));
    }
    let mut n = 0;
    let sasaran = c.sasaran;
    for s in sasaran.iter().filter(|s| s.is_finite() && s.distance(kail) < r * 1.4).take(c.jumlah.min(24) as usize) {
        c.sinar(Sinar::Benang, kail, *s, 0.8 + 2.0 * tarik, c.w(n, a));
        for j in 0..3 {
            let miring = Quat::from_rotation_x(j as f32 * 1.1 + t * 2.0) * Vec3::Y;
            c.cincin(*s, miring, 7.0 - 3.0 * tarik, 0.6, c.w(j, a));
        }
        n += 1;
    }
    // Benang yang belum menemukan mangsa berkibar di sekeliling.
    for i in n..10 {
        let q = kail + c.lingkar(i as f32 * TAU / 10.0 + t * 0.8, r * 0.8) + Vec3::Y * (t * 2.0 + i as f32).sin() * 15.0;
        c.sinar(Sinar::Benang, kail, q, 0.6, c.w(i, 0.7 * a));
    }
    if tarik > 0.0 {
        c.cincin(kail, Vec3::Y, r * tarik, 3.0, c.w(1, tarik));
    }
}

/// Lingkaran gong raksasa; ketukan tepat menjadi gelombang kejut.
pub(super) fn gong(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let tengah = c.di_tanah(p) + Vec3::Y * 25.0;
    let n = c.jumlah.clamp(3, 12);
    let ketukan = (t / HITUNGAN) as u32;
    let denyut = (1.0 - selisih_hitungan(t) / 0.25).max(0.0);
    for i in 0..n {
        let s = i as f32 / n as f32 * TAU + t * 0.12;
        let q = tengah + c.lingkar(s, r);
        let nyala = i == ketukan % n;
        let besar = r * 0.17 * (1.0 + if nyala { 0.35 * denyut } else { 0.0 });
        c.benda(Benda::Gong, q - Vec3::Y * besar * 0.5, Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - s), Vec3::splat(besar), [0.95, 0.72, 0.25, a], if nyala { 1.0 } else { 0.35 });
        if nyala {
            c.papan(Papan::Cahaya, q, besar * 1.6, c.w(1, denyut * a));
            c.sinar(Sinar::Cahaya, q, tengah, 1.5, c.w(0, denyut * a));
        }
    }
    // Penunjuk hitungan: cincin menyempit ke arah pusat tepat pada ketukan.
    let sisa = 1.0 - (t / HITUNGAN).fract();
    c.cincin(tengah, Vec3::Y, r * (0.25 + 0.75 * sisa), 1.0, c.w(1, 0.8 * a));
    c.cincin(tengah, Vec3::Y, r * 0.25, 2.0, c.w(0, a));
    c.lantai(c.di_tanah(p), r * 1.2, t * 0.25, halus(0.0, 0.2, c.f), c.w(0, 0.55 * a));
    if let Some(w) = c.ingat.ketuk.filter(|w| c.t - w < 0.7) {
        let g = (c.t - w) / 0.7;
        for i in 0..3 {
            c.cincin(tengah + Vec3::Y * i as f32 * 6.0, Vec3::Y, r * 2.0 * g * (1.0 - i as f32 * 0.2), 8.0 * (1.0 - g), c.w(i, 1.0 - g));
        }
        c.guncang(1.0 - g);
    }
}

/// Dinding air yang ditunggangi dan dibelokkan.
pub(super) fn ombak(c: &mut Cat) {
    let (kemudi, r, a) = (c.inti, c.r, c.muncul());
    let arah = if c.ingat.tanda.is_empty() && (c.ingat.kursor - c.inti).length_squared() < 0.01 {
        Vec3::new(c.ingat.hadap.sin(), 0.0, c.ingat.hadap.cos())
    } else {
        c.arah
    };
    let samping = arah.cross(Vec3::Y);
    let dikemudikan = (c.ingat.kursor - c.inti).length_squared() < 0.01;
    // Tanpa kemudi (gabungan jurus), ombak menyapu dari belakang pusat.
    let depan = if dikemudikan { kemudi } else { c.pusat + arah * r * (c.f * 2.2 - 1.1) };
    let n = c.jumlah.clamp(1, 4);
    for i in 0..n {
        let q = c.di_tanah(depan - arah * i as f32 * r * 0.4);
        let kecil = 1.0 - i as f32 * 0.22;
        let tinggi = r * 0.55 * kecil * halus(0.0, 0.2, c.f).max(0.05);
        c.taruh(Gambar::Ombak { pos: q, arah, lebar: r * 1.7 * kecil, tinggi, warna: c.w(i as usize, 0.85 * a) });
        for j in 0..14 {
            let s = (j as f32 / 13.0 - 0.5) * r * 1.6 * kecil;
            let buih = q + samping * s + Vec3::Y * (tinggi + (c.t * 7.0 + j as f32).sin() * 3.0) + arah * 4.0;
            c.papan(Papan::Asap, buih, 4.5 * kecil, [0.9, 0.98, 1.0, 0.6 * a]);
        }
    }
    if c.detak(10.0) {
        c.butir(Papan::Percik, depan + Vec3::Y * r * 0.3, arah * 20.0 + Vec3::Y * 12.0, r * 0.7, 30, 1.2, 1.8, 30.0, c.w(1, 1.0));
    }
    c.guncang(0.3 * a);
}
