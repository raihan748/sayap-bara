// `sosok` bersifat pribadi di crate, jadi sumbernya disertakan langsung di sini.
#[allow(dead_code)]
#[path = "../src/gl.rs"]
mod gl;
#[allow(dead_code)]
#[path = "../src/model.rs"]
mod model;
#[allow(dead_code)]
#[path = "../src/tekstur.rs"]
mod tekstur;
mod pelukis {
    pub use sb_gambar::{Adegan, Mutu};
}
#[allow(dead_code)]
#[path = "../src/sosok.rs"]
mod sosok;

use glam::{Mat4, Quat, Vec3};
use model::Model;
use sb_kontrak::Gambar;
use sb_kontrak::tampil::{Benda, Sosok};
use sosok::*;
use std::path::Path;

fn berkas(n: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../model/jadi").join(n)).unwrap()
}

#[test]
fn semua_model_ada_dan_sesuai_anggaran() {
    let (b, m) = (berkas("benda.sbm"), berkas("musuh.sbm"));
    // mentah; sesudah kompresi jauh di bawah 350 KB
    assert!(b.len() + m.len() < 880 * 1024, "{} KB", (b.len() + m.len()) / 1024);
    let (b, m) = (Model::baca(&b).unwrap(), Model::baca(&m).unwrap());
    for n in Benda::NAMA {
        let j = b.cari(n).unwrap();
        let batas = match n {
            "wulan" | "raka" => 2500,
            "orang" => 1100,
            "candi" | "menara" | "gerbang" => 1200,
            // ratusan sekaligus di langit atau puluhan di sekitar pemain
            "pelita" => 330,
            "peluru" => 100,
            _ => 500,
        };
        assert!(j.indeks.len() / 3 <= batas, "{n} {} segitiga", j.indeks.len() / 3);
        assert!(!j.bertulang);
        if matches!(n, "gerbang" | "peluru") {
            assert!((j.kecil[1] + j.besar[1] * 32767.5).abs() < 0.25, "{n} tidak berpusat");
        } else {
            assert!(j.kecil[1].abs() < 0.1, "{n} dasarnya {}", j.kecil[1]);
        }
    }
    for (i, n) in Sosok::NAMA.iter().enumerate().take(18) {
        let j = m.cari(n).unwrap();
        let batas = if i < 14 { 700 } else { 5000 };
        assert!(j.indeks.len() / 3 <= batas, "{n} {} segitiga", j.indeks.len() / 3);
        assert!(!j.bertulang && jari_jaring(j) < 4.0, "{n} terlalu besar");
    }
}

#[test]
fn salinan_disusun_per_jaring_dan_yang_tak_terlihat_dibuang() {
    let benda = |z: f32, a: f32| Gambar::Benda { jenis: Benda::Candi, pos: Vec3::new(0.0, 0.0, z), putaran: Quat::IDENTITY, skala: Vec3::new(2.0, 3.0, 4.0), warna: [1.0, 1.0, 1.0, a], nyala: 0.5 };
    let sosok = Gambar::Sosok { jenis: Sosok::Ubur, pos: Vec3::new(1.0, 2.0, -20.0), putaran: Quat::IDENTITY, skala: 3.0, fase: 1.5, luka: 2.0, warna: [1.0; 4], nyala: 0.25, aksi: [0.0; 2] };
    let daftar = [benda(-30.0, 1.0), benda(500.0, 1.0), benda(-30.0, 0.0), sosok, Gambar::Wayang { kuat: 1.0 }];
    let pandang = Pandang::baru(Mat4::IDENTITY, 1.0);
    let mut kumpul = vec![vec![]; JARING];
    susun(&daftar, &[0.0; JARING], &pandang, &mut kumpul);
    assert!(kumpul.iter().all(Vec::is_empty), "model belum dimuat harus diam");
    susun(&daftar, &[1.0; JARING], &pandang, &mut kumpul);
    let (c, u) = (&kumpul[Benda::Candi as usize], &kumpul[Benda::NAMA.len() + Sosok::Ubur as usize]);
    assert_eq!((c.len(), u.len()), (1, 1));
    assert_eq!(c[0][..12], [2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 0.0, 4.0, -30.0]);
    // `fase` detik; jaring cadangan memakainya sebagai sudut, 1,6 radian per detik untuk yang tidak bersayap
    assert_eq!(u[0][16..19], [0.25, 1.0, 1.5 * 1.6]);
    assert_eq!(kumpul.iter().map(Vec::len).sum::<usize>(), 2);
}

#[test]
fn gerak_sesuai_wujud() {
    assert_eq!(gerak(Benda::Candi as usize)[0], 0.0);
    let s = |s: Sosok| gerak(Benda::NAMA.len() + s as usize)[0];
    assert_eq!((s(Sosok::Bayang), s(Sosok::Kawanan), s(Sosok::Ubur), s(Sosok::AkarMurka), s(Sosok::KidungBeku)), (1.0, 1.0, 2.0, 2.0, 3.0));
}
