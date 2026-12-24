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

/// Dunia kecil yang menuruti perintah cerita: musuh muncul, dihapus, dan pemain dipindahkan.
struct Dunia<'a> {
    c: Cerita,
    medan: &'a Pulau,
    pos: Vec3,
    hidup: usize,
    waktu: f32,
    keluar: Vec<PerintahCerita>,
    gambar: Vec<sb_kontrak::Gambar>,
}

impl<'a> Dunia<'a> {
    fn baru(c: Cerita, medan: &'a Pulau, pos: Vec3) -> Self {
        Self { c, medan, pos, hidup: 0, waktu: 0.0, keluar: vec![], gambar: vec![] }
    }
    fn turuti(&mut self, mulai: usize) {
        for p in &self.keluar[mulai..] {
            match p {
                PerintahCerita::Munculkan { .. } | PerintahCerita::MunculkanBos { .. } => self.hidup += 1,
                PerintahCerita::BersihkanMusuh => self.hidup = 0,
                PerintahCerita::Letakkan { pos, .. } => self.pos = *pos,
                _ => {}
            }
        }
    }
    fn langkah(&mut self, dt: f32, kejadian: &[KejadianTempur]) {
        self.waktu += dt;
        let n = self.keluar.len();
        self.gambar.clear();
        let k = KonteksCerita { waktu: self.waktu, musuh_hidup: self.hidup, ..konteks(self.medan, self.pos, kejadian) };
        self.c.langkah(dt, &k, &mut self.keluar, &mut self.gambar);
        self.turuti(n);
    }
    fn tunggu(&mut self, detik: f32) {
        for _ in 0..(detik / 0.1) as usize {
            self.langkah(0.1, &[]);
        }
    }
    fn aksi(&mut self, a: AksiUi) {
        let n = self.keluar.len();
        let k = KonteksCerita { waktu: self.waktu, musuh_hidup: self.hidup, ..konteks(self.medan, self.pos, &[]) };
        self.c.aksi(&a, &k, &mut self.keluar);
        self.turuti(n);
    }
    fn hitung(&self, f: impl Fn(&PerintahCerita) -> bool) -> usize {
        self.keluar.iter().filter(|p| f(p)).count()
    }
}

const fn titik(jenis: JenisTitik, nomor: u8, x: f32, z: f32) -> Titik {
    Titik { jenis, nomor, pos: Vec3::new(x, 0.0, z), jari: 20.0 }
}

const HADIAH: Hadiah = Hadiah { xp: 10, sisik: 10, inti: None, naga: None, pusaka: None };

const fn misi_uji(tujuan: &'static [Tujuan]) -> DataMisi {
    DataMisi { pulau: 0, nama: "Uji", ringkas: "", buka: &[], tujuan, sela: &[], tutup: &[], hadiah: HADIAH }
}

fn regu_serang(c: &Cerita) -> f32 {
    c.regu()[0].as_ref().unwrap().serang
}

#[test]
fn bos_yang_terhapus_muncul_lagi() {
    static D: &[DataMisi] = &[misi_uji(&[Tujuan::Bos { bos: 0, teks: "bos" }])];
    let medan = Pulau(vec![titik(JenisTitik::Sarang, 0, 0.0, 200.0)], vec![]);
    let mut d = Dunia::baru(Cerita::dengan_misi(Simpanan::default(), D), &medan, Vec3::new(0.0, 40.0, 0.0));
    d.tunggu(8.0);
    let bos = |p: &PerintahCerita| matches!(p, PerintahCerita::MunculkanBos { .. });
    assert_eq!(d.hitung(bos), 1);
    // hal lain menghapus semua musuh, termasuk bosnya
    d.hidup = 0;
    d.tunggu(10.0);
    assert_eq!(d.hitung(bos), 2, "misi bos buntu");
    d.langkah(0.1, &[KejadianTempur::BosKalah(0)]);
    assert!(d.c.simpan.tamat);
}

#[test]
fn memulai_misi_tidak_menghadiahi_menara_yang_belum_direbut() {
    static D: &[DataMisi] = &[misi_uji(&[Tujuan::Ke { di: (JenisTitik::Warga, 0), teks: "ke" }])];
    let medan = Pulau(vec![titik(JenisTitik::Menara, 0, 0.0, 0.0), titik(JenisTitik::Warga, 0, 800.0, 0.0)], vec![]);
    let mut d = Dunia::baru(Cerita::dengan_misi(Simpanan::default(), D), &medan, Vec3::new(0.0, 40.0, 0.0));
    d.tunggu(5.0);
    assert!(d.hidup > 0, "penjaga menara tidak muncul");
    d.aksi(AksiUi::MulaiMisi(0));
    d.tunggu(5.0);
    assert!(d.c.simpan.titik.is_empty(), "menara menyala tanpa pertarungan");
}

#[test]
fn pergi_dari_menara_mengembalikan_kekuatan() {
    static D: &[DataMisi] = &[misi_uji(&[Tujuan::Ke { di: (JenisTitik::Warga, 0), teks: "ke" }])];
    let medan = Pulau(vec![titik(JenisTitik::Warga, 0, 5000.0, 0.0)], vec![]);
    for keluar in [AksiUi::MulaiMisi(0), AksiUi::PergiPulau(1), AksiUi::MulaiGerhana] {
        let s = Simpanan { tamat: true, misi_selesai: vec![0], pulau_terbuka: 6, ..Default::default() };
        let mut d = Dunia::baru(Cerita::dengan_misi(s, D), &medan, Vec3::new(0.0, 40.0, 0.0));
        d.aksi(AksiUi::MulaiMenara);
        for _ in 0..1200 {
            d.hidup = 0;
            d.langkah(0.1, &[]);
        }
        let kuat = regu_serang(&d.c);
        d.aksi(keluar.clone());
        let polos = Cerita::dengan_misi(Simpanan { naga: d.c.simpan.naga.clone(), ..Default::default() }, D);
        assert!(kuat > regu_serang(&polos) * 1.05, "menara tidak memberi berkah");
        assert!((regu_serang(&d.c) - regu_serang(&polos)).abs() < 0.01, "berkah menara terbawa sesudah {keluar:?}");
        assert_eq!(d.hitung(|p| matches!(p, PerintahCerita::Hasil(h) if h.judul.contains("Menara"))), 1, "hasil pendakian hilang sesudah {keluar:?}");
    }
}

#[test]
fn memilih_misi_membatalkan_keberangkatan_otomatis() {
    static D: &[DataMisi] = &[misi_uji(&[Tujuan::Ke { di: (JenisTitik::Warga, 0), teks: "ke" }]), DataMisi { pulau: 1, ..misi_uji(&[Tujuan::Ke { di: (JenisTitik::Warga, 0), teks: "ke" }]) }];
    let medan = Pulau(vec![titik(JenisTitik::Warga, 0, 0.0, 0.0)], vec![]);
    let mut d = Dunia::baru(Cerita::dengan_misi(Simpanan::default(), D), &medan, Vec3::new(0.0, 40.0, 0.0));
    d.tunggu(5.0);
    assert_eq!(d.c.simpan.misi_selesai, [0]);
    d.pos = Vec3::new(3000.0, 40.0, 0.0);
    d.aksi(AksiUi::MulaiMisi(0));
    d.tunggu(15.0);
    assert_eq!(d.hitung(|p| matches!(p, PerintahCerita::PindahPulau(_))), 0, "pemain diseret pergi di tengah misi");
    assert_eq!(d.c.misi_jalan(), Some(0));
}

#[test]
fn gerbang_terakhir_di_detik_terakhir_tetap_menang() {
    static D: &[DataMisi] = &[misi_uji(&[Tujuan::Gerbang { nomor: 0, detik: 5.0, teks: "g" }])];
    let medan = Pulau(vec![], vec![Vec3::new(0.0, 40.0, 0.0), Vec3::new(0.0, 40.0, 500.0)]);
    let mut d = Dunia::baru(Cerita::dengan_misi(Simpanan::default(), D), &medan, Vec3::new(0.0, 40.0, -300.0));
    d.tunggu(3.0);
    d.pos = medan.1[0];
    d.langkah(0.1, &[]);
    d.pos = Vec3::new(0.0, 40.0, 250.0);
    while d.c.tujuan().sisa.unwrap() > 0.11 {
        d.langkah(0.1, &[]);
    }
    d.pos = medan.1[1];
    d.langkah(0.2, &[]);
    assert_eq!(d.c.simpan.misi_selesai, [0]);
    assert_eq!(d.hitung(|p| matches!(p, PerintahCerita::Letakkan { .. })), 0, "sudah sampai tetapi dikembalikan ke awal");
}

#[test]
fn musuh_yang_dikalahkan_tercatat_di_album() {
    let medan = Pulau(vec![], vec![]);
    let mut d = Dunia::baru(Cerita::dengan_misi(Simpanan::default(), &[]), &medan, Vec3::ZERO);
    assert_eq!(d.c.simpan.album_musuh, 0);
    d.langkah(0.1, &[KejadianTempur::MusuhMati { jenis: JenisMusuh::Ubur, pos: Vec3::ZERO, xp: 1 }]);
    let i = sb_isi::MUSUH.iter().position(|m| m.jenis == JenisMusuh::Ubur).unwrap();
    assert_eq!(d.c.simpan.album_musuh, 1 << i);
}

/// Sarang naga yang berdekatan tidak boleh saling menghapus kemajuan.
#[test]
fn naga_liar_bisa_dijinakkan_walau_sarangnya_berdekatan() {
    for pulau in 0..7u8 {
        let nomor: Vec<u8> = (0..4).filter(|n| sb_isi::NAGA.iter().any(|d| d.dapat == CaraDapat::Jinak { pulau, nomor: *n })).collect();
        let medan = Pulau(nomor.iter().map(|n| titik(JenisTitik::SarangNaga, *n, *n as f32 * 400.0, 0.0)).collect(), vec![]);
        for n in &nomor {
            let s = Simpanan { pulau, pulau_terbuka: 6, ..Default::default() };
            let mut d = Dunia::baru(Cerita::dengan_misi(s, &[]), &medan, medan.0.iter().find(|t| t.nomor == *n).unwrap().pos);
            let id = sb_isi::NAGA.iter().position(|x| x.dapat == CaraDapat::Jinak { pulau, nomor: *n }).unwrap() as u8;
            for _ in 0..400 {
                d.langkah(0.1, &[]);
                // terbang beriringan dengan naga itu
                if let Some((_, p, _)) = d.c.naga_liar().iter().find(|x| x.0 == id) {
                    d.pos = *p;
                }
            }
            assert!(d.c.simpan.punya(id).is_some(), "naga {id} di pulau {pulau} tidak bisa dijinakkan");
        }
    }
}

#[test]
fn manfaat_bangunan_dan_latihan_nyata() {
    let dengan = |n: usize, t: u8| {
        let mut s = Simpanan::default();
        s.bangunan[n] = t;
        Cerita::dengan_misi(s, &[])
    };
    let polos = Cerita::dengan_misi(Simpanan::default(), &[]);
    let nyawa = |c: &Cerita| c.regu()[0].as_ref().unwrap().nyawa_maks;
    let awal = polos.sifat(0);
    assert_eq!(awal, sb_isi::naga(0).sifat);
    assert!(dengan(3, 1).sifat(0).stamina > awal.stamina * 1.2);
    assert!(dengan(3, 2).sifat(0).angkat > awal.angkat);
    assert!(dengan(3, 3).sifat(0).laju > awal.laju);
    assert!(Cerita::dengan_misi(Simpanan { penunggang: [5, 0, 0], ..Default::default() }, &[]).sifat(0).belok > awal.belok * 1.1);
    assert!(nyawa(&dengan(2, 2)) > nyawa(&polos) * 1.05);
    assert_eq!(polos.gamelan(), (1.0, 0.0, 1.0));
    let (laju, isi, kuat) = dengan(4, 3).gamelan();
    assert!(laju > 1.0 && isi > 30.0 && kuat > 1.0);

    // Kebun tingkat 3: satu dari tiga hadiah hari itu membawa Inti
    let mut c = dengan(5, 3);
    let k = konteks(&Datar, Vec3::ZERO, &[]);
    c.masuk(&k, &mut vec![]);
    c.simpan.harian.maju = [u16::MAX; 3];
    for i in 0..3 {
        c.aksi(&AksiUi::AmbilHarian(i), &k, &mut vec![]);
    }
    assert_eq!(c.simpan.inti.iter().sum::<u16>(), 1);

    // Perpustakaan Lontar: tiang cahaya di atas peti dan sarang naga
    let id = sb_isi::NAGA.iter().find_map(|n| if let CaraDapat::Jinak { pulau, nomor } = n.dapat { Some((pulau, nomor)) } else { None }).unwrap();
    let medan = Pulau(vec![titik(JenisTitik::Peti, 0, 400.0, 0.0), titik(JenisTitik::SarangNaga, id.1, -400.0, 0.0)], vec![]);
    let tiang = |t: u8| {
        let mut s = Simpanan { pulau: id.0, pulau_terbuka: 6, ..Default::default() };
        s.bangunan[6] = t;
        let mut d = Dunia::baru(Cerita::dengan_misi(s, &[]), &medan, Vec3::new(0.0, 60.0, 0.0));
        d.langkah(0.1, &[]);
        d.gambar.iter().filter(|g| matches!(g, sb_kontrak::Gambar::Sinar { .. })).count()
    };
    assert_eq!([tiang(0), tiang(1), tiang(2), tiang(3)], [0, 0, 1, 2]);
}

#[test]
fn penunggang_topeng_menghadap_arah_terbangnya() {
    let mut c = Cerita::dengan_misi(Simpanan::default(), SEMUA_VARIAN);
    let ke = SEMUA_VARIAN[0].tujuan.iter().position(|t| matches!(t, Tujuan::Kejar { .. })).unwrap();
    let mut pos = Vec3::new(0.0, 30.0, 0.0);
    c.masuk(&konteks(&Datar, pos, &[]), &mut vec![]);
    c.uji_tujuan(0, ke);
    let (mut lalu, mut cocok, mut kepala, dt) = (None::<Vec3>, vec![], None::<glam::Quat>, 1.0 / 60.0);
    // pemain membuntuti dari jauh supaya kejarannya berlangsung lama
    for i in 0..3000 {
        let mut gambar = vec![];
        c.langkah(dt, &KonteksCerita { waktu: i as f32 * dt, ..konteks(&Datar, pos, &[]) }, &mut vec![], &mut gambar);
        let Some((p, q, aksi)) = gambar.iter().find_map(|g| match g {
            sb_kontrak::Gambar::Sosok { jenis: sb_kontrak::tampil::Sosok::SiTopeng, pos, putaran, aksi, .. } => Some((*pos, *putaran, *aksi)),
            _ => None,
        }) else {
            continue;
        };
        assert!(q.is_normalized() && aksi[0] <= 2.0 && (0.0..=1.0).contains(&aksi[1]));
        if let Some(k) = kepala {
            assert!(k.angle_between(q) < 0.12, "menyentak {} rad di bingkai {i}", k.angle_between(q));
        }
        if let Some(l) = lalu.filter(|l| l.distance(p) > 0.05) {
            cocok.push((q * Vec3::Z).dot((p - l).normalize()));
        }
        (lalu, kepala) = (Some(p), Some(q));
        pos = pos.move_towards(p - Vec3::Y * 5.0, if pos.distance(p) > 140.0 { 60.0 * dt } else { 0.0 });
    }
    let mundur = cocok.iter().skip(120).filter(|d| **d < 0.5).count();
    assert!(cocok.len() > 1500, "tidak terbang: {}", cocok.len());
    assert!(mundur * 20 < cocok.len(), "{mundur} dari {} bingkai tidak menghadap geraknya", cocok.len());
}
