use sb_isi::{BANGUNAN, KARTU, MISI, NAGA, PULAU, PUSAKA};
use sb_kontrak::isi::*;
use std::collections::HashSet;

fn teks(t: &str, batas: usize) {
    assert!(!t.trim().is_empty());
    assert!(t.chars().count() <= batas, "terlalu panjang ({}): {t}", t.chars().count());
}

fn sah((jenis, n): Tempat) {
    let batas = match jenis {
        JenisTitik::Menara => 8,
        JenisTitik::Peti => 15,
        JenisTitik::Balapan | JenisTitik::SarangNaga => 4,
        JenisTitik::Teka => 5,
        JenisTitik::Warga | JenisTitik::Arena => 6,
        JenisTitik::Desa | JenisTitik::Sarang => 1,
    };
    assert!(n < batas, "{jenis:?} {n}");
}

#[test]
fn jumlah_dan_urutan() {
    assert_eq!((NAGA.len(), PULAU.len(), MISI.len()), (24, 7, 42));
    assert_eq!((PUSAKA.len(), BANGUNAN.len(), KARTU.len()), (12, 8, 30));
    let urut = "Bara Suluh Lahar Beku Embun Gletser Guntur Kilat Halilintar Bayu Layang Puyuh Fajar Senja Kencana Arang Wengi Kala Watu Rimba Gading Segara Karang Palung";
    assert_eq!(NAGA.iter().map(|n| n.nama).collect::<Vec<_>>().join(" "), urut);
    for (i, m) in MISI.iter().enumerate() {
        assert_eq!(m.pulau as usize, i / 6);
    }
    assert_eq!(PULAU.iter().map(|p| p.level).collect::<Vec<_>>(), [2, 7, 12, 16, 20, 24, 28]);
}

#[test]
fn naga_wajar() {
    for (i, n) in NAGA.iter().enumerate() {
        teks(n.nama, 20);
        teks(n.peran, 30);
        teks(n.kisah, 140);
        teks(n.keahlian.nama, 30);
        let s = n.sifat;
        assert!([s.laju, s.belok, s.angkat, s.stamina, s.nyawa].iter().all(|v| (0.8..=1.3).contains(v)), "{}", n.nama);
        assert!((0.8..=1.35).contains(&n.serang) && (8.0..=14.0).contains(&n.keahlian.jeda));
        assert!(NAGA.iter().skip(i + 1).all(|l| l.sifat != n.sifat && l.warna != n.warna));
    }
}

#[test]
fn tiap_naga_didapat_tepat_sekali() {
    let mut sarang = HashSet::new();
    for (i, n) in NAGA.iter().enumerate() {
        let diberi: Vec<usize> = MISI.iter().enumerate().filter(|(_, m)| m.hadiah.naga == Some(i as u8)).map(|(j, _)| j).collect();
        match n.dapat {
            CaraDapat::Misi(m) => assert_eq!(diberi, [m as usize], "{}", n.nama),
            CaraDapat::Jinak { pulau, nomor } => {
                assert!(diberi.is_empty() && pulau < 7 && sarang.insert((pulau, nomor)));
                sah((JenisTitik::SarangNaga, nomor));
            }
            CaraDapat::Awal | CaraDapat::Rahasia => assert!(diberi.is_empty(), "{}", n.nama),
        }
    }
    assert!(MISI.iter().all(|m| m.hadiah.naga.is_none_or(|n| (n as usize) < NAGA.len())));
}

#[test]
fn misi_sah() {
    let mut sebelum = None;
    let mut xp = 0;
    let mut pusaka = HashSet::new();
    for (i, m) in MISI.iter().enumerate() {
        let pulau = &PULAU[m.pulau as usize];
        teks(m.nama, 40);
        teks(m.ringkas, 80);
        assert!((3..=5).contains(&m.tujuan.len()), "{}", m.nama);
        assert_eq!(m.sela.len(), m.tujuan.len(), "{}", m.nama);
        assert!(!m.buka.is_empty() && !m.tutup.is_empty());
        for bagian in m.sela {
            assert!((1..=3).contains(&bagian.len()), "{}", m.nama);
        }
        for u in m.buka.iter().chain(m.tutup).chain(m.sela.iter().copied().flatten()) {
            teks(u.teks, 140);
        }
        if i % 6 == 0 {
            sebelum = None;
        }
        let musuh_sah = |d: &[(JenisMusuh, u8)]| assert!(d.iter().all(|(j, n)| *n > 0 && pulau.musuh.contains(j)), "{}", m.nama);
        for t in m.tujuan {
            let jenis = std::mem::discriminant(t);
            assert_ne!(sebelum, Some(jenis), "{}: jenis berulang", m.nama);
            sebelum = Some(jenis);
            let t_teks = match *t {
                Tujuan::Ke { di, teks } | Tujuan::Kumpul { di, teks, .. } => {
                    sah(di);
                    teks
                }
                Tujuan::Kalahkan { di, musuh, teks } | Tujuan::Pertahankan { di, musuh, teks, .. } => {
                    sah(di);
                    musuh_sah(musuh);
                    teks
                }
                Tujuan::Gerbang { nomor, teks, .. } => {
                    sah((JenisTitik::Balapan, nomor));
                    teks
                }
                Tujuan::Kawal { dari, ke, musuh, teks } => {
                    sah(dari);
                    sah(ke);
                    musuh_sah(musuh);
                    teks
                }
                Tujuan::Kejar { dari: di, teks, .. } | Tujuan::Gelap { ke: di, teks, .. } => {
                    sah(di);
                    teks
                }
                Tujuan::Jemput { nomor, siapa, teks: t } => {
                    sah((JenisTitik::Warga, nomor));
                    teks(siapa, 30);
                    t
                }
                Tujuan::Bos { bos, teks } => {
                    assert!(bos == m.pulau || (i == 41 && bos == 7), "{}", m.nama);
                    teks
                }
            };
            teks(t_teks, 60);
        }
        if i % 6 == 5 {
            assert!(m.tujuan.iter().any(|t| matches!(t, Tujuan::Bos { .. })));
        }
        if i % 6 == 2 || i % 6 == 5 {
            assert_eq!(m.hadiah.inti, Some(pulau.unsur), "{}", m.nama);
        }
        assert!(m.hadiah.xp > xp && (60..=400).contains(&m.hadiah.sisik));
        xp = m.hadiah.xp;
        if let Some(p) = m.hadiah.pusaka {
            assert!((p as usize) < PUSAKA.len() && pusaka.insert(p));
        }
    }
    assert_eq!((MISI[0].hadiah.xp, xp), (150, 2600));
    for p in 0..7 {
        assert!(MISI.iter().filter(|m| m.pulau == p).flat_map(|m| m.tujuan).any(|t| matches!(t, Tujuan::Jemput { .. })));
    }
    for (i, bos) in [(39, 6), (40, 6), (41, 7)] {
        assert!(MISI[i].tujuan.iter().any(|t| matches!(t, Tujuan::Bos { bos: b, .. } if *b == bos)));
    }
}

#[test]
fn pulau_dan_niaga() {
    for (i, p) in PULAU.iter().enumerate() {
        teks(p.nama, 30);
        teks(p.kalimat, 80);
        teks(p.adat, 80);
        assert_eq!(p.bos as usize, i);
        assert!(!p.musuh.is_empty());
    }
    for (i, p) in PUSAKA.iter().enumerate() {
        teks(p.nama, 30);
        teks(p.kalimat, 80);
        assert!((200..=900).contains(&p.harga));
        assert!(PUSAKA.iter().skip(i + 1).all(|l| l.efek != p.efek));
    }
    for b in BANGUNAN {
        teks(b.nama, 30);
        b.manfaat.iter().for_each(|m| teks(m, 60));
    }
    for (judul, isi) in KARTU {
        teks(judul, 30);
        teks(isi, 140);
    }
}
