use glam::{Vec2, Vec3};
use sb_kontrak::tampil::Gambar;
use sb_kontrak::ulti::{KonteksUlti, StatusUlti, TipeUlti};
use sb_kontrak::{Keluaran, Medan, Unsur};
use sb_sim::ulti::{ganda, mulai};

struct Datar;
impl Medan for Datar {
    fn tanah(&self, _: f32, _: f32) -> f32 {
        0.0
    }
}

const DT: f32 = 1.0 / 60.0;

fn periksa_angka(k: &Keluaran) {
    for g in &k.gambar {
        let s = format!("{g:?}");
        assert!(!s.contains("NaN") && !s.contains("inf"), "{s}");
    }
    for n in &k.naga {
        assert!(n.keadaan.pos.is_finite() && n.keadaan.putaran.is_finite());
        assert!((3.0..=8.0).contains(&n.skala) && (0.6..=1.0).contains(&n.hantu));
    }
}

/// Menjalankan jurus sampai selesai; kembalikan (detik, total porsi).
fn jalankan(id: u8, tingkat: u8, pertama: bool, sasaran: &[Vec3], tekan_pada: &[u32]) -> (f32, f32) {
    let mut j = mulai(id, tingkat, pertama);
    let (mut total, mut putih, mut kilat) = (0.0, 0u32, Vec::new());
    for n in 0..1500u32 {
        let mut keluar = Keluaran::default();
        let mut hantam = vec![];
        let t = n as f32 * DT;
        let status = j.langkah(
            DT,
            &mut KonteksUlti {
                waktu: t,
                pemilik: Vec3::new(0.0, 40.0, 0.0),
                arah: Vec3::Z,
                kemudi: Vec2::new((t * 1.3).sin(), (t * 0.9).cos()),
                tekan: tekan_pada.contains(&n),
                medan: &Datar,
                sasaran,
                keluar: &mut keluar,
                hantam: &mut hantam,
            },
        );
        for (i, p) in hantam {
            assert!((i as usize) < sasaran.len() && p.is_finite() && p >= 0.0);
            total += p;
        }
        assert!(keluar.gambar.len() <= 260, "jurus {id}: {} gambar", keluar.gambar.len());
        let butir: u32 = keluar.gambar.iter().map(|g| if let Gambar::Butir { jumlah, .. } = g { u32::from(*jumlah) } else { 0 }).sum();
        assert!(butir <= 60 && keluar.naga.len() <= 3);
        let terang = keluar.gambar.iter().any(|g| matches!(g, Gambar::Tirai { warna: [r, g, b, a] } if *r > 0.7 && *g > 0.7 && *b > 0.7 && *a > 0.1));
        if terang && putih == 0 {
            kilat.push(t);
        }
        putih = if terang { putih + 1 } else { 0 };
        assert!(putih as f32 * DT <= 0.151);
        periksa_angka(&keluar);
        assert!((0.0..=1.0).contains(&keluar.guncang) && j.laju_waktu() > 0.0 && j.laju_waktu() <= 1.0);
        if let Some((mata, tatap, w)) = j.kamera() {
            assert!(mata.is_finite() && tatap.is_finite() && (0.0..=1.0).contains(&w));
        }
        if status == StatusUlti::Selesai {
            assert!(kilat.windows(4).all(|w| w[3] - w[0] > 1.0));
            return (t, total);
        }
    }
    panic!("jurus {id} tidak selesai");
}

fn sasaran() -> Vec<Vec3> {
    (0..12).map(|i| Vec3::new((i as f32).sin() * 30.0, 30.0 + i as f32, 80.0 + (i as f32).cos() * 30.0)).collect()
}

fn batas(id: u8, tipe: TipeUlti) -> (f32, f32) {
    match (id, tipe) {
        (36, _) => (7.8, 8.2),
        (24..36, _) => (5.0, 6.0),
        (_, TipeUlti::Sinema) => (3.0, 4.0),
        (_, TipeUlti::Kendali) => (6.0, 8.0),
        (_, TipeUlti::Wilayah) => (10.0, 12.0),
        (_, TipeUlti::Wujud) => (14.8, 15.2),
    }
}

#[test]
fn semua_jurus_selesai_tepat_waktu_dan_porsinya_utuh() {
    assert_eq!(sb_isi::ULTI.len(), 37);
    for id in 0..37u8 {
        for tingkat in 1..=3 {
            let tipe = mulai(id, tingkat, false).tipe();
            let (detik, total) = jalankan(id, tingkat, false, &sasaran(), &[]);
            let (a, z) = batas(id, tipe);
            assert!(detik >= a - 0.05 && detik <= z + 0.05, "jurus {id}: {detik} detik");
            assert!((total - 1.0).abs() < 0.03, "jurus {id} tingkat {tingkat}: {total}");
            let (panjang, total) = jalankan(id, tingkat, true, &sasaran(), &[]);
            assert!((panjang - detik - 1.0).abs() < 0.1 && (total - 1.0).abs() < 0.03, "jurus {id} pertama");
            jalankan(id, tingkat, false, &[], &[60]);
        }
    }
}

#[test]
fn dilewati_tanpa_kehilangan_kerusakan_dan_ada_tekan_tepat() {
    for id in 0..37u8 {
        // Dua tekanan awal: yang kedua melewati pada jurus sinema.
        let (_, total) = jalankan(id, 3, false, &sasaran(), &[30, 40]);
        assert!((total - 1.0).abs() < 0.03, "jurus {id}: {total}");
        let tipe = mulai(id, 1, false).tipe();
        if tipe == TipeUlti::Sinema {
            let terbaik = (20..400).step_by(20).map(|n| jalankan(id, 1, false, &sasaran(), &[n]).1).fold(0.0, f32::max);
            assert!((terbaik - 1.2).abs() < 0.03, "jurus {id}: {terbaik}");
        }
    }
}

#[test]
fn susunan_babak_semua_jurus_berbeda() {
    for (i, a) in sb_isi::ULTI.iter().enumerate() {
        let porsi: f32 = a.babak.iter().filter(|b| b.tingkat == 1).map(|b| b.porsi).sum();
        assert!((porsi - 1.0).abs() < 1e-3, "{}: {porsi}", a.nama);
        assert!([2, 3].iter().all(|t| a.babak.iter().any(|b| b.tingkat == *t)));
        for b in sb_isi::ULTI.iter().skip(i + 1) {
            let ringkas = |d: &sb_kontrak::isi::DataUlti| d.babak.iter().map(|b| (b.pola, b.jumlah, b.jari as u32)).collect::<Vec<_>>();
            assert_ne!(ringkas(a), ringkas(b), "{} dan {}", a.nama, b.nama);
        }
    }
}

#[test]
fn dua_belas_pasangan_ganda_urutan_bebas() {
    let mut ada = vec![];
    for a in Unsur::SEMUA {
        for b in Unsur::SEMUA {
            assert_eq!(ganda(a, b), ganda(b, a));
            if let Some(id) = ganda(a, b) {
                ada.push(id);
            }
        }
    }
    ada.sort_unstable();
    ada.dedup();
    assert_eq!(ada, (24..36).collect::<Vec<u8>>());
}
