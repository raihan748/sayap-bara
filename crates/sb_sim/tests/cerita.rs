use glam::Vec3;
use sb_kontrak::isi::*;
use sb_kontrak::tempur::*;
use sb_kontrak::ui::AksiUi;
use sb_kontrak::{Medan, Simpanan};
use sb_sim::Cerita;
use sb_sim::cerita::{tugas_harian, xp_perlu};

struct Datar;
impl Medan for Datar {
    fn tanah(&self, _: f32, _: f32) -> f32 {
        0.0
    }
}

/// Medan dengan semua jenis titik, untuk isi sampingan.
struct Pulau(Vec<Titik>, Vec<Vec3>);
impl Medan for Pulau {
    fn tanah(&self, _: f32, _: f32) -> f32 {
        0.0
    }
    fn titik(&self) -> &[Titik] {
        &self.0
    }
    fn gerbang(&self, _: u8) -> &[Vec3] {
        &self.1
    }
}

fn konteks<'a>(medan: &'a dyn Medan, pos: Vec3, kejadian: &'a [KejadianTempur]) -> KonteksCerita<'a> {
    KonteksCerita { waktu: 0.0, pos, kecepatan: Vec3::Z, di_tanah: false, medan, musuh_hidup: 0, kejadian, detik_dinding: 1.8e9, hari: 20_000 }
}

/// Terbang lurus ke tujuan, mengalahkan musuh satu per satu, mendarat bila sampai.
fn bot(c: &mut Cerita, medan: &dyn Medan, sampai: impl Fn(&Cerita) -> bool) -> (Vec3, Vec<PerintahCerita>) {
    let (mut pos, mut hidup, mut bos, mut t, mut semua) = (Vec3::new(0.0, 30.0, 0.0), 0usize, None::<(u8, u32)>, 0u32, vec![]);
    c.masuk(&konteks(medan, pos, &[]), &mut vec![]);
    while !sampai(c) {
        t += 1;
        assert!(t < 2_000_000, "buntu di misi {:?}: {:?}", c.misi_jalan(), c.tujuan());
        let dt = 0.05;
        let mut kejadian = vec![];
        if hidup > 0 && t % 6 == 0 {
            hidup -= 1;
            kejadian.push(KejadianTempur::MusuhMati { jenis: JenisMusuh::Bayang, pos, xp: 0 });
        }
        if let Some((b, saat)) = bos
            && t > saat
        {
            kejadian.push(KejadianTempur::BosKalah(b));
            bos = None;
        }
        let mut di_tanah = false;
        if let Some(p) = c.tujuan().pos {
            pos = pos.move_towards(p, 60.0 * dt);
            di_tanah = pos.distance(p) < 3.0;
        }
        let k = KonteksCerita { waktu: t as f32 * dt, di_tanah, musuh_hidup: hidup, ..konteks(medan, pos, &kejadian) };
        let (mut keluar, mut gambar) = (vec![], vec![]);
        c.langkah(dt, &k, &mut keluar, &mut gambar);
        assert!(gambar.len() <= 120);
        for p in &keluar {
            match p {
                PerintahCerita::Munculkan { .. } => hidup += 1,
                PerintahCerita::MunculkanBos { bos: b, .. } => bos = Some((*b, t + 40)),
                PerintahCerita::BersihkanMusuh => (hidup, bos) = (0, None),
                PerintahCerita::Letakkan { pos: p, .. } => pos = *p,
                PerintahCerita::PindahPulau(_) => {
                    pos = Vec3::new(0.0, 30.0, 0.0);
                    c.masuk(&konteks(medan, pos, &[]), &mut vec![]);
                }
                _ => {}
            }
        }
        semua.extend(keluar);
    }
    (pos, semua)
}

const W: Tempat = (JenisTitik::Warga, 0);
const A: Tempat = (JenisTitik::Arena, 1);
const M: &[(JenisMusuh, u8)] = &[(JenisMusuh::Bayang, 9)];
static SEMUA_VARIAN: &[DataMisi] = &[DataMisi {
    pulau: 0,
    nama: "Uji",
    ringkas: "",
    buka: &[],
    tujuan: &[
        Tujuan::Ke { di: W, teks: "ke" },
        Tujuan::Kalahkan { di: A, musuh: M, teks: "kalahkan" },
        Tujuan::Kumpul { di: W, jumlah: 8, detik: 60.0, teks: "kumpul" },
        Tujuan::Gerbang { nomor: 0, detik: 90.0, teks: "gerbang" },
        Tujuan::Kawal { dari: W, ke: A, musuh: M, teks: "kawal" },
        Tujuan::Pertahankan { di: A, detik: 30.0, musuh: M, teks: "tahan" },
        Tujuan::Kejar { dari: W, detik: 20.0, teks: "kejar" },
        Tujuan::Gelap { ke: A, detik: 12.0, teks: "gelap" },
        Tujuan::Jemput { nomor: 0, siapa: "Mbok", teks: "jemput" },
        Tujuan::Bos { bos: 0, teks: "bos" },
    ],
    sela: &[],
    tutup: &[],
    hadiah: Hadiah { xp: 500, sisik: 100, inti: Some(sb_kontrak::Unsur::Api), naga: None, pusaka: None },
}];

#[test]
fn tiap_varian_tujuan_bisa_selesai() {
    let mut c = Cerita::dengan_misi(Simpanan::default(), SEMUA_VARIAN);
    bot(&mut c, &Datar, |c| c.simpan.tamat);
    assert_eq!(c.simpan.misi_selesai, [0]);
    assert!(c.simpan.sisik >= 100);
}

#[test]
fn bot_menamatkan_cerita() {
    let mut c = Cerita::baru(Simpanan::default());
    bot(&mut c, &Datar, |c| c.simpan.tamat);
    assert_eq!(c.simpan.misi_selesai.len(), sb_isi::MISI.len());
}

#[test]
fn waktu_habis_mengulang_tujuan_dan_tumbang_meletakkan() {
    static D: &[DataMisi] = &[DataMisi { tujuan: &[Tujuan::Gelap { ke: W, detik: 8.0, teks: "g" }], ..*SEMUA_VARIAN.first().unwrap() }];
    let mut c = Cerita::dengan_misi(Simpanan::default(), D);
    let pos = Vec3::new(0.0, 30.0, 0.0);
    let mut keluar = vec![];
    for _ in 0..300 {
        c.langkah(0.1, &konteks(&Datar, pos, &[]), &mut keluar, &mut vec![]);
    }
    assert!(keluar.iter().any(|p| matches!(p, PerintahCerita::Letakkan { .. })));
    assert_eq!(c.misi_jalan(), Some(0));
    keluar.clear();
    c.langkah(0.1, &konteks(&Datar, pos, &[KejadianTempur::Tumbang]), &mut keluar, &mut vec![]);
    assert!(keluar.iter().any(|p| matches!(p, PerintahCerita::Letakkan { .. })));
}

#[test]
fn isi_sampingan_memberi_hadiah() {
    let titik = |jenis, nomor, x| Titik { jenis, nomor, pos: Vec3::new(x, 0.0, 0.0), jari: 20.0 };
    let medan = Pulau(vec![titik(JenisTitik::Menara, 0, 0.0), titik(JenisTitik::Peti, 0, 300.0)], vec![]);
    let mut c = Cerita::dengan_misi(Simpanan::default(), &[]);
    let mut hidup = 0;
    for i in 0..400 {
        let mut keluar = vec![];
        let pos = Vec3::new(if i < 200 { 0.0 } else { 300.0 }, 10.0, 0.0);
        c.langkah(0.05, &KonteksCerita { musuh_hidup: hidup, ..konteks(&medan, pos, &[]) }, &mut keluar, &mut vec![]);
        hidup = keluar.iter().filter(|p| matches!(p, PerintahCerita::Munculkan { .. })).count();
    }
    assert_eq!(c.simpan.titik.len(), 2);
    assert!(c.simpan.sisik >= 230);
}

#[test]
fn simpanan_bolak_balik_dan_lama() {
    let mut c = Cerita::baru(Cerita::muat("{}").unwrap());
    assert_eq!(c.simpan, Simpanan::default());
    c.simpan.sisik = 77;
    c.simpan.rekor.push((1, 2.5));
    assert_eq!(Cerita::muat(&c.tulis()).unwrap(), c.simpan);
    assert!(Cerita::muat("{rusak").is_err());
    assert!(Cerita::muat(r#"{"versi":99}"#).is_err());
    let r = Cerita::baru(Cerita::muat(r#"{"naga":[],"formasi":[200,null,null],"pulau":250}"#).unwrap());
    assert_eq!(r.simpan.formasi, [Some(0), None, None]);
    assert_eq!(r.simpan.pulau, 0);
}

#[test]
fn jam_ngawur_tidak_merusak() {
    let mut c = Cerita::baru(Simpanan::default());
    c.simpan.bangunan[0] = 3;
    c.simpan.naga.push(sb_kontrak::simpan::NagaPunya { id: 9, level: 1, ikatan: 1, ..Default::default() });
    let jam = |d: f64, h: u32| KonteksCerita { detik_dinding: d, hari: h, ..konteks(&Datar, Vec3::ZERO, &[]) };
    let mut k = vec![];
    c.masuk(&jam(1.8e9, 20_000), &mut k);
    c.aksi(&AksiUi::KirimJelajah { id: 9, jam: 2 }, &jam(1.8e9, 20_000), &mut k);
    assert_eq!(c.simpan.jelajah.len(), 1);
    for (d, h) in [(f64::NAN, 0), (-1e12, 19_999), (1.0, 3), (1e15, u32::MAX), (1.8e9, 20_000)] {
        c.masuk(&jam(d, h), &mut k);
        c.langkah(f32::NAN, &jam(d, h), &mut k, &mut vec![]);
    }
    assert!(c.simpan.lentera <= 4);
    c.aksi(&AksiUi::AmbilJelajah(9), &jam(2.0e9, 20_001), &mut k);
    assert!(c.simpan.jelajah.is_empty());
    assert!(c.simpan.waktu_main.is_finite());
}

#[test]
fn aksi_ngawur_ditolak_halus() {
    let mut c = Cerita::baru(Simpanan::default());
    let awal = c.simpan.clone();
    let k = konteks(&Datar, Vec3::ZERO, &[]);
    let aksi = [
        AksiUi::PilihNaga { slot: 9, id: Some(0) },
        AksiUi::PilihNaga { slot: 0, id: None },
        AksiUi::PilihNaga { slot: 1, id: Some(200) },
        AksiUi::BeriMakan(0),
        AksiUi::BeriMakan(200),
        AksiUi::Evolusi(0),
        AksiUi::Evolusi(200),
        AksiUi::PasangPusaka { id: 0, slot: 9, pusaka: None },
        AksiUi::PasangPusaka { id: 0, slot: 0, pusaka: Some(0) },
        AksiUi::BeliPusaka(0),
        AksiUi::BeliPusaka(200),
        AksiUi::Bangun(0),
        AksiUi::Bangun(200),
        AksiUi::Latih(0),
        AksiUi::Latih(200),
        AksiUi::MulaiMisi(200),
        AksiUi::PergiPulau(200),
        AksiUi::KirimJelajah { id: 0, jam: 200 },
        AksiUi::AmbilJelajah(200),
        AksiUi::AmbilHarian(0),
        AksiUi::AmbilHarian(200),
        AksiUi::MulaiGerhana,
        AksiUi::UlangiMisi,
        AksiUi::Impor("x".into()),
    ];
    for a in &aksi {
        c.aksi(a, &k, &mut vec![]);
    }
    assert_eq!(c.simpan, awal);
}

#[test]
fn pertumbuhan_menara_dan_saran() {
    let mut c = Cerita::baru(Simpanan::default());
    let regu = c.regu();
    assert_eq!(regu[0].as_ref().unwrap().nyawa_maks, 100.0);
    assert!(c.catat_ulti(0) && !c.catat_ulti(0) && !c.catat_ulti(200));
    assert_eq!(c.hampir().len(), 3);
    assert!((1..40).all(|l| xp_perlu(l) >= 10));
    assert_eq!(tugas_harian(5), tugas_harian(5));
    let mut k = vec![];
    c.aksi(&AksiUi::MulaiMenara, &konteks(&Datar, Vec3::ZERO, &[]), &mut k);
    for i in 0..3000 {
        let bos: Vec<_> = (0..8).map(KejadianTempur::BosKalah).collect();
        c.langkah(0.1, &konteks(&Datar, Vec3::ZERO, if i % 30 == 0 { &bos } else { &[] }), &mut k, &mut vec![]);
    }
    assert!(c.simpan.menara_tertinggi > 10);
    assert!(c.regu()[0].as_ref().unwrap().serang > regu[0].as_ref().unwrap().serang);
}
