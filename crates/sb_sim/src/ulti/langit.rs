//! Jurus yang datang dari langit.
use super::pola::Cat;
use glam::{Quat, Vec3};
use sb_kontrak::hitung::{campur, halus};
use sb_kontrak::tampil::{Benda, Bola, Gambar, Papan, Sinar, Sosok};
use std::f32::consts::{PI, TAU};

/// Pembukaan: mandala mekar berlapis dan cahaya tersedot ke pusat.
pub(super) fn mandala(c: &mut Cat) {
    let (a, buka) = (c.muncul(), halus(0.0, 0.6, c.f));
    let (p, r, t) = (c.pusat, c.r, c.t);
    c.lantai(p, r, t * 0.5, buka, c.w(0, 0.9 * a));
    c.lantai(p + Vec3::Y * 2.0, r * 0.55, -t * 0.9, buka, c.w(1, a));
    c.tegak(c.inti + Vec3::Y * r * 0.25, r * 0.45, t * 0.3, buka, c.w(1, 0.7 * a));
    for i in 0..c.jumlah.min(48) {
        let jalan = (c.u * 0.9 + c.acak(i, 0)).fract();
        let q = c.inti + c.lingkar(i as f32 * 2.4 + t, r * (1.0 - jalan)) + Vec3::Y * (c.acak(i, 2) - 0.5) * r * (1.0 - jalan);
        c.papan(Papan::Cahaya, q, 0.8 + 2.0 * jalan, c.w(i as usize, a * jalan));
    }
}

/// Matahari kecil yang sinarnya membuka seperti bunga.
pub(super) fn sinar_mekar(c: &mut Cat) {
    let (a, buka) = (c.muncul(), halus(0.05, 0.7, c.f));
    let (r, t) = (c.r, c.t);
    let hati = c.pusat + Vec3::Y * campur(4.0, r * 0.7, halus(0.0, 0.4, c.f));
    c.bola(Bola::Surya, hati, r * 0.12 * (1.0 + 0.1 * (t * 9.0).sin()), c.w(1, a));
    c.papan(Papan::Cahaya, hati, r * 0.45, c.w(0, 0.6 * a));
    let n = c.jumlah.min(32);
    for i in 0..n {
        let s = i as f32 / n.max(1) as f32 * TAU + t * 0.25;
        for (lapis, panjang) in [(0.0_f32, 1.0_f32), (0.5, 0.6)] {
            let miring = buka * (1.35 - lapis * 1.2);
            let arah = c.lingkar(s + lapis * TAU / n.max(1) as f32, miring.sin()) + Vec3::Y * miring.cos();
            let ujung = hati + arah * r * panjang * buka;
            c.sinar(Sinar::Cahaya, hati, ujung, r * 0.035 * panjang, c.w(i as usize + lapis as usize, a));
            c.papan(Papan::Kelopak, ujung, r * 0.07, c.w(1, a));
        }
    }
    c.cincin(hati, Vec3::Y, r * buka, 1.5, c.w(1, 0.7 * a));
}

/// Cincin kejut berlapis di tanah, satu kubah, dan debu.
pub(super) fn gelombang_kejut(c: &mut Cat) {
    let n = c.jumlah.clamp(1, 6);
    let (p, r) = (c.pusat, c.r);
    for i in 0..n {
        let g = (c.f * 1.6 - i as f32 * 0.6 / n as f32).clamp(0.0, 1.0);
        if g <= 0.0 || g >= 1.0 {
            continue;
        }
        let jari = r * (1.0 - (1.0 - g) * (1.0 - g));
        c.cincin(p + Vec3::Y * (2.0 + i as f32 * 2.0), Vec3::Y, jari, 2.0 + 8.0 * (1.0 - g), c.w(i as usize, 1.0 - g));
        for j in 0..16 {
            let q = p + c.lingkar(j as f32 / 16.0 * TAU + i as f32, jari);
            c.papan(Papan::Asap, c.di_tanah(q) + Vec3::Y * 3.0, 3.0 + 7.0 * g, c.w(0, 0.35 * (1.0 - g)));
        }
    }
    c.cincin(c.inti, c.arah, r * 0.8 * c.f, 3.0 * (1.0 - c.f), c.w(1, 1.0 - c.f));
    if c.detak(5.0) && c.f < 0.6 {
        c.butir(Papan::Percik, p + Vec3::Y * 2.0, Vec3::Y * 30.0, r * 0.3, 20, 1.2, 1.4, 20.0, c.w(1, 1.0));
    }
    c.guncang(0.7 * (1.0 - c.f));
}

/// Surya tumbuh di langit, jatuh berekor, lalu mandala mekar dengan tiga gelombang dan kelopak bara.
pub(super) fn matahari_jatuh(c: &mut Cat) {
    let (p, r, t) = (c.pusat, c.r, c.t);
    let tinggi = p + Vec3::new(-c.arah.x * r * 0.5, r * 1.7, -c.arah.z * r * 0.5);
    if c.f < 0.66 {
        let tumbuh = halus(0.0, 0.48, c.f);
        let turun = ((c.f - 0.48) / 0.18).clamp(0.0, 1.0).powi(2);
        let q = tinggi.lerp(p, turun);
        let besar = r * 0.36 * tumbuh.max(0.05);
        c.bola(Bola::Surya, q, besar, c.w(0, 1.0));
        c.papan(Papan::Cahaya, q, besar * 2.8, c.w(1, 0.55));
        for i in 0..3 {
            let miring = Quat::from_rotation_x(0.5 + i as f32) * Quat::from_rotation_z(t * (0.8 + i as f32 * 0.4));
            c.cincin(q, miring * Vec3::Y, besar * (1.5 + 0.35 * i as f32), 1.2, c.w(1, 0.85));
        }
        for i in 0..c.jumlah.min(90) {
            let jalan = (c.u * 1.1 + c.acak(i, 0)).fract();
            let arah = Vec3::new(c.acak(i, 1) - 0.5, c.acak(i, 2) - 0.5, c.acak(i, 3) - 0.5).normalize_or(Vec3::Y);
            c.papan(Papan::Api, q + arah * (besar + r * (1.0 - jalan)), 0.8 + 2.2 * jalan, c.w(i as usize, jalan));
        }
        if turun > 0.0 {
            for i in 0..14 {
                let ekor = q.lerp(tinggi, i as f32 / 14.0 * turun);
                c.papan(Papan::Api, ekor, besar * (1.3 - i as f32 * 0.08), c.w(i as usize, 1.0 - i as f32 / 16.0));
            }
        }
    } else {
        let g = (c.f - 0.66) / 0.34;
        let pudar = 1.0 - halus(0.6, 1.0, g);
        c.lantai(p, r * 1.2, t * 0.4, halus(0.0, 0.35, g), c.w(0, pudar));
        c.lantai(p + Vec3::Y * 3.0, r * 0.7, -t, halus(0.1, 0.5, g), c.w(1, pudar));
        c.bola(Bola::Surya, p, r * (0.2 + 0.7 * halus(0.0, 0.5, g)), c.w(1, (1.0 - g * 2.0).max(0.0)));
        for i in 0..3 {
            let h = (g * 1.5 - i as f32 * 0.22).clamp(0.0, 1.0);
            if h > 0.0 && h < 1.0 {
                c.cincin(p + Vec3::Y * 3.0, Vec3::Y, r * 1.5 * h.sqrt(), 9.0 * (1.0 - h), c.w(i, 1.0 - h));
            }
        }
        if c.detak(12.0) && g < 0.6 {
            c.butir(Papan::Kelopak, p + Vec3::Y * 2.0, Vec3::Y * 14.0, r * 0.8, 24, 2.5, 2.4, -6.0, c.w(0, 1.0));
        }
        c.guncang(1.0 - g);
    }
}

/// Gerbang langit memuntahkan tombak raksasa yang menancap bergiliran.
pub(super) fn hujan_tombak(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    let langit = p + Vec3::Y * r * 1.4;
    c.taruh(Gambar::Mandala { motif: c.unsur as u8, pos: langit, normal: -Vec3::Y, jari: r, putar: t * 0.6, buka: halus(0.0, 0.2, c.f), warna: c.w(0, a) });
    let n = c.jumlah.min(36);
    for i in 0..n {
        let g = (c.u - 0.3 - i as f32 / n.max(1) as f32 * c.lama * 0.45) / 0.35;
        if g <= 0.0 {
            continue;
        }
        let tanah = c.sebar(i, r * 0.95);
        let q = (tanah + Vec3::Y * r * 1.4).lerp(tanah, g.min(1.0).powi(2));
        let s = 9.0 + 7.0 * c.acak(i, 4);
        // Ujung tombak menghadap bawah.
        c.benda(Benda::Tombak, q + Vec3::Y * s, Quat::from_rotation_x(PI), Vec3::new(s * 0.45, s, s * 0.45), c.w(1, a), 0.8);
        if g < 1.0 {
            c.sinar(Sinar::Cahaya, q + Vec3::Y * (s + 22.0), q + Vec3::Y * s, 1.2, c.w(0, a));
        } else if g < 2.2 {
            c.cincin(tanah + Vec3::Y, Vec3::Y, 16.0 * (g - 1.0), 2.0, c.w(0, 2.2 - g));
            c.papan(Papan::Bintang, tanah + Vec3::Y * 4.0, 9.0 * (2.2 - g), c.w(1, 2.2 - g));
            c.guncang(0.35);
        }
    }
}

/// Bunga kristal raksasa mekar lapis demi lapis lalu pecah.
pub(super) fn teratai(c: &mut Cat) {
    let (p, r, a) = (c.pusat, c.r, halus(0.0, 0.1, c.f));
    let pecah = ((c.f - 0.72) / 0.28).clamp(0.0, 1.0);
    let n = c.jumlah.clamp(6, 26);
    for lapis in 0..3u32 {
        let mekar = halus(0.0, 0.55, c.f - lapis as f32 * 0.07);
        for i in 0..n {
            let s = (i as f32 + lapis as f32 * 0.5) / n as f32 * TAU;
            let luar = c.lingkar(s, 1.0);
            let miring = mekar * (1.25 - lapis as f32 * 0.38);
            let sumbu = Vec3::Y.cross(luar).normalize_or(Vec3::X);
            let q = p + luar * (r * 0.14 * (lapis as f32 + 1.0) * mekar + pecah * r * 1.1) + Vec3::Y * (pecah * r * 0.6 * (1.0 - pecah));
            let skala = Vec3::new(r * 0.12, r * (0.62 - lapis as f32 * 0.12) * mekar.max(0.05), r * 0.05) * (1.0 - pecah * 0.8);
            c.benda(Benda::Kristal, q, Quat::from_axis_angle(sumbu, miring + pecah * 3.0), skala, c.w(lapis as usize, a * (1.0 - pecah)), 0.9);
        }
    }
    c.bola(Bola::Es, p + Vec3::Y * r * 0.2, r * 0.13 * a, c.w(1, 1.0 - pecah));
    c.lantai(p, r, c.t * 0.3, halus(0.0, 0.5, c.f), c.w(0, a * (1.0 - pecah)));
    if pecah > 0.0 {
        c.cincin(p + Vec3::Y * 4.0, Vec3::Y, r * 1.4 * pecah, 6.0 * (1.0 - pecah), c.w(1, 1.0 - pecah));
        if c.detak(10.0) {
            c.butir(Papan::Salju, p + Vec3::Y * r * 0.3, Vec3::Y * 12.0, r * 0.7, 30, 1.8, 2.0, 8.0, c.w(1, 1.0));
        }
    }
}

/// Kelir wayang: blencong menyala, gunungan berdiri, musuh tinggal siluet.
pub(super) fn wayang(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    c.taruh(Gambar::Wayang { kuat: a });
    let hitam = [0.03, 0.015, 0.02, a];
    let hadap = (-c.arah.x).atan2(-c.arah.z);
    let samping = c.arah.cross(Vec3::Y);
    c.bola(Bola::Surya, p + Vec3::Y * r * 1.15, r * 0.09, [1.0, 0.72, 0.3, a]);
    c.tegak(p + Vec3::Y * r * 0.55 + c.arah * r * 0.3, r * 0.6, 0.0, halus(0.0, 0.3, c.f), [0.95, 0.6, 0.2, 0.8 * a]);
    // Dua lakon berhadapan, lalu yang gelap rebah.
    let maju = halus(0.1, 0.6, c.f);
    for (sisi, jenis) in [(-1.0_f32, Sosok::Topeng), (1.0, Sosok::Penelan)] {
        let q = p + samping * sisi * r * campur(0.9, 0.3, maju) + Vec3::Y * (r * 0.4 + (t * 4.0 + sisi).sin() * 3.0);
        c.sosok(jenis, q, hadap, r * 0.2, hitam, 0.0);
        c.sinar(Sinar::Benang, q - Vec3::Y * r * 0.45, q, 0.8, [0.9, 0.7, 0.35, a]);
    }
    let sasaran = c.sasaran;
    for (i, s) in sasaran.iter().filter(|s| s.is_finite()).take(24).enumerate() {
        c.sosok(Sosok::Bayang, *s, hadap, 5.0, hitam, 0.0);
        if c.f > 0.55 {
            let d = Vec3::new((i as f32).cos(), 1.0, (i as f32).sin()).normalize() * 14.0;
            c.sinar(Sinar::Cahaya, *s - d, *s + d, 1.2, [1.0, 0.8, 0.35, a]);
        }
    }
    for i in 0..c.jumlah.min(20) {
        let q = c.sebar(i, r) + Vec3::Y * (6.0 + (c.u * 8.0 + c.acak(i, 2) * r) % (r * 0.8));
        c.papan(Papan::Kunang, q, 1.2, [1.0, 0.7, 0.3, a]);
    }
}

/// Bola gerhana berkorona menelan matahari lalu memuntahkannya sebagai cahaya.
pub(super) fn gerhana_total(c: &mut Cat) {
    let (p, r, t) = (c.pusat, c.r, c.t);
    let gelap = halus(0.0, 0.2, c.f) * halus(0.68, 0.6, c.f);
    c.taruh(Gambar::Tirai { warna: [0.03, 0.0, 0.08, 0.7 * gelap] });
    let q = p + Vec3::Y * r * 1.1;
    if c.f < 0.65 {
        let besar = r * 0.4 * halus(0.0, 0.45, c.f).max(0.05) * (1.0 - 0.35 * halus(0.55, 0.65, c.f));
        let surya = q + c.arah.cross(Vec3::Y) * r * 1.2 * (1.0 - halus(0.15, 0.5, c.f));
        c.bola(Bola::Surya, surya, r * 0.16 * halus(0.55, 0.4, c.f), [1.0, 0.75, 0.3, 1.0]);
        c.bola(Bola::Gerhana, q, besar, [0.05, 0.0, 0.08, 1.0]);
        c.cincin(q, -c.arah, besar * 1.08, 3.5, [1.0, 0.7, 0.35, 1.0]);
        c.cincin(q, -c.arah, besar * 1.3 + (t * 5.0).sin() * 2.0, 1.2, c.w(1, 0.7));
        for i in 0..c.jumlah.min(32) {
            let s = i as f32 * TAU / c.jumlah.clamp(1, 32) as f32 + t * 0.2;
            let arah = c.arah.cross(Vec3::Y) * s.cos() + Vec3::Y * s.sin();
            let panjang = besar * (1.4 + 0.6 * c.acak(i, 0) + 0.2 * (t * 6.0 + i as f32).sin());
            c.sinar(Sinar::Cahaya, q + arah * besar, q + arah * panjang, 1.4, c.w(i as usize, 0.8));
        }
    } else {
        let g = (c.f - 0.65) / 0.35;
        let pudar = 1.0 - halus(0.5, 1.0, g);
        c.bola(Bola::Surya, q, r * (0.25 + 0.6 * g), [1.0, 0.85, 0.5, pudar * (1.0 - g)]);
        let sasaran = c.sasaran;
        for i in 0..24 {
            let tuju = match sasaran.get(i as usize).filter(|s| s.is_finite()) {
                Some(s) => *s,
                None => c.sebar(i, r * 1.2),
            };
            let ujung = q.lerp(tuju, halus(0.0, 0.25, g));
            c.sinar(Sinar::Cahaya, q, ujung, 5.0 * pudar + 0.5, [1.0, 0.82, 0.45, pudar]);
            c.papan(Papan::Bintang, ujung, 10.0 * pudar, c.w(1, pudar));
        }
        for i in 0..3 {
            let h = (g * 1.4 - i as f32 * 0.2).clamp(0.0, 1.0);
            c.cincin(q, -c.arah, r * 1.6 * h, 8.0 * (1.0 - h), [1.0, 0.75, 0.4, 1.0 - h]);
        }
        c.guncang(1.0 - g);
    }
}

/// Langit menjadi permukaan laut; bayangan raksasa naik dan menelan arena.
pub(super) fn dasar_samudra(c: &mut Cat) {
    let (p, r, t, a) = (c.pusat, c.r, c.t, c.muncul());
    c.taruh(Gambar::Tirai { warna: [0.0, 0.12, 0.3, 0.45 * a] });
    let muka = p + Vec3::Y * r * 1.2;
    for i in 0..c.jumlah.min(24) {
        let q = muka + c.lingkar(i as f32 * 2.4, r * 1.2 * c.acak(i, 0).sqrt());
        let riak = (c.u * 0.7 + c.acak(i, 1)).fract();
        c.cincin(q, Vec3::Y, 4.0 + 30.0 * riak, 1.6, c.w(1, a * (1.0 - riak)));
        c.sinar(Sinar::Cahaya, q, q - Vec3::Y * r * (0.5 + 0.5 * c.acak(i, 2)), 2.5, c.w(1, 0.22 * a));
        let gelembung = p + c.lingkar(i as f32 * 1.7 + t * 0.2, r * c.acak(i, 3)) + Vec3::Y * ((c.u * 18.0 + c.acak(i, 4) * r) % r);
        c.bola(Bola::Air, gelembung, 1.0 + 2.5 * c.acak(i, 5), c.w(1, 0.6 * a));
    }
    let naik = halus(0.25, 0.65, c.f);
    let q = p + Vec3::Y * campur(-r * 0.6, r * 0.45, naik);
    c.lantai(p, r * (0.4 + 0.8 * naik), -t * 0.5, halus(0.0, 0.4, c.f), [0.0, 0.03, 0.08, 0.85 * a]);
    if c.f > 0.25 {
        c.sosok(Sosok::PenelanKapal, q, (-c.arah.x).atan2(-c.arah.z), r * 0.45, [0.02, 0.07, 0.14, a], 0.15);
    }
    if c.f > 0.55 {
        let g = (c.f - 0.55) / 0.45;
        c.cincin(q, Vec3::Y, r * 1.2 * (1.0 - g) + 6.0, 7.0, c.w(0, a));
        if c.detak(8.0) {
            c.butir(Papan::Percik, p + Vec3::Y * 3.0, Vec3::Y * 35.0, r * 0.6, 30, 1.6, 2.0, 30.0, c.w(1, 1.0));
        }
        c.guncang(0.9 * (1.0 - g));
    }
}

/// Petir menyambar bergiliran, mengutamakan sasaran.
pub(super) fn sambaran(c: &mut Cat) {
    let (p, r, a) = (c.pusat, c.r, c.muncul());
    let n = c.jumlah.clamp(1, 28);
    let jeda = c.lama * 0.8 / n as f32;
    let sasaran = c.sasaran;
    for i in 0..n {
        let g = (c.u - i as f32 * jeda) / 0.3;
        if !(0.0..1.0).contains(&g) {
            continue;
        }
        let tuju = match sasaran.get(i as usize % sasaran.len().max(1)).filter(|s| s.is_finite() && i % 2 == 0) {
            Some(s) => *s,
            None => c.sebar(i, r),
        };
        let awan = tuju + Vec3::new((c.acak(i, 0) - 0.5) * 40.0, r * 1.3, (c.acak(i, 1) - 0.5) * 40.0);
        c.sinar(Sinar::Petir, awan, tuju, 4.0 * (1.0 - g) + 0.5, c.w(i as usize, 1.0 - g * g));
        c.papan(Papan::Asap, awan, 18.0, c.w(0, 0.4 * (1.0 - g)));
        c.papan(Papan::Bintang, tuju, 12.0 * (1.0 - g), c.w(1, 1.0 - g));
        c.cincin(tuju, Vec3::Y, 18.0 * g, 2.0, c.w(1, 1.0 - g));
        c.guncang(0.45 * (1.0 - g));
    }
    c.cincin(p + Vec3::Y * r * 1.3, Vec3::Y, r * 0.8, 3.0, c.w(0, 0.4 * a));
}
