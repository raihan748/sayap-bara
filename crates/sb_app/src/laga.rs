//! Menyatukan tempur, jurus, dan cerita menjadi satu langkah.
//! Tidak menyentuh browser, supaya seluruh permainan bisa dimainkan robot dalam uji.
use glam::{Mat4, Quat, Vec2, Vec3};
use sb_kontrak::hitung::jepit;
use sb_kontrak::isi::{DataUlti, Tokoh, Ucap};
use sb_kontrak::simpan::NagaPunya;
use sb_kontrak::tempur::*;
use sb_kontrak::ui::*;
use sb_kontrak::ulti::{KonteksUlti, Pamungkas, StatusUlti, TipeUlti};
use sb_kontrak::{Bunyi, Gambar, KeadaanNaga, Kejadian, Medan, NagaTampil, PesanBunyi, PoseNaga, SifatNaga, Simpanan, Unsur};
use sb_sim::{Cerita, Penerbang, Tempur, ulti};
use std::collections::VecDeque;

/// Tahan tombol pamungkas selama ini untuk jurus ganda.
const TAHAN_GANDA: f32 = 0.8;
/// Kerusakan jurus setara sekian detik semburan.
const SETARA: [f32; 3] = [18.0, 24.0, 31.0];
const JEDA_PAMER: f32 = 9.0;
/// Musuh lebih jauh dari ini tidak dihitung sebagai lawan jurus.
const JANGKAU: f32 = 650.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct MasukanLaga {
    pub sembur: bool,
    pub keahlian: bool,
    pub ganti: Option<u8>,
    /// Tombol pamungkas sedang ditahan.
    pub ulti: bool,
    pub kemudi: Vec2,
}

pub struct Lingkup<'a> {
    pub naga: &'a Penerbang,
    pub bidik: Vec3,
    pub medan: &'a dyn Medan,
    pub pulau: u8,
    pub detik_dinding: f64,
    pub hari: u32,
}

/// Permintaan kepada yang memegang pulau, kamera, dan halaman.
#[derive(Clone, Debug, PartialEq)]
pub enum Minta {
    PindahPulau(u8),
    Letakkan { pos: Vec3, hadap: f32 },
    /// Naga aktif berganti, sifat terbangnya ikut berganti.
    GantiSifat,
    Warta(String),
    Hasil(HasilUi),
    AturJam(f32),
    Simpan,
}

struct Jalan {
    jurus: Box<dyn Pamungkas>,
    data: &'static DataUlti,
    anggaran: f32,
    umur: f32,
}

struct Angka {
    pos: Vec3,
    teks: String,
    kuat: i8,
    umur: f32,
}

pub struct Laga {
    pub cerita: Cerita,
    pub tempur: Tempur,
    pub keluar: Keluaran,
    regu: [Option<Petarung>; 3],
    musuh: Vec<InfoMusuh>,
    waktu: f32,
    ulti: Option<Jalan>,
    tahan: f32,
    ditahan: bool,
    jeda_pamer: f32,
    angka: Vec<Angka>,
    ucap: VecDeque<&'static Ucap>,
    sisa_ucap: f32,
    perintah: Vec<PerintahCerita>,
    minta: Vec<Minta>,
    sudah_masuk: bool,
    /// Bos yang mengalahkan pemain dan sisa nyawanya saat itu.
    bos_lalu: Option<(u8, f32)>,
    /// Bos yang sekarang muncul di Menara Seribu Sayap, bukan di cerita.
    bos_menara: bool,
}

impl Laga {
    pub fn baru(simpan: Simpanan) -> Self {
        let mut laga = Self {
            cerita: Cerita::baru(simpan),
            tempur: Tempur::default(),
            keluar: Keluaran::default(),
            regu: Default::default(),
            musuh: vec![],
            waktu: 0.0,
            ulti: None,
            tahan: 0.0,
            ditahan: false,
            jeda_pamer: 0.0,
            angka: vec![],
            ucap: VecDeque::new(),
            sisa_ucap: 0.0,
            perintah: vec![],
            minta: vec![],
            sudah_masuk: false,
            bos_lalu: None,
            bos_menara: false,
        };
        laga.segarkan_regu();
        laga
    }

    fn segarkan_regu(&mut self) {
        self.regu = self.cerita.regu();
        let (laju, awal, _) = self.cerita.gamelan();
        self.tempur.atur_gamelan(laju, awal);
        self.tempur.atur_regu(self.regu.clone());
    }

    /// Sifat terbang naga yang sedang ditunggangi, termasuk latihan dan Menara Angin.
    pub fn sifat(&self) -> SifatNaga {
        self.cerita.sifat(self.id())
    }

    pub fn simpan(&self) -> &Simpanan {
        &self.cerita.simpan
    }

    fn petarung(&self) -> Option<&Petarung> {
        self.regu.get(self.tempur.aktif() as usize).and_then(Option::as_ref).or_else(|| self.regu.iter().flatten().next())
    }

    /// Nomor naga yang sedang ditunggangi.
    pub fn id(&self) -> u8 {
        self.petarung().map_or(0, |p| p.id)
    }

    pub fn tampil(&self, keadaan: KeadaanNaga) -> NagaTampil {
        let id = self.id();
        let (tahap, corak) = self.simpan().punya(id).map_or((0, 0), |n| (n.tahap, n.corak));
        NagaTampil { id, keadaan, skala: sb_isi::naga(id).skala * (1.0 + 0.06 * tahap as f32), tahap, corak, hantu: 0.0, gelap: 0.0 }
    }

    /// Kamera sinema jurus: letak, titik tatap, pengaruh 0..1.
    pub fn kamera(&self) -> Option<(Vec3, Vec3, f32)> {
        self.ulti.as_ref().and_then(|j| j.jurus.kamera()).filter(|(a, b, k)| a.is_finite() && b.is_finite() && *k > 0.0)
    }

    pub fn laju_waktu(&self) -> f32 {
        self.ulti.as_ref().map_or(1.0, |j| jepit(j.jurus.laju_waktu(), 0.1, 1.0))
    }

    /// Seberapa besar kemudi masih menggerakkan naga.
    pub fn porsi_kemudi(&self) -> f32 {
        match self.ulti.as_ref().map(|j| j.jurus.tipe()) {
            Some(TipeUlti::Kendali) => 0.25,
            Some(TipeUlti::Sinema) => 0.4,
            _ => 1.0,
        }
    }

    /// Bara di adegan pembuka, apa pun naga yang sedang dipakai pemain.
    pub fn tampil_bara(&self, keadaan: KeadaanNaga) -> NagaTampil {
        NagaTampil { id: 0, keadaan, skala: 1.0, tahap: 0, corak: 0, hantu: 0.0, gelap: 0.0 }
    }

    /// Percakapan atau jurus masih berjalan.
    pub fn sibuk(&self) -> bool {
        self.ulti.is_some() || !self.ucap.is_empty()
    }

    pub fn sedang_ulti(&self) -> bool {
        self.ulti.is_some()
    }

    /// Keadaan tempur dan cerita dalam JSON, untuk uji di browser.
    pub fn ringkas(&self) -> String {
        let t = self.cerita.tujuan();
        format!(
            "{{\"musuh\":{},\"bos\":{:?},\"nyawa\":{:.2},\"meter\":{:.2},\"misi\":{:?},\"tujuan\":{:?},\"gambar\":{},\"ulti\":{},\"ucap\":{},\"letak\":{:?},\"sasaran\":{:?}}}",
            self.musuh.len(),
            self.tempur.bos().map_or(-1.0, |b| b.1),
            self.tempur.nyawa(self.tempur.aktif()),
            self.tempur.meter(self.tempur.aktif()) / 100.0,
            self.cerita.misi_jalan().map_or(-1, i32::from),
            t.teks,
            self.keluar.gambar.len(),
            self.ulti.is_some(),
            self.ucap.len(),
            self.tempur.letak_bos().unwrap_or_default().to_array(),
            t.pos.unwrap_or_default().to_array()
        )
    }

    pub fn uji_musuh(&mut self, jenis: u8, pos: Vec3, pulau: u8) {
        let d = &sb_isi::MUSUH[(jenis as usize).min(sb_isi::MUSUH.len() - 1)];
        self.tempur.munculkan(d.jenis, pos, 1, sb_isi::pulau(pulau).unsur);
    }

    pub fn uji_ulti(&mut self, id: u8, l: &Lingkup) {
        for s in 0..3 {
            self.tempur.isi_meter(s, 100.0);
        }
        self.jeda_pamer = 0.0;
        self.ulti = None;
        self.mulai_ulti(id, &[self.tempur.aktif()], l);
    }

    pub fn uji_naga(&mut self, id: u8) {
        let id = id.min(sb_isi::NAGA.len() as u8 - 1);
        let s = &mut self.cerita.simpan;
        if s.punya(id).is_none() {
            s.naga.push(NagaPunya { id, level: 10, ikatan: 5, ..Default::default() });
        }
        s.formasi[self.tempur.aktif() as usize] = Some(id);
        self.segarkan_regu();
        self.minta.push(Minta::GantiSifat);
    }

    pub fn minta(&mut self) -> Vec<Minta> {
        std::mem::take(&mut self.minta)
    }

    fn konteks<'a>(waktu: f32, l: &Lingkup<'a>, hidup: usize, kejadian: &'a [KejadianTempur]) -> KonteksCerita<'a> {
        KonteksCerita {
            waktu,
            pos: l.naga.pos,
            kecepatan: l.naga.kecepatan,
            di_tanah: l.naga.keadaan == sb_sim::Keadaan::DiTanah,
            medan: l.medan,
            musuh_hidup: hidup,
            kejadian,
            detik_dinding: l.detik_dinding,
            hari: l.hari,
        }
    }

    /// Pulau baru saja selesai dibangun, atau permainan baru dibuka.
    pub fn masuk(&mut self, l: &Lingkup) {
        self.tempur.bersihkan();
        self.ulti = None;
        self.angka.clear();
        self.cerita.masuk(&Self::konteks(self.waktu, l, 0, &[]), &mut self.perintah);
        self.sudah_masuk = true;
        self.jalankan(l);
    }

    pub fn aksi(&mut self, a: &AksiUi, l: &Lingkup) {
        self.cerita.aksi(a, &Self::konteks(self.waktu, l, self.musuh.len(), &[]), &mut self.perintah);
        self.jalankan(l);
    }

    pub fn terbang(&mut self, kejadian: &[Kejadian]) {
        for k in kejadian {
            let mut kuat = 0.8;
            let b = match k {
                Kejadian::Kepak(k) => {
                    kuat = 0.25 + 0.45 * k.clamp(0.0, 1.0);
                    Bunyi::Kepak
                }
                Kejadian::Putar => Bunyi::Hindar,
                Kejadian::Mendarat => Bunyi::Darat,
                Kejadian::LepasLandas => Bunyi::Kepak,
                _ => continue,
            };
            self.keluar.bunyi.push(PesanBunyi { bunyi: b, pos: None, kuat });
        }
    }

    /// `keluar` berisi gambar dan bunyi bingkai ini sampai langkah berikutnya.
    pub fn langkah(&mut self, dt: f32, l: &Lingkup, m: &MasukanLaga) {
        self.waktu += dt;
        let k = &mut self.keluar;
        k.gambar.clear();
        k.naga.clear();
        k.bunyi.clear();
        k.kejadian.clear();
        k.guncang = 0.0;

        let sinema = self.ulti.as_ref().is_some_and(|j| j.jurus.tipe() == TipeUlti::Sinema);
        let aktif = self.tempur.aktif();
        if sinema {
            // kebal, tetapi menonton jurus bukan menghindar: tidak ada hadiahnya
            self.tempur.lindungi(0.2);
        }
        self.tempur.langkah(
            dt * self.laju_waktu(),
            &KonteksTempur {
                waktu: self.waktu,
                pemain: l.naga.pos,
                kecepatan: l.naga.kecepatan,
                depan: l.naga.depan,
                bidik: l.bidik,
                masukan: MasukanTempur { sembur: m.sembur && !sinema, keahlian: m.keahlian && !sinema, ganti: m.ganti },
                medan: l.medan,
                kebal: l.naga.berguling(),
                di_tanah: l.naga.keadaan == sb_sim::Keadaan::DiTanah,
                pulau: l.pulau,
                kesulitan: self.cerita.simpan.setelan.kesulitan,
            },
            &mut self.keluar,
        );
        if self.tempur.aktif() != aktif {
            self.minta.push(Minta::GantiSifat);
        }
        self.musuh = self.tempur.musuh();
        self.jalankan_ulti(dt, l, m);

        let mut gambar = std::mem::take(&mut self.keluar.gambar);
        let hidup = self.musuh.iter().filter(|m| m.nyawa > 0.0).count();
        if self.sudah_masuk {
            self.cerita.langkah(dt, &Self::konteks(self.waktu, l, hidup, &self.keluar.kejadian), &mut self.perintah, &mut gambar);
        }
        if self.cerita.simpan.setelan.kurangi_kilat {
            for g in &mut gambar {
                if let Gambar::Tirai { warna } = g {
                    warna[3] *= 0.25;
                }
            }
        }
        self.keluar.gambar = gambar;
        for &(id, pos, hadap) in self.cerita.naga_liar() {
            self.keluar.naga.push(naga_liar(id, pos, hadap));
        }
        self.catat_kejadian(l);
        self.jalankan(l);

        for a in &mut self.angka {
            a.umur += dt / 1.1;
            a.pos.y += dt * 5.0;
        }
        self.angka.retain(|a| a.umur < 1.0);
        self.sisa_ucap -= dt;
        if self.sisa_ucap <= 0.0 && !self.ucap.is_empty() {
            self.ucap.pop_front();
            self.sisa_ucap = self.ucap.front().map_or(0.0, |u| lama_ucap(u));
        }
    }

    fn penuh(&self, slot: u8) -> bool {
        self.tempur.meter(slot) >= 99.5
    }

    /// Jurus ganda yang siap: nomor dan slot yang meternya dipakai.
    fn ganda(&self) -> Option<(u8, Vec<u8>)> {
        let siap: Vec<(u8, &Petarung)> = (0..3u8).filter(|s| self.penuh(*s)).filter_map(|s| self.regu[s as usize].as_ref().map(|p| (s, p))).collect();
        if siap.len() == 3 {
            let dewasa = |u: Unsur| self.simpan().naga.iter().any(|n| n.tahap >= 1 && sb_isi::naga(n.id).unsur == u);
            if Unsur::SEMUA.iter().all(|u| dewasa(*u)) {
                return Some((36, vec![0, 1, 2]));
            }
        }
        let akrab = |p: &Petarung| self.simpan().punya(p.id).is_some_and(|n| n.ikatan >= 5);
        siap.iter()
            .enumerate()
            .flat_map(|(i, a)| siap[i + 1..].iter().map(move |b| (a, b)))
            .filter(|(a, b)| akrab(a.1) && akrab(b.1))
            .find_map(|(a, b)| ulti::ganda(a.1.unsur, b.1.unsur).map(|u| (u, vec![a.0, b.0])))
    }

    fn jalankan_ulti(&mut self, dt: f32, l: &Lingkup, m: &MasukanLaga) {
        self.jeda_pamer -= dt;
        let (tekan, lepas) = (m.ulti && !self.ditahan, !m.ulti && self.ditahan);
        self.ditahan = m.ulti;
        self.tahan = if m.ulti { self.tahan + dt } else if lepas { self.tahan } else { 0.0 };
        if self.ulti.is_none() {
            let ganda = self.ganda();
            if m.ulti && self.tahan >= TAHAN_GANDA && self.tahan - dt < TAHAN_GANDA && ganda.is_some() {
                if let Some((id, slot)) = ganda {
                    self.mulai_ulti(id, &slot, l);
                }
            } else if (tekan && ganda.is_none()) || (lepas && ganda.is_some() && self.tahan < TAHAN_GANDA) {
                let s = self.tempur.aktif();
                let id = self.id();
                self.mulai_ulti(id, &[s], l);
            }
            return;
        }
        let dekat: Vec<InfoMusuh> = self.musuh.iter().filter(|e| e.pos.distance(l.naga.pos) < JANGKAU).copied().collect();
        let pos: Vec<Vec3> = dekat.iter().map(|e| e.pos).collect();
        let mut hantam = vec![];
        let Some(j) = &mut self.ulti else { return };
        j.umur += dt;
        let mut k = KonteksUlti {
            waktu: self.waktu,
            pemilik: l.naga.pos,
            arah: l.naga.depan,
            kemudi: m.kemudi,
            tekan: tekan && j.umur > 0.3,
            medan: l.medan,
            sasaran: &pos,
            keluar: &mut self.keluar,
            hantam: &mut hantam,
        };
        let habis = j.jurus.langkah(dt, &mut k) == StatusUlti::Selesai || j.umur > 40.0;
        let (anggaran, unsur) = (j.anggaran, j.data.unsur);
        if habis {
            self.ulti = None;
        }
        // porsi dibagi ke semua sasaran, jadi gerombolan besar mendapat anggaran lebih
        let ramai = 1.0 + 0.5 * (dekat.len().min(9) as f32 - 1.0).max(0.0);
        for (i, porsi) in hantam {
            if let Some(e) = dekat.get(i as usize) {
                self.tempur.hantam(e.nomor, anggaran * porsi * ramai, unsur, &mut self.keluar);
            }
        }
    }

    fn mulai_ulti(&mut self, id: u8, slot: &[u8], l: &Lingkup) {
        let lawan = self.musuh.iter().any(|e| e.pos.distance(l.naga.pos) < JANGKAU);
        let penuh = slot.iter().all(|s| self.penuh(*s));
        if lawan && !penuh {
            self.keluar.bunyi.push(PesanBunyi { bunyi: Bunyi::Batal, pos: None, kuat: 0.7 });
            return;
        }
        if !lawan && self.jeda_pamer > 0.0 {
            return;
        }
        let Some(p) = self.petarung() else { return };
        let ikatan = slot.iter().filter_map(|s| self.regu.get(*s as usize)?.as_ref()).filter_map(|p| self.simpan().punya(p.id)).map(|n| n.ikatan).min().unwrap_or(1);
        let tingkat = if ikatan >= 10 { 3 } else if ikatan >= 5 { 2 } else { 1 };
        let kuat = match slot.len() {
            1 => 1.0,
            2 => 1.9,
            _ => 3.2,
        };
        let anggaran = p.serang * SETARA[tingkat as usize - 1] * kuat * self.cerita.gamelan().2;
        let baru = self.cerita.catat_ulti(id);
        self.ulti = Some(Jalan { jurus: ulti::mulai(id, tingkat, baru), data: sb_isi::ulti(id), anggaran, umur: 0.0 });
        self.jeda_pamer = JEDA_PAMER;
        if lawan {
            for s in slot {
                self.tempur.isi_meter(*s, -100.0);
            }
        }
    }

    fn catat_kejadian(&mut self, l: &Lingkup) {
        let mut angka = |pos: Vec3, teks: String, kuat: i8| {
            if self.angka.len() < 16 {
                self.angka.push(Angka { pos, teks, kuat, umur: 0.0 });
            }
        };
        for k in &self.keluar.kejadian {
            match *k {
                // bos di Menara Seribu Sayap berdiri sendiri, lukanya tidak terbawa ke cerita
                KejadianTempur::Tumbang if !self.bos_menara => self.bos_lalu = self.tempur.bos().map(|b| (b.0, b.1)),
                KejadianTempur::BosKalah(_) => self.bos_lalu = None,
                KejadianTempur::Angka { pos, nilai, kuat } => angka(pos, format!("{nilai:.0}"), kuat),
                KejadianTempur::Reaksi { nama, pos } => angka(pos + Vec3::Y * 4.0, nama.into(), 1),
                KejadianTempur::HindarTepat => angka(l.naga.pos + Vec3::Y * 5.0, "Hindar tepat!".into(), 1),
                KejadianTempur::BosBabak { bos, babak } => {
                    let kalimat = sb_isi::bos(bos).babak[(babak as usize).min(2)].kalimat;
                    if !kalimat.is_empty() {
                        self.minta.push(Minta::Warta(kalimat.into()));
                    }
                }
                _ => {}
            }
        }
    }

    fn jalankan(&mut self, l: &Lingkup) {
        for p in std::mem::take(&mut self.perintah) {
            match p {
                PerintahCerita::Munculkan { jenis, pos, level } => self.tempur.munculkan(jenis, pos, level, sb_isi::pulau(l.pulau).unsur),
                PerintahCerita::MunculkanBos { bos, pos, level } => {
                    self.tempur.munculkan_bos(bos, pos, level);
                    self.bos_menara = self.cerita.di_menara();
                    // percobaan berikutnya meneruskan yang lalu, bos hanya sempat pulih sedikit
                    if let Some((_, n)) = self.bos_lalu.filter(|b| b.0 == bos && !self.bos_menara) {
                        self.tempur.atur_nyawa_bos(n + 0.06);
                    }
                }
                PerintahCerita::BersihkanMusuh => self.tempur.bersihkan(),
                PerintahCerita::Ucap(u) => {
                    if self.ucap.is_empty() {
                        self.sisa_ucap = u.first().map_or(0.0, lama_ucap);
                    }
                    self.ucap.extend(u.iter());
                }
                PerintahCerita::PindahPulau(n) => {
                    self.tempur.bersihkan();
                    self.ulti = None;
                    self.minta.push(Minta::PindahPulau(n));
                }
                PerintahCerita::Letakkan { pos, hadap } => {
                    self.tempur.hidupkan_lagi();
                    self.ulti = None;
                    self.minta.push(Minta::Letakkan { pos, hadap });
                }
                PerintahCerita::SegarkanFormasi => {
                    self.segarkan_regu();
                    self.minta.push(Minta::GantiSifat);
                }
                PerintahCerita::Warta(t) => self.minta.push(Minta::Warta(t)),
                PerintahCerita::Hasil(h) => self.minta.push(Minta::Hasil(h)),
                PerintahCerita::Bunyi(bunyi) => self.keluar.bunyi.push(PesanBunyi { bunyi, pos: None, kuat: 1.0 }),
                PerintahCerita::AturJam(j) => self.minta.push(Minta::AturJam(j)),
                PerintahCerita::Simpan => self.minta.push(Minta::Simpan),
            }
        }
    }

    /// `vp` matriks layar bingkai ini, `mata` letak naga untuk jarak penunjuk.
    pub fn hud(&self, vp: &Mat4, mata: Vec3) -> HudData {
        let mut h = HudData { aktif: self.tempur.aktif(), keahlian: self.tempur.jeda_keahlian(), beruntun: self.tempur.beruntun(), boleh_ganda: self.ulti.is_none() && self.ganda().is_some(), tempur: self.tempur.tegang() > 0.2, ..HudData::default() };
        for s in 0..3u8 {
            h.naga[s as usize] = self.regu[s as usize].as_ref().map(|p| HudNaga { id: p.id, nyawa: self.tempur.nyawa(s), ulti: self.tempur.meter(s) / 100.0 });
        }
        h.sasaran = self.tempur.sasaran().filter(|e| e.jenis.is_some()).and_then(|e| {
            let (layar, dalam) = di_layar(vp, e.pos + Vec3::Y * e.jari * 1.4);
            dalam.then(|| HudSasaran { nama: e.jenis.map_or("", |j| sb_isi::musuh(j).nama), nyawa: e.nyawa, unsur: e.unsur, zirah: e.zirah, layar })
        });
        h.bos = self.tempur.bos().map(|(b, n, babak)| {
            let d = sb_isi::bos(b);
            (d.nama, d.gelar, n, babak)
        });
        let t = self.cerita.tujuan();
        // yang ditunggu tinggal musuhnya: tunjuk yang terdekat, kecuali ia sudah jelas di depan mata
        let lawan = self.musuh.iter().filter(|_| t.lawan).min_by(|a, b| a.pos.distance_squared(mata).total_cmp(&b.pos.distance_squared(mata)));
        h.penunjuk = lawan.map(|e| e.pos).or(t.pos).filter(|p| p.is_finite()).map(|p| {
            let (layar, di_dalam) = di_layar(vp, p);
            Penunjuk { layar, di_dalam, jarak: p.distance(mata) }
        });
        h.penunjuk = h.penunjuk.filter(|p| lawan.is_none() || !p.di_dalam || p.jarak > 140.0);
        if !t.teks.is_empty() {
            h.tujuan = Some((t.teks, t.kemajuan, t.sisa));
        }
        h.ucap = self.ucap.front().map(|u| (nama_tokoh(u.siapa), u.teks));
        h.angka = self.angka.iter().filter_map(|a| {
            let (layar, dalam) = di_layar(vp, a.pos);
            dalam.then(|| AngkaLayang { layar, teks: a.teks.clone(), kuat: a.kuat, umur: a.umur })
        }).collect();
        h.judul_ulti = self.ulti.as_ref().filter(|j| j.umur < 2.4).map(|j| (j.data.nama, j.data.unsur));
        h
    }
}

/// Naga liar yang terbang melingkar di atas sarangnya.
fn naga_liar(id: u8, pos: Vec3, hadap: f32) -> NagaTampil {
    let putaran = Quat::from_rotation_y(hadap) * Quat::from_rotation_z(-0.35);
    let pose = PoseNaga { kepak: 0.35, belok: 0.4, laju: 24.0, ..PoseNaga::default() };
    let keadaan = KeadaanNaga { pos, putaran, kecepatan: Vec3::new(hadap.sin(), 0.0, hadap.cos()) * 15.4, pose, daya: 0.5 };
    NagaTampil { id, keadaan, skala: sb_isi::naga(id).skala * 1.2, tahap: 1, corak: 0, hantu: 0.0, gelap: 0.0 }
}

fn nama_tokoh(t: Tokoh) -> &'static str {
    match t {
        Tokoh::Pencerita => "",
        Tokoh::Pemain => "Kamu",
        Tokoh::Wulan => "Nenek Wulan",
        Tokoh::Raka => "Raka",
        Tokoh::Topeng => "Penunggang Topeng",
        Tokoh::Kala => "Kala Gelap",
        Tokoh::Gerhana => "Sang Gerhana",
        Tokoh::Warga(n) => n,
    }
}

fn lama_ucap(u: &Ucap) -> f32 {
    1.7 + 0.052 * u.teks.chars().count() as f32
}

/// Letak di layar 0..1 dari kiri atas. Yang di luar atau di belakang dijepit ke lingkaran di tepi layar.
fn di_layar(vp: &Mat4, p: Vec3) -> ([f32; 2], bool) {
    let c = *vp * p.extend(1.0);
    let depan = c.w > 0.1;
    let n = Vec2::new(c.x, c.y) / c.w.abs().max(0.1);
    if depan && n.x.abs() < 0.92 && n.y.abs() < 0.86 {
        return ([n.x * 0.5 + 0.5, 0.5 - n.y * 0.5], true);
    }
    // di belakang: tunjuk ke bawah layar supaya pemain berbalik
    let mut a = if depan { n } else { Vec2::new(n.x, -n.y.abs().max(0.4)) };
    if !a.is_finite() || a.length_squared() < 1e-6 {
        a = Vec2::NEG_Y;
    }
    let a = a / (a.x.abs() / 0.88).max(a.y.abs() / 0.74).max(1e-4);
    ([a.x * 0.5 + 0.5, 0.5 - a.y * 0.5], false)
}

#[cfg(test)]
mod uji {
    use super::*;
    use sb_dunia::{Kemajuan, Pembangun, Pulau};
    use sb_kontrak::Masukan;
    use sb_kontrak::hitung::beda_sudut;

    const DT: f32 = 1.0 / 30.0;

    fn pulau(n: u8) -> Pulau {
        let mut b = Pembangun::untuk(n);
        while matches!(b.langkah(), Kemajuan::Jalan(_)) {}
        b.jadi()
    }

    /// Pemain sederhana: terbang ke musuh terdekat atau ke tujuan, menyembur bila lawannya di depan, menekan semua jurus.
    struct Robot {
        naga: Penerbang,
        laga: Laga,
        pulau: Pulau,
        t: f32,
        pindah: Option<u8>,
        paling_banyak: usize,
        /// Tujuan yang sedang dikejar dan sejak kapan.
        kejar: (String, f32),
        /// Letak tujuan pada langkah sebelumnya.
        tuju_lalu: Vec3,
    }

    impl Robot {
        fn baru(n: u8, simpan: Simpanan) -> Self {
            let pulau = pulau(n);
            let mut laga = Laga::baru(simpan);
            let mut naga = Penerbang::baru(sb_isi::naga(0).sifat);
            naga.taruh(Vec3::new(95.0, 78.0, 850.0), std::f32::consts::PI);
            laga.masuk(&Lingkup { naga: &naga, bidik: naga.depan, medan: &pulau, pulau: n, detik_dinding: 1.8e9, hari: 20_833 });
            Self { naga, laga, pulau, t: 0.0, pindah: None, paling_banyak: 0, kejar: (String::new(), 0.0), tuju_lalu: Vec3::ZERO }
        }

        fn uji(&mut self, f: impl Fn(&mut Laga, &Lingkup)) {
            f(&mut self.laga, &Lingkup { naga: &self.naga, bidik: self.naga.depan, medan: &self.pulau, pulau: self.pulau.nomor, detik_dinding: 1.8e9, hari: 20_833 });
        }

        fn langkah(&mut self) {
            self.t += DT;
            let sini = self.naga.pos;
            let lawan = self.laga.musuh.iter().min_by(|a, b| a.pos.distance(sini).total_cmp(&b.pos.distance(sini))).map(|m| m.pos).filter(|p| p.distance(sini) < 700.0);
            let tuju = lawan.or(self.laga.cerita.tujuan().pos).unwrap_or(sini + self.naga.depan * 100.0);
            let d = tuju - sini;
            let belok = beda_sudut(d.x.atan2(d.z), self.naga.hadap);
            let datar = d.x.hypot(d.z);
            // hampir lewat: lurus dulu, baru berputar lagi
            let x = if datar < 60.0 && belok.abs() > 1.2 { 0.0 } else { (belok * 1.6).clamp(-1.0, 1.0) };
            let naik = (d.y.atan2(datar.max(20.0)) - self.naga.angguk) * 2.0 + if self.naga.tinggi < 12.0 { 0.8 } else { 0.0 };
            let di_tanah = self.naga.keadaan == sb_sim::Keadaan::DiTanah;
            let m = Masukan { x, y: naik.clamp(-1.0, 1.0), kepak: di_tanah || (self.naga.keadaan == sb_sim::Keadaan::Terbang && (naik > 0.3 || self.naga.laju < 26.0)), rem: datar < 90.0 && self.naga.laju > 34.0, ..Default::default() };
            let mut kejadian = vec![];
            let detik = self.t as u32;
            let baru = (self.t / DT) as u32 % 30 == 0;
            if detik % 7 == 3 && lawan.is_some() {
                self.naga.menghindar(0.0, &mut kejadian);
            }
            let t = self.laga.cerita.tujuan().teks;
            if t != self.kejar.0 {
                self.kejar = (t, self.t);
            }
            // sudah lama di sekitar tujuan yang diam tanpa lawan: mungkin harus mendarat
            let diam = std::mem::replace(&mut self.tuju_lalu, tuju).distance(tuju) < 0.01;
            if lawan.is_none() && diam && self.t - self.kejar.1 > 25.0 && (55.0..130.0).contains(&datar) && belok.abs() < 0.35 && self.naga.keadaan == sb_sim::Keadaan::Terbang && baru {
                self.naga.alih_darat(&self.pulau, &mut kejadian);
            }
            self.naga.langkah(DT, &m, &self.pulau, &mut kejadian);
            let arah = if lawan.is_some() { d.normalize_or(self.naga.depan) } else { self.naga.depan };
            let depan = arah.dot(self.naga.depan) > 0.3;
            let l = Lingkup { naga: &self.naga, bidik: arah, medan: &self.pulau, pulau: self.pulau.nomor, detik_dinding: 1.8e9 + self.t as f64, hari: 20_833 };
            self.laga.langkah(DT, &l, &MasukanLaga { sembur: lawan.is_some() && depan, keahlian: baru && lawan.is_some(), ganti: None, ulti: baru && lawan.is_some(), kemudi: Vec2::new(x, 0.0) });
            for m in self.laga.minta() {
                match m {
                    Minta::PindahPulau(n) => self.pindah = Some(n),
                    Minta::Letakkan { pos, hadap } => self.naga.taruh(pos, hadap),
                    _ => {}
                }
            }
            self.paling_banyak = self.paling_banyak.max(self.laga.keluar.gambar.len());
            assert!(self.naga.pos.is_finite(), "naga hilang pada detik {detik}");
        }
    }

    /// Bermain dari misi pertama sampai tamat, di pulau dan tempur yang sebenarnya.
    #[test]
    fn robot_menamatkan_seluruh_cerita() {
        let mut r = Robot::baru(0, Simpanan::default());
        let (mut lalu, mut catatan) = ((0, 0.0), vec![]);
        while !r.laga.simpan().tamat {
            r.langkah();
            let s = r.laga.simpan();
            let n = s.misi_selesai.len();
            if n != lalu.0 {
                catatan.push(format!("{n}:{:.0}", r.t / 60.0));
                lalu = (n, r.t);
            }
            if let Some(tuju) = r.pindah.take() {
                r.pulau = pulau(tuju);
                let d = r.pulau.titik.iter().find(|t| t.jenis == sb_kontrak::isi::JenisTitik::Desa).map_or(Vec3::ZERO, |t| t.pos);
                r.naga.taruh(d + Vec3::Y * 90.0, 0.0);
                r.laga.masuk(&Lingkup { naga: &r.naga, bidik: r.naga.depan, medan: &r.pulau, pulau: tuju, detik_dinding: 1.8e9 + r.t as f64, hari: 20_833 });
                lalu.1 = r.t;
            }
            let level = r.laga.simpan().naga.iter().map(|n| n.level).max();
            assert!(r.t - lalu.1 < 1500.0, "macet di pulau {}, level {level:?}: {} di {:?}\nmisi:menit {}", r.pulau.nomor, r.laga.ringkas(), r.naga.pos, catatan.join(" "));
        }
        println!("tamat pada menit {:.0}, {} naga, paling banyak {} perintah gambar\nmisi:menit {}", r.t / 60.0, r.laga.simpan().naga.len(), r.paling_banyak, catatan.join(" "));
        assert!(r.paling_banyak < 1000);
    }

    /// Semua jurus sampai tuntas, dengan dan tanpa lawan, di tujuh pulau.
    #[test]
    fn semua_jurus_sampai_tuntas() {
        for p in 0..7 {
            let mut r = Robot::baru(p, Simpanan::default());
            for id in 0..sb_isi::ULTI.len() as u8 {
                for lawan in [false, true] {
                    if lawan {
                        for j in 0..4 {
                            r.uji(|laga, l| laga.uji_musuh(j, l.naga.pos + l.naga.depan * 120.0 + Vec3::X * j as f32 * 15.0, l.pulau));
                        }
                    }
                    r.uji(|laga, l| laga.uji_ulti(id, l));
                    for _ in 0..(14.0 / DT) as u32 {
                        r.langkah();
                        if !r.laga.sedang_ulti() {
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Berdiri diam di satu tempat dan mengumpulkan kejadian tempur.
    fn diam(laga: &mut Laga, naga: &Penerbang, medan: &Pulau, detik: f32) -> Vec<KejadianTempur> {
        let mut semua = vec![];
        for i in 0..(detik / DT) as u32 {
            let l = Lingkup { naga, bidik: naga.depan, medan, pulau: medan.nomor, detik_dinding: 1.8e9 + (i as f32 * DT) as f64, hari: 20_833 };
            laga.langkah(DT, &l, &MasukanLaga::default());
            semua.extend(laga.keluar.kejadian.iter().cloned());
            laga.minta();
        }
        semua
    }

    #[test]
    fn menonton_jurus_sinema_bukan_menghindar() {
        let r = Robot::baru(0, Simpanan::default());
        let (mut laga, naga, medan) = (r.laga, r.naga, r.pulau);
        let id = sb_isi::ULTI.iter().position(|u| u.tipe == TipeUlti::Sinema).unwrap() as u8;
        let mut kejadian = vec![];
        for _ in 0..8 {
            for j in 0..6 {
                laga.uji_musuh(j, naga.pos + naga.depan * 12.0 + Vec3::X * (j as f32 - 2.5) * 4.0, 0);
            }
            laga.uji_ulti(id, &Lingkup { naga: &naga, bidik: naga.depan, medan: &medan, pulau: 0, detik_dinding: 1.8e9, hari: 20_833 });
            while laga.sedang_ulti() {
                kejadian.extend(diam(&mut laga, &naga, &medan, DT * 1.5));
            }
        }
        assert!(!kejadian.iter().any(|k| matches!(k, KejadianTempur::HindarTepat)), "jurus sinema dihadiahi hindar tepat");
        assert!(!kejadian.iter().any(|k| matches!(k, KejadianTempur::Luka { .. })), "pemain terluka selagi menonton jurus");
    }

    #[test]
    fn penunjuk_mengarah_ke_musuh_yang_tertinggal() {
        let r = Robot::baru(0, Simpanan { tamat: true, misi_selesai: (0..sb_isi::MISI.len() as u8).collect(), ..Default::default() });
        let (mut laga, mut naga, medan) = (r.laga, r.naga, r.pulau);
        laga.aksi(&AksiUi::MulaiMenara, &Lingkup { naga: &naga, bidik: naga.depan, medan: &medan, pulau: 0, detik_dinding: 1.8e9, hari: 20_833 });
        diam(&mut laga, &naga, &medan, 3.0);
        assert!(!laga.musuh.is_empty());
        naga.pos -= naga.depan * 900.0;
        diam(&mut laga, &naga, &medan, 0.1);
        let vp = glam::camera::rh::proj::opengl::perspective(1.0, 1.6, 0.6, 9000.0) * glam::camera::rh::view::look_at_mat4(naga.pos, naga.pos - naga.depan, Vec3::Y);
        let p = laga.hud(&vp, naga.pos).penunjuk.expect("musuh tertinggal tanpa penunjuk");
        let terdekat = laga.musuh.iter().map(|m| m.pos.distance(naga.pos)).fold(f32::MAX, f32::min);
        assert!((p.jarak - terdekat).abs() < 1.0 && terdekat > 500.0, "{} bukan {terdekat}", p.jarak);
    }

    #[test]
    fn naga_liar_digambar_dengan_tubuhnya_sendiri() {
        use sb_kontrak::isi::{CaraDapat, JenisTitik};
        let mut r = Robot::baru(1, Simpanan { pulau: 1, pulau_terbuka: 1, ..Default::default() });
        r.naga.pos = r.pulau.titik.iter().find(|t| t.jenis == JenisTitik::SarangNaga && t.nomor == 0).unwrap().pos + Vec3::Y * 60.0;
        diam(&mut r.laga, &r.naga, &r.pulau, 0.2);
        let id = sb_isi::NAGA.iter().position(|n| n.dapat == CaraDapat::Jinak { pulau: 1, nomor: 0 }).unwrap() as u8;
        assert!(r.laga.keluar.naga.iter().any(|n| n.id == id), "naga {id} tidak tampak di sarangnya");
        assert!(!r.laga.keluar.gambar.iter().any(|g| matches!(g, Gambar::Sosok { jenis: sb_kontrak::tampil::Sosok::PariInduk, .. })));
    }

    #[test]
    fn balai_gamelan_mengisi_meter_lebih_cepat() {
        let meter = |tingkat: u8| {
            let mut s = Simpanan::default();
            s.bangunan[4] = tingkat;
            let r = Robot::baru(0, s);
            let (mut laga, naga, medan) = (r.laga, r.naga, r.pulau);
            laga.uji_musuh(0, naga.pos + naga.depan * 150.0, 0);
            diam(&mut laga, &naga, &medan, 2.0);
            laga.tempur.meter(0)
        };
        let (kosong, satu, tiga) = (meter(0), meter(1), meter(3));
        assert!(kosong > 1.0 && satu > kosong * 1.2 && tiga > 35.0, "{kosong} {satu} {tiga}");
    }

    #[test]
    fn penunjuk_selalu_di_dalam_layar() {
        let vp = glam::camera::rh::proj::opengl::perspective(1.0, 1.6, 0.6, 9000.0) * glam::camera::rh::view::look_at_mat4(Vec3::ZERO, Vec3::Z, Vec3::Y);
        for p in [Vec3::Z * 90.0, Vec3::NEG_Z * 90.0, Vec3::X * 900.0, Vec3::Y * 900.0, Vec3::ZERO, Vec3::new(-50.0, -4000.0, -2.0)] {
            let ([x, y], _) = di_layar(&vp, p);
            assert!((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y), "{p} jatuh di {x},{y}");
        }
        assert!(di_layar(&vp, Vec3::Z * 90.0).1 && !di_layar(&vp, Vec3::NEG_Z * 90.0).1);
    }
}
