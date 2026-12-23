//! Tata letak Desa Arunika: melingkari alun-alun, menghadap ke tengah, tidak berbaris seragam.
use crate::arunika::{Arunika, DESA, TEBING};
use crate::{JenisRumah, Rumah, baca_tinggi};
use sb_kontrak::{Acak, Halangan};
use std::f32::consts::TAU;

pub fn susun(a: &Arunika, tinggi: &[f32]) -> (Vec<Rumah>, Vec<Halangan>) {
    let mut r = Acak::baru(90210);
    let mut rumah: Vec<Rumah> = vec![];
    let taruh = |rumah: &mut Vec<Rumah>, jenis: JenisRumah, x: f32, z: f32, hadap: f32, skala: f32, rona: f32| {
        // alas rumah mengikuti titik terendah di bawahnya, supaya tidak ada yang melayang
        let [lx, lz, _] = jenis.ukuran();
        let y = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0), (0.0, 0.0)]
            .iter()
            .map(|(i, j)| baca_tinggi(tinggi, x + i * lx * skala, z + j * lz * skala))
            .fold(f32::MAX, f32::min);
        rumah.push(Rumah { x, y, z, skala, hadap, rona, jenis });
    };
    taruh(&mut rumah, JenisRumah::Pendopo, DESA.0, DESA.1, 0.0, 1.0, 0.5);

    // tiga lingkar rumah dengan celah untuk jalan
    for (jari, n, acak) in [(64.0, 11, 3.0), (96.0, 15, 6.0), (129.0, 17, 9.0)] {
        for i in 0..n {
            let an = (i as f32 + r.antara(-0.22, 0.22)) / n as f32 * TAU + jari * 0.05;
            let d = jari + r.antara(-acak, acak);
            let (x, z) = (DESA.0 + an.sin() * d, DESA.1 + an.cos() * d);
            let u = r.f();
            let (jenis, skala) = if u < 0.3 {
                (JenisRumah::Joglo, r.antara(0.9, 1.1))
            } else if u < 0.8 {
                (JenisRumah::Limasan, r.antara(0.95, 1.25))
            } else {
                (JenisRumah::Lumbung, r.antara(1.0, 1.25))
            };
            let hadap = an + TAU * 0.5 + r.antara(-0.35, 0.35);
            let rona = r.f();
            let lebar = jenis.ukuran()[0].max(jenis.ukuran()[1]) * skala;
            if a.jarak_jalan(x, z) < lebar + 1.5 || rumah.iter().any(|q| (q.x - x).hypot(q.z - z) < lebar + q.jenis.ukuran()[0].max(q.jenis.ukuran()[1]) * q.skala + 1.0) {
                continue;
            }
            taruh(&mut rumah, jenis, x, z, hadap, skala, rona);
        }
    }
    // lumbung kecil di tepi sawah, gapura di mulut jalan dan di atas tebing
    for (x, z) in [(-300.0, 470.0), (-455.0, 395.0), (-395.0, 250.0)] {
        let (h, s, q) = (r.f() * TAU, r.antara(1.0, 1.2), r.f());
        taruh(&mut rumah, JenisRumah::Lumbung, x, z, h, s, q);
    }
    taruh(&mut rumah, JenisRumah::Gapura, 21.0, 712.0, 0.18, 1.25, 0.4);
    taruh(&mut rumah, JenisRumah::Gapura, TEBING.0, TEBING.1, 1.2, 3.2, 0.9);

    let halangan = rumah
        .iter()
        .filter(|q| q.jenis != JenisRumah::Gapura)
        .map(|q| {
            let [lx, lz, t] = q.jenis.ukuran();
            Halangan { x: q.x, z: q.z, jari: lx.max(lz) * q.skala, bawah: q.y - 3.0, atas: q.y + t * q.skala }
        })
        .collect();
    (rumah, halangan)
}
