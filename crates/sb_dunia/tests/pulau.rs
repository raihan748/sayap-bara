use sb_dunia::arunika::{DESA, GUNUNG};
use sb_dunia::{Arunika, JenisRumah, N, PARUH, Pembangun, Pulau, SEL};
use sb_kontrak::matahari::arah_matahari;
use sb_kontrak::{Acak, Medan};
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

/// Sapuan bayangan dibandingkan dengan menembakkan sinar satu per satu lewat medan.
#[test]
fn sapuan_surya_cocok_dengan_tembakan_sinar() {
    let mut r = Acak::baru(11);
    let (mut gelap, mut terang, mut salah) = (0, 0, 0);
    for _ in 0..500 {
        let (i, j) = ((r.f() * (N - 1) as f32) as usize, (r.f() * (N - 1) as f32) as usize);
        let (x, z) = ((i as f32 + 0.5) * SEL - PARUH, (j as f32 + 0.5) * SEL - PARUH);
        for (sore, porsi) in [(0, 0.1f32), (0, 0.25), (0, 0.5), (1, 0.1), (1, 0.25), (1, 0.5)] {
            let jam = if sore == 1 { 0.75 - 0.25 * porsi } else { 0.25 + 0.25 * porsi };
            let s = arah_matahari(jam);
            let datar = s.x.hypot(s.z);
            let y0 = PULAU.tanah(x, z).max(0.0);
            // jarak tegak terkecil antara sinar dan tanah di sepanjang jalannya
            let mut lega = f32::MAX;
            let mut d = 12.0;
            while d < 4200.0 && y0 + d * s.y / datar < 620.0 {
                let (px, pz) = (x + s.x / datar * d, z + s.z / datar * d);
                if px.abs() > PARUH || pz.abs() > PARUH {
                    break;
                }
                lega = lega.min(y0 + d * s.y / datar - PULAU.tanah(px, pz));
                d += 4.0;
            }
            let mulai = PULAU.surya[(j * N + i) * 2 + sore] as f32 / 255.0;
            if lega < -6.0 {
                gelap += 1;
                salah += i32::from(mulai < porsi - 0.02);
            } else if lega > 32.0 {
                // lebih lega daripada pohon dan gapura tertinggi: pasti terang
                terang += 1;
                salah += i32::from(mulai > porsi + 0.08);
            }
        }
    }
    println!("gelap {gelap}, terang {terang}, salah {salah}");
    assert!(gelap > 150 && terang > 150);
    assert!(salah * 100 <= gelap + terang, "{salah} dari {}", gelap + terang);
}

use sb_kontrak::isi::JenisTitik;

const JUMLAH: [(JenisTitik, usize); 9] = [
    (JenisTitik::Desa, 1),
    (JenisTitik::Menara, 8),
    (JenisTitik::Peti, 15),
    (JenisTitik::Balapan, 4),
    (JenisTitik::Teka, 5),
    (JenisTitik::SarangNaga, 4),
    (JenisTitik::Warga, 6),
    (JenisTitik::Arena, 6),
    (JenisTitik::Sarang, 1),
];

fn periksa(n: u8, p: &Pulau) -> Vec<String> {
    let mut salah = vec![];
    let mut cek = |ok: bool, pesan: String| {
        if !ok {
            salah.push(format!("pulau {n}: {pesan}"));
        }
    };
    cek(p.tinggi.iter().all(|h| h.is_finite()), "NaN tinggi".into());
    for (jenis, banyak) in JUMLAH {
        let ada: Vec<_> = p.titik.iter().filter(|t| t.jenis == jenis).collect();
        cek(ada.len() == banyak, format!("{jenis:?} {} dari {banyak}", ada.len()));
        cek((0..banyak).all(|i| ada.iter().any(|t| usize::from(t.nomor) == i)), format!("nomor {jenis:?}"));
    }
    for (i, a) in p.titik.iter().enumerate() {
        cek(a.pos.is_finite(), format!("NaN {a:?}"));
        for b in &p.titik[..i] {
            cek((a.pos.x - b.pos.x).hypot(a.pos.z - b.pos.z) >= 60.0, format!("rapat {a:?} {b:?}"));
        }
        if matches!(a.jenis, JenisTitik::Desa | JenisTitik::Warga) {
            let (mut lo, mut hi) = (a.pos.y, a.pos.y);
            for k in 0..16 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
                let h = p.tanah(a.pos.x + c * 8.0, a.pos.z + s * 8.0);
                (lo, hi) = (lo.min(h), hi.max(h));
            }
            cek(a.pos.y > 1.0 && hi - lo <= 5.0 && !p.lantai(a.pos.x, a.pos.z, 500.0).lahar, format!("tidak landai {a:?} {}", hi - lo));
        }
        if a.jenis == JenisTitik::Sarang && n != 0 {
            let (mut lo, mut hi) = (a.pos.y, a.pos.y);
            for k in 0..64 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_8).sin_cos();
                let h = p.tanah(a.pos.x + c * (30.0 + (k / 16) as f32 * 30.0), a.pos.z + s * (30.0 + (k / 16) as f32 * 30.0)).max(0.0);
                (lo, hi) = (lo.min(h), hi.max(h));
            }
            cek(hi - lo <= 6.0, format!("arena bos tidak rata {}", hi - lo));
        }
    }
    cek(p.gerbang.len() == 4, "balapan".into());
    for (k, g) in p.gerbang.iter().enumerate() {
        cek((12..=20).contains(&g.len()), format!("balapan {k}: {} gerbang", g.len()));
        for q in g {
            let atas = q.y - p.lantai(q.x, q.z, q.y).tinggi;
            cek(q.is_finite() && (19.9..=70.1).contains(&atas), format!("balapan {k}: {atas} m di atas lantai"));
        }
        for w in g.windows(2) {
            let jarak = w[0].distance(w[1]);
            cek((90.0..=180.0).contains(&jarak), format!("balapan {k}: jarak {jarak}"));
            cek((1..40).all(|i| { let q = w[0].lerp(w[1], i as f32 / 40.0); q.y > p.tanah(q.x, q.z).max(0.0) + 2.0 }), format!("balapan {k}: menembus tanah"));
        }
        for w in g.windows(3) {
            let (a, b) = (w[1] - w[0], w[2] - w[1]);
            let belok = glam::Vec2::new(a.x, a.z).angle_to(glam::Vec2::new(b.x, b.z)).abs().to_degrees();
            cek(belok <= 70.0, format!("balapan {k}: belok {belok}"));
        }
    }
    cek(!p.arus.is_empty() && p.batas().jari > 1000.0 && p.rumah.len() >= 10, "arus/batas/rumah".into());
    cek(p.pohon.len() < 16_000 && p.pohon.len() > 100, format!("pohon {}", p.pohon.len()));
    salah
}

#[test]
fn tujuh_pulau() {
    let hasil: Vec<(Vec<String>, Vec<usize>)> = std::thread::scope(|s| {
        let kerja: Vec<_> = (0..7u8)
            .map(|n| {
                s.spawn(move || {
                    let p = Pembangun::untuk(n).jadi();
                    let mut salah = periksa(n, &p);
                    let q = Pembangun::untuk(n).jadi();
                    if p.tinggi != q.tinggi || p.titik != q.titik || p.gerbang != q.gerbang || p.pohon != q.pohon || p.bahan != q.bahan {
                        salah.push(format!("pulau {n}: tidak berulang"));
                    }
                    if n == 0 && p.tinggi != PULAU.tinggi {
                        salah.push("Arunika berubah".into());
                    }
                    let lahar = p.bahan.iter().skip(3).step_by(4).enumerate().find(|(k, v)| **v > 200 && p.tinggi[k / N * (N + 1) + k % N] > 2.0);
                    if n == 4 && !lahar.is_some_and(|(k, _)| p.lantai(((k % N) as f32 + 0.5) * SEL - PARUH, ((k / N) as f32 + 0.5) * SEL - PARUH, 900.0).lahar) {
                        salah.push("tanpa lahar".into());
                    }
                    let mut histo = vec![0usize; 16];
                    for h in &p.tinggi {
                        histo[((h + 40.0) / 40.0).clamp(0.0, 15.0) as usize] += 1;
                    }
                    (salah, histo)
                })
            })
            .collect();
        kerja.into_iter().map(|k| k.join().unwrap()).collect()
    });
    let salah: Vec<&String> = hasil.iter().flat_map(|h| &h.0).collect();
    assert!(salah.is_empty(), "{} salah: {:#?}", salah.len(), &salah[..salah.len().min(25)]);
    for (i, a) in hasil.iter().enumerate() {
        for b in &hasil[..i] {
            let beda: usize = a.1.iter().zip(&b.1).map(|(a, b)| a.abs_diff(*b)).sum();
            assert!(beda > (N * N) / 20, "histogram mirip: {beda}");
        }
    }
}

#[test]
fn tiap_pulau_memakai_bangunan_budayanya_sendiri() {
    use JenisRumah::*;
    let ciri: [&[JenisRumah]; 7] = [
        &[Joglo, Penjor, Meru, Umbul],
        &[Uma, UmaKecil, Kubur, Candi, Tenun],
        &[Bugis, Bajo, Pinisi],
        &[Honai, Hunila, Pagar],
        &[Gadang, Rangkiang, Bolon],
        &[Tongkonan, Alang, Lamin, Enggang],
        &[Kelir, Gunungan, Wayang, Bentar],
    ];
    for (n, ciri) in ciri.into_iter().enumerate() {
        let p = Pembangun::untuk(n as u8).jadi();
        for j in ciri {
            assert!(p.rumah.iter().any(|r| r.jenis == *j), "pulau {n} tidak punya {j:?}");
        }
        for r in &p.rumah {
            let h = p.tanah(r.x, r.z);
            assert!(r.y <= h.max(0.0) + 0.6, "pulau {n}: melayang {r:?} di atas {h}");
            assert!(matches!(r.jenis, Bajo | Pinisi) || h > 0.8, "pulau {n}: di air {r:?}");
        }
    }
    // tongkonan menghadap utara, alang berhadapan dengannya
    let mega = Pembangun::untuk(5).jadi();
    for r in &mega.rumah {
        match r.jenis {
            Tongkonan => assert!(r.hadap.cos() < -0.99, "{r:?}"),
            Alang => assert!(r.hadap.cos() > 0.99, "{r:?}"),
            _ => {}
        }
    }
    // merunya di darat, di tepi telaga gunung
    let meru = PULAU.rumah.iter().find(|r| r.jenis == Meru).unwrap();
    let jauh = (meru.x - sb_dunia::arunika::TELAGA.0).hypot(meru.z - sb_dunia::arunika::TELAGA.1);
    assert!(jauh < 210.0, "meru {jauh} m dari telaga: {meru:?}");
}
