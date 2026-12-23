use sb_dunia::arunika::{DESA, GUNUNG};
use sb_dunia::{Arunika, JenisRumah, N, PARUH, Pembangun, Pulau, SEL};
use sb_kontrak::Medan;
use std::sync::LazyLock;

static PULAU: LazyLock<Pulau> = LazyLock::new(|| Pembangun::baru(7341).jadi());

#[test]
fn benih_sama_hasilnya_identik() {
    let b = Pembangun::baru(7341).jadi();
    assert!(b.tinggi == PULAU.tinggi && b.normal == PULAU.normal && b.bahan == PULAU.bahan && b.surya == PULAU.surya);
    assert_eq!(b.pohon, PULAU.pohon);
    assert_eq!(b.rumah, PULAU.rumah);
}

#[test]
fn tepi_peta_di_bawah_laut() {
    for i in 0..=N {
        for (a, b) in [(i, 0), (i, N), (0, i), (N, i)] {
            assert!(PULAU.tinggi[b * (N + 1) + a] < -5.0, "tepi {a},{b}");
        }
    }
}

#[test]
fn tinggi_di_luar_peta_tidak_panik() {
    for (x, z) in [(1e6, -1e6), (f32::NAN, 0.0), (f32::INFINITY, f32::NEG_INFINITY), (PARUH, PARUH), (-PARUH, -PARUH)] {
        assert!(PULAU.tanah(x, z).is_finite());
        assert!(PULAU.lantai(x, z, 50.0).tinggi.is_finite());
    }
}

#[test]
fn desa_rata() {
    let (mut bawah, mut atas) = (f32::MAX, f32::MIN);
    for i in 0..3600 {
        let (a, r) = (i as f32 * 0.1, 90.0 * (i as f32 / 3600.0).sqrt());
        let h = PULAU.tanah(DESA.0 + a.cos() * r, DESA.1 + a.sin() * r);
        (bawah, atas) = (bawah.min(h), atas.max(h));
    }
    assert!(atas - bawah <= 3.0, "beda tinggi {}", atas - bawah);
}

#[test]
fn pohon_dan_rumah_di_tempat_yang_benar() {
    assert!(PULAU.pohon.len() > 6000 && PULAU.pohon.len() < 16000, "{}", PULAU.pohon.len());
    for p in &PULAU.pohon {
        assert!(PULAU.tanah(p.x, p.z) > 0.5, "pohon di air {p:?}");
        assert!(Arunika::jarak_desa(p.x, p.z) > 45.0, "pohon di alun-alun {p:?}");
    }
    assert!(PULAU.rumah.len() >= 35);
    for (i, a) in PULAU.rumah.iter().enumerate() {
        assert!(PULAU.tanah(a.x, a.z) > 1.0, "rumah di air {a:?}");
        for b in &PULAU.rumah[..i] {
            assert!((a.x - b.x).hypot(a.z - b.z) > 6.0, "rumah bertumpuk {a:?} {b:?}");
        }
    }
    assert_eq!(PULAU.rumah.iter().filter(|r| r.jenis == JenisRumah::Pendopo).count(), 1);
}

#[test]
fn puncak_disinari_lebih_dulu_daripada_lembah_baratnya() {
    let (mut puncak, mut atas) = ((0, 0), f32::MIN);
    for j in 0..N {
        for i in 0..N {
            let h = PULAU.tinggi[j * (N + 1) + i];
            if h > atas {
                (atas, puncak) = (h, (i, j));
            }
        }
    }
    let di = |i: usize, j: usize| PULAU.surya[(j * N + i) * 2];
    let lembah = di(puncak.0 - (260.0 / SEL) as usize, puncak.1);
    assert!(di(puncak.0, puncak.1) + 20 < lembah, "puncak {} lembah {lembah}", di(puncak.0, puncak.1));
    assert!(((puncak.0 as f32 * SEL - PARUH) - GUNUNG.0).abs() < 200.0);
}

#[test]
fn laut_dalam_umumnya_disinari_sepanjang_hari() {
    // karst boleh membayangi sebagian laut, jadi yang diperiksa nilai tengahnya
    for paruh in 0..2 {
        let mut v: Vec<u8> = (0..N * N)
            .filter(|k| PULAU.tinggi[k / N * (N + 1) + k % N] < -20.0)
            .map(|k| PULAU.surya[k * 2 + paruh])
            .collect();
        v.sort_unstable();
        assert!(v[v.len() / 2] < 10, "paruh {paruh}: {}", v[v.len() / 2]);
    }
}
