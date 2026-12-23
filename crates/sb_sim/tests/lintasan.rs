//! Rasa terbang edisi Rust dicocokkan dengan rekaman fisika referensi (`alat/lintasan`).
use glam::Vec3;
use sb_kontrak::{ArusNaik, Masukan, Medan, SifatNaga};
use sb_sim::Penerbang;
use serde_json::Value;

struct Rumus(Vec<ArusNaik>);

impl Medan for Rumus {
    fn tanah(&self, x: f32, z: f32) -> f32 {
        22.0 + 34.0 * (x / 210.0).sin() * (z / 170.0).cos()
    }
    fn arus_naik(&self) -> &[ArusNaik] {
        &self.0
    }
}

fn f(v: &Value) -> f32 {
    v.as_f64().unwrap() as f32
}

#[test]
fn lintasan_sama_dengan_referensi() {
    let isi: Value = serde_json::from_str(include_str!("../../../alat/lintasan/lintasan.json")).unwrap();
    let dt = f(&isi["langkah"]);
    let mut gagal = vec![];
    for p in isi["pola"].as_array().unwrap() {
        let nama = p["nama"].as_str().unwrap();
        let arus = p["arus"]
            .as_array()
            .map(|a| vec![ArusNaik { x: f(&a[0]), z: f(&a[1]), jari: f(&a[2]), bawah: f(&a[3]), atas: f(&a[4]), kuat: f(&a[5]) }])
            .unwrap_or_default();
        let medan = Rumus(arus);
        let m = &p["mulai"];
        let mut t = Penerbang::baru(SifatNaga::BARA);
        t.taruh(Vec3::new(f(&m[0]), f(&m[1]), f(&m[2])), f(&m[3]));
        let (mut tempuh, mut selisih_maks, mut laju_maks, mut kej) = (0.0f32, 0.0f32, 0.0f32, vec![]);
        let titik = p["titik"].as_array().unwrap();
        let mut n = 0;
        for w in titik.windows(2) {
            let tujuan = (f(&w[1][0]) / dt).round() as i32;
            while n < tujuan {
                let detik = n as f32 * dt;
                let daftar = p["masukan"].as_array().unwrap();
                let s = daftar.iter().find(|s| detik < f(&s[0]) - 1e-4).unwrap_or(daftar.last().unwrap());
                let i = Masukan { x: f(&s[1]), y: f(&s[2]), kepak: s[3] == true, tukik: s[4] == true, rem: s[5] == true, ..Default::default() };
                for q in p["putar"].as_array().unwrap() {
                    if (f(&q[0]) / dt).round() as i32 == n {
                        t.menghindar(f(&q[1]), &mut kej);
                    }
                }
                let lama = t.pos;
                t.langkah(dt, &i, &medan, &mut kej);
                tempuh += t.pos.distance(lama);
                n += 1;
            }
            let acuan = Vec3::new(f(&w[1][1]), f(&w[1][2]), f(&w[1][3]));
            selisih_maks = selisih_maks.max(t.pos.distance(acuan) / tempuh.max(20.0));
            laju_maks = laju_maks.max((t.laju - f(&w[1][6])).abs() / f(&w[1][6]).max(1.0));
        }
        println!("{nama:20} tempuh {tempuh:6.0} m  selisih {:.3}%  laju {:.3}%", selisih_maks * 100.0, laju_maks * 100.0);
        if selisih_maks > 0.02 || laju_maks > 0.02 {
            gagal.push(nama);
        }
    }
    assert!(gagal.is_empty(), "menyimpang dari referensi: {gagal:?}");
}

#[test]
fn langkah_sangat_panjang_dipotong() {
    let medan = Rumus(vec![]);
    let mut t = Penerbang::baru(SifatNaga::BARA);
    t.taruh(Vec3::new(0.0, 60.0, 0.0), 0.0);
    let lama = t.pos;
    t.langkah(30.0, &Masukan::default(), &medan, &mut vec![]);
    assert!(t.pos.distance(lama) < 7.0, "{}", t.pos.distance(lama));
}

#[test]
fn masukan_rusak_tidak_merusak_posisi() {
    let medan = Rumus(vec![]);
    let mut t = Penerbang::baru(SifatNaga::BARA);
    let i = Masukan { x: f32::NAN, y: f32::INFINITY, lihat_x: f32::NAN, ..Default::default() };
    for _ in 0..200 {
        t.langkah(1.0 / 60.0, &i, &medan, &mut vec![]);
    }
    t.langkah(f32::NAN, &i, &medan, &mut vec![]);
    assert!(t.pos.is_finite() && t.kecepatan.is_finite());
}

#[test]
fn bisa_mendarat_lalu_terbang_lagi() {
    let medan = Rumus(vec![]);
    let (mut t, mut kej) = (Penerbang::baru(SifatNaga::BARA), vec![]);
    // bukit landai di x = 330
    t.taruh(Vec3::new(330.0, 95.0, -60.0), 0.0);
    t.alih_darat(&medan, &mut kej);
    for _ in 0..1200 {
        t.langkah(1.0 / 60.0, &Masukan::default(), &medan, &mut kej);
    }
    assert_eq!(t.keadaan, sb_sim::Keadaan::DiTanah, "{kej:?}");
    let y = t.pos.y;
    for _ in 0..90 {
        t.langkah(1.0 / 60.0, &Masukan { kepak: true, ..Default::default() }, &medan, &mut kej);
    }
    assert_eq!(t.keadaan, sb_sim::Keadaan::Terbang);
    assert!(t.pos.y > y + 4.0);
}
