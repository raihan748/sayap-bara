//! Menanam pohon menurut tempatnya: kelapa di pantai, hutan di bukit, flamboyan di tepi jalan.
use crate::arunika::{Arunika, TEBING};
use crate::{JenisPohon, N, PARUH, Pohon, Rumah, SEL, baca_tinggi};
use sb_kontrak::Acak;
use sb_kontrak::hitung::halus;
use std::f32::consts::TAU;

const JARAK: f32 = 11.0;

pub fn lebat(a: &Arunika, x: f32, z: f32) -> f32 {
    halus(0.02, 0.36, a.derau.d2(x / 250.0 + 31.0, z / 250.0) + a.derau.d2(x / 80.0, z / 80.0 + 9.0) * 0.35)
}

pub fn tanam(a: &Arunika, tinggi: &[f32], bahan: &[u8], ciri: &[[u8; 4]], rumah: &[Rumah]) -> Vec<Pohon> {
    let mut r = Acak::baru(4242);
    let mut hasil = Vec::with_capacity(16_000);
    let m = (N as f32 * SEL / JARAK) as i32;
    for gz in 0..m {
        for gx in 0..m {
            let x = (gx as f32 + r.f()) * JARAK - PARUH;
            let z = (gz as f32 + r.f()) * JARAK - PARUH;
            let (u, s, putar, rona, pilih) = (r.f(), 0.75 + r.f() * 0.6, r.f() * TAU, r.f(), r.f());
            let h = baca_tinggi(tinggi, x, z);
            if h < 1.6 {
                continue;
            }
            let e = 4.0;
            let t = |dx: f32, dz: f32| baca_tinggi(tinggi, x + dx, z + dz);
            let miring = ((t(e, 0.0) - t(-e, 0.0)).hypot(t(0.0, e) - t(0.0, -e)) / (2.0 * e)).atan();
            let (i, j) = ((((x + PARUH) / SEL) as usize).min(N - 1), (((z + PARUH) / SEL) as usize).min(N - 1));
            let b = &bahan[(j * N + i) * 4..][..4];
            let karst = ciri[j * (N + 1) + i][1];
            let mut taruh = |jenis, skala: f32, benam: f32| hasil.push(Pohon { x, y: h - benam, z, skala, putar, rona, jenis });

            if karst > 76 {
                if miring < 0.75 && u < 0.7 {
                    taruh(if pilih < 0.6 { JenisPohon::Rindang } else { JenisPohon::Perdu }, s * 0.75, 0.3);
                }
                continue;
            }
            let vd = Arunika::jarak_desa(x, z);
            let jalan = a.jarak_jalan(x, z);
            if vd < 175.0 {
                // pohon di sela rumah, tidak pernah menimpa atap atau jalan
                let lega = rumah.iter().all(|q| (q.x - x).hypot(q.z - z) > q.jenis.ukuran()[0].max(q.jenis.ukuran()[1]) * q.skala + 3.5);
                if vd > 52.0 && lega && jalan > 5.0 && u < 0.24 {
                    taruh([JenisPohon::Kelapa, JenisPohon::Flamboyan, JenisPohon::Rindang, JenisPohon::Perdu][(pilih * 3.99) as usize], s * 0.85, 0.2);
                }
                continue;
            }
            if jalan < 5.0 || (x - TEBING.0).hypot(z - TEBING.1) < 60.0 {
                continue;
            }
            if b[3] > 40 {
                // pematang sawah: jarang, hanya kelapa dan perdu
                if u < 0.022 {
                    taruh(if pilih < 0.6 { JenisPohon::Kelapa } else { JenisPohon::Perdu }, s, 0.2);
                }
                continue;
            }
            if miring > 0.72 {
                continue;
            }
            if h < 5.0 {
                if u < 0.17 {
                    taruh(JenisPohon::Kelapa, s, 0.2);
                }
                continue;
            }
            if miring > 0.52 {
                if u < 0.09 {
                    taruh(if pilih < 0.5 { JenisPohon::Batu } else { JenisPohon::Perdu }, s * 1.2, 0.4);
                }
                continue;
            }
            let rapat = lebat(a, x, z) * halus(330.0, 230.0, h);
            if u < rapat * 0.86 {
                taruh(if pilih < 0.58 { JenisPohon::Rindang } else if pilih < 0.93 { JenisPohon::Jati } else { JenisPohon::Perdu }, s * 1.15, 0.3);
            } else if jalan < 16.0 && u > 0.7 {
                taruh(JenisPohon::Flamboyan, s, 0.2);
            } else if u > 0.982 {
                taruh([JenisPohon::Batu, JenisPohon::Flamboyan, JenisPohon::Rindang][(pilih * 2.99) as usize], s, 0.3);
            } else if u > 0.955 {
                taruh(JenisPohon::Perdu, s, 0.2);
            }
        }
    }
    hasil
}
