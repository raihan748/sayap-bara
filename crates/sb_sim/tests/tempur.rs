use glam::Vec3;
use sb_kontrak::isi::*;
use sb_kontrak::tampil::{Gambar, Sosok};
use sb_kontrak::tempur::*;
use sb_kontrak::{Acak, Medan, Unsur};
use sb_sim::Tempur;

const DT: f32 = 1.0 / 60.0;
const DIAM: Vec3 = Vec3::new(0.0, 40.0, 0.0);

struct Datar;
impl Medan for Datar {
    fn tanah(&self, _: f32, _: f32) -> f32 {
        0.0
    }
}

fn petarung(id: u8, unsur: Unsur, jenis: JenisKeahlian) -> Petarung {
    Petarung { id, unsur, nyawa_maks: 100.0, serang: 20.0, keahlian: Keahlian { nama: "uji", jenis, jeda: 9.0, kuat: 1.0 }, pusaka: vec![] }
}

fn regu() -> Tempur {
    let mut t = Tempur::default();
    t.atur_regu([
        Some(petarung(0, Unsur::Api, JenisKeahlian::Ledakan)),
        Some(petarung(1, Unsur::Es, JenisKeahlian::Rantai)),
        Some(petarung(2, Unsur::Petir, JenisKeahlian::PeluruPencari)),
    ]);
    t
}

fn langkah(t: &mut Tempur, waktu: f32, bidik: Vec3, masukan: MasukanTempur, kebal: bool) -> Keluaran {
    let mut keluar = Keluaran::default();
    let k = KonteksTempur { waktu, pemain: DIAM, kecepatan: Vec3::ZERO, depan: Vec3::Z, bidik, masukan, medan: &Datar, kebal, di_tanah: false, pulau: 0, kesulitan: 1 };
    t.langkah(DT, &k, &mut keluar);
    keluar
}

fn bidik_ke(t: &Tempur, bos: bool) -> Vec3 {
    let daftar = t.musuh();
    let incar = daftar.iter().find(|m| bos && m.jenis.is_none()).copied().or_else(|| t.sasaran()).or_else(|| daftar.first().copied());
    incar.map_or(Vec3::Z, |m| (m.pos - DIAM).normalize_or(Vec3::Z))
}

#[test]
fn tiap_musuh_bisa_dikalahkan() {
    for jenis in JenisMusuh::SEMUA {
        let mut t = regu();
        let jumlah = if jenis == JenisMusuh::Kembar { 2 } else { 1 };
        for i in 0..jumlah {
            t.munculkan(jenis, DIAM + Vec3::new(i as f32 * 6.0, 0.0, 40.0), 1, Unsur::Tanah);
        }
        let mut mati = 0;
        let mut detik = 0.0;
        for f in 0..60 * 40 {
            let b = bidik_ke(&t, false);
            let k = langkah(&mut t, f as f32 * DT, b, MasukanTempur { sembur: true, ..Default::default() }, false);
            t.hidupkan_lagi();
            mati += k.kejadian.iter().filter(|e| matches!(e, KejadianTempur::MusuhMati { jenis: j, .. } if *j == jenis)).count();
            detik = f as f32 * DT;
            if mati >= jumlah {
                break;
            }
        }
        println!("{jenis:?}: {detik:.1} s");
        assert!(mati >= jumlah, "{jenis:?} tidak tumbang");
    }
}

#[test]
fn tiap_musuh_bisa_melukai() {
    for jenis in JenisMusuh::SEMUA {
        let mut t = regu();
        let jauh = if jenis == JenisMusuh::Ranjau { 18.0 } else { 35.0 };
        t.munculkan(jenis, DIAM + Vec3::Z * jauh, 1, Unsur::Air);
        let luka = (0..60 * 40).any(|f| {
            let k = langkah(&mut t, f as f32 * DT, Vec3::Z, MasukanTempur::default(), false);
            k.kejadian.iter().any(|e| matches!(e, KejadianTempur::Luka { .. }))
        });
        assert!(luka, "{jenis:?} tidak pernah melukai");
    }
}

#[test]
fn tiap_bos_kalah_dalam_satu_sampai_enam_menit() {
    for id in 0..sb_isi::BOS.len() as u8 {
        let mut t = regu();
        t.munculkan_bos(id, DIAM + Vec3::new(0.0, 10.0, 70.0), 1);
        let mut lama = None;
        let mut babak = 0;
        for f in 0..60 * 400 {
            let b = bidik_ke(&t, true);
            let masukan = MasukanTempur { sembur: true, keahlian: f % 30 == 0, ganti: None };
            let k = langkah(&mut t, f as f32 * DT, b, masukan, false);
            t.hidupkan_lagi();
            for e in k.kejadian {
                match e {
                    KejadianTempur::BosBabak { babak: n, .. } => babak = n,
                    KejadianTempur::BosKalah(_) => lama = Some(f as f32 * DT),
                    _ => {}
                }
            }
            if lama.is_some() {
                break;
            }
        }
        println!("bos {id}: {lama:?} s, babak {babak}");
        assert!(lama.is_some_and(|s| (60.0..360.0).contains(&s)), "bos {id}: {lama:?}, sisa {:?}", t.bos());
        assert_eq!(babak, 2);
    }
}

#[test]
fn tiap_reaksi_terpicu() {
    use Unsur::*;
    let tabel = [(Api, Es, "Uap"), (Api, Angin, "Kobaran"), (Petir, Air, "Sengatan"), (Es, Air, "Beku Total"), (Tanah, Air, "Lumpur"), (Petir, Angin, "Badai"), (Tanah, Petir, "Magnet"), (Cahaya, Bayangan, "Gerhana")];
    for (a, b, nama) in tabel {
        let mut t = regu();
        t.munculkan(JenisMusuh::PariInduk, DIAM + Vec3::Z * 40.0, 10, Api);
        let n = t.musuh()[0].nomor;
        let mut k = Keluaran::default();
        t.hantam(n, 5.0, a, &mut k);
        t.hantam(n, 5.0, b, &mut k);
        assert!(k.kejadian.iter().any(|e| matches!(e, KejadianTempur::Reaksi { nama: x, .. } if *x == nama)), "{nama}");
    }
}

#[test]
fn delapan_semburan_hemat_butir() {
    for u in Unsur::SEMUA {
        let mut t = Tempur::default();
        t.atur_regu([Some(petarung(0, u, JenisKeahlian::Perisai)), None, None]);
        let k = langkah(&mut t, 0.0, Vec3::Z, MasukanTempur { sembur: true, ..Default::default() }, false);
        let butir: u16 = k.gambar.iter().map(|g| if let Gambar::Butir { jumlah, .. } = g { *jumlah } else { 0 }).sum();
        assert!(!k.gambar.is_empty() && butir <= 25, "{u:?}: {butir}");
    }
}

#[test]
fn berguling_saat_peluru_dekat_berhadiah_dan_naga_berganti() {
    let mut t = regu();
    t.munculkan(JenisMusuh::Topeng, DIAM + Vec3::Z * 35.0, 1, Unsur::Api);
    let hindar = (0..60 * 20).any(|f| langkah(&mut t, f as f32 * DT, Vec3::Z, MasukanTempur::default(), true).kejadian.contains(&KejadianTempur::HindarTepat));
    assert!(hindar);
    let mut tumbang = false;
    for f in 0..60 * 400 {
        tumbang |= langkah(&mut t, f as f32 * DT, Vec3::Z, MasukanTempur::default(), false).kejadian.contains(&KejadianTempur::Tumbang);
        if tumbang {
            break;
        }
    }
    assert!(tumbang && (0..3).all(|s| t.nyawa(s) <= 0.0));
}

#[test]
fn lima_menit_acak_tanpa_nan() {
    let mut t = regu();
    let mut a = Acak::baru(99);
    let mut terbanyak = 0;
    for f in 0..60 * 300 {
        if f % 40 == 0 {
            let jenis = JenisMusuh::SEMUA[(a.f() * 13.99) as usize];
            let unsur = Unsur::SEMUA[(a.f() * 7.99) as usize];
            t.munculkan(jenis, DIAM + Vec3::new(a.antara(-60.0, 60.0), a.antara(-30.0, 30.0), a.antara(-60.0, 60.0)), 28, unsur);
        }
        if f % 3000 == 0 {
            t.munculkan_bos((a.f() * 7.99) as u8, DIAM + Vec3::Z * 70.0, 20);
        }
        if f % 500 == 0 {
            t.hidupkan_lagi();
        }
        let bidik = Vec3::new(a.antara(-1.0, 1.0), a.antara(-0.5, 0.5), a.antara(-1.0, 1.0));
        let masukan = MasukanTempur { sembur: a.f() < 0.8, keahlian: a.f() < 0.1, ganti: (a.f() < 0.02).then(|| (a.f() * 3.0) as u8) };
        let k = langkah(&mut t, f as f32 * DT, bidik, masukan, a.f() < 0.1);
        terbanyak = terbanyak.max(k.gambar.len());
        assert!(k.gambar.len() <= 700 && k.guncang.is_finite());
        if f % 20 == 0 {
            let teks = format!("{:?}{:?}{:?}", k.gambar, k.naga, t.musuh());
            assert!(!teks.contains("NaN") && !teks.contains("inf"), "bingkai {f}");
        }
        assert!(t.musuh().iter().filter(|m| m.jenis.is_some()).count() <= 24);
    }
    println!("gambar terbanyak {terbanyak}");
}

#[test]
fn bos_bertulang_meraung_saat_muncul_lalu_menyerang_dengan_gerak_utuh() {
    for id in [0, 1, 2, 3, 7] {
        let mut t = regu();
        t.munculkan_bos(id, DIAM + Vec3::new(0.0, 10.0, 70.0), 1);
        let (mut catatan, mut serangan) = (vec![], 0);
        for f in 0..60 * 40 {
            let b = bidik_ke(&t, true);
            let k = langkah(&mut t, f as f32 * DT, b, MasukanTempur::default(), true);
            let aksi = k.gambar.iter().find_map(|g| match g {
                Gambar::Sosok { jenis, aksi, .. } if jenis.bertulang().is_some() => Some(*aksi),
                _ => None,
            });
            catatan.push(aksi.unwrap_or_else(|| panic!("bos {id} hilang di bingkai {f}")));
        }
        assert_eq!(catatan[2][0], 2.0, "bos {id} tidak meraung saat muncul");
        for w in catatan.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!((0.0..=1.0).contains(&b[1]) && [0.0, 1.0, 2.0].contains(&b[0]), "bos {id}: {b:?}");
            // gerak yang sama maju mulus, tidak melompat ke tengah
            assert!(a[0] != b[0] || b[1] - a[1] < 0.08, "bos {id} melompat {a:?} -> {b:?}");
            serangan += usize::from(b[0] == 1.0 && a[0] != 1.0);
        }
        assert!(serangan >= 2, "bos {id} hanya menyerang {serangan} kali dalam 40 detik");
    }
}

/// Sang Gerhana tidak mati: sesudah kenyang ia memejamkan mata, turun pelan, lalu memudar.
#[test]
fn sang_gerhana_makin_terang_lalu_tertidur() {
    let mut t = regu();
    t.munculkan_bos(7, DIAM + Vec3::new(0.0, 10.0, 70.0), 1);
    let (mut nyala, mut tidur) = (vec![], vec![]);
    for f in 0..60 * 400 {
        let b = bidik_ke(&t, true);
        let k = langkah(&mut t, f as f32 * DT, b, MasukanTempur { sembur: true, ..Default::default() }, true);
        for g in &k.gambar {
            if let Gambar::Sosok { jenis: Sosok::Gerhana, pos, warna, luka, nyala: n, aksi, .. } = g {
                if aksi[0] == 3.0 { tidur.push((aksi[1], warna[3], pos.y)) } else { nyala.push(n - luka * 0.3) }
            }
        }
        if !tidur.is_empty() && !k.gambar.iter().any(|g| matches!(g, Gambar::Sosok { jenis: Sosok::Gerhana, .. })) {
            break;
        }
    }
    // tanpa kilat luka, cahayanya hanya mengikuti seberapa kenyang ia
    let akhir = nyala[nyala.len() * 9 / 10..].iter().copied().fold(0.0, f32::max);
    assert!(nyala[0] < 0.40 && akhir > 0.6, "cahayanya {} -> {akhir}", nyala[0]);
    assert!((400..=425).contains(&tidur.len()), "tidurnya {} bingkai", tidur.len());
    assert!(tidur.windows(2).all(|w| w[1].0 >= w[0].0 && w[1].1 <= w[0].1 && w[1].2 <= w[0].2), "tidurnya tidak mulus");
    let akhir = tidur.last().unwrap();
    assert!(akhir.0 == 0.6 && akhir.1 < 0.05, "belum terpejam atau belum pudar: {akhir:?}");
}

#[test]
fn anak_pari_induk_sekuat_induknya() {
    let mut t = regu();
    t.munculkan(JenisMusuh::PariInduk, DIAM + Vec3::Z * 60.0, 30, Unsur::Air);
    t.munculkan(JenisMusuh::Bayang, DIAM + Vec3::Z * 600.0, 30, Unsur::Air);
    let mut anak = None;
    for f in 0..60 * 30 {
        langkah(&mut t, f as f32 * DT, Vec3::NEG_Z, MasukanTempur::default(), true);
        t.hidupkan_lagi();
        anak = t.musuh().iter().filter(|m| m.jenis == Some(JenisMusuh::Bayang)).map(|m| m.nomor).nth(1);
        if anak.is_some() {
            break;
        }
    }
    let anak = anak.expect("Pari Induk tidak pernah bertelur");
    // luka yang sama harus mengurangi porsi nyawa yang sama
    let mut sisa = |n: u32| {
        t.hantam(n, 40.0, Unsur::Tanah, &mut Keluaran::default());
        t.musuh().iter().find(|m| m.nomor == n).map_or(0.0, |m| m.nyawa)
    };
    let (anak, saudara) = (sisa(anak), sisa(2));
    assert!(anak > 0.0 && (anak - saudara).abs() < 0.02, "sisa nyawa anak {anak}, saudaranya {saudara}");
}
