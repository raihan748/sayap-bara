//! Misi, kemajuan, ekonomi, dan alasan untuk kembali.
mod jelajah;
mod kembali;
mod misi;
mod tumbuh;

pub use sb_isi::aturan::tugas_harian;
pub use tumbuh::{LEVEL_MAKS, xp_perlu};

use glam::{Vec2, Vec3};
use sb_kontrak::isi::{DataMisi, JenisMusuh, JenisTitik};
use sb_kontrak::tempur::*;
use sb_kontrak::ui::AksiUi;
use sb_kontrak::{Gambar, SifatNaga, Simpanan};

/// Level pemain jalur cerita saat baru masuk tiap pulau, sekaligus level musuhnya.
const MASUK: [u8; 7] = [1, 7, 12, 16, 20, 24, 28];
const JARAK_GAMBAR: f32 = 900.0;
const BATAS_GAMBAR: usize = 120;

pub struct Cerita {
    pub simpan: Simpanan,
    daftar: &'static [DataMisi],
    jalan: Option<misi::Jalan>,
    /// Detik sampai misi berikutnya mulai.
    jeda: f32,
    /// Ajakan pindah pulau setelah pulau tamat.
    ajak: Option<(u8, f32)>,
    info: InfoTujuan,
    sisi: jelajah::Sisi,
    sesi: kembali::Sesi,
}

impl Cerita {
    pub fn baru(simpan: Simpanan) -> Self {
        Self::dengan_misi(simpan, sb_isi::MISI)
    }
    /// Sama dengan `baru`, tetapi daftar misinya boleh diganti (uji).
    pub fn dengan_misi(mut simpan: Simpanan, daftar: &'static [DataMisi]) -> Self {
        tumbuh::rapikan(&mut simpan);
        Self { simpan, daftar, jalan: None, jeda: 2.0, ajak: None, info: InfoTujuan::default(), sisi: Default::default(), sesi: Default::default() }
    }
    /// JSON rusak atau versi asing menghasilkan `Err`, tidak pernah panik.
    pub fn muat(json: &str) -> Result<Simpanan, String> {
        let s: Simpanan = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if s.versi > 1 {
            return Err(format!("Simpanan versi {} belum dikenal.", s.versi));
        }
        Ok(s)
    }
    pub fn tulis(&self) -> String {
        serde_json::to_string(&self.simpan).unwrap_or_default()
    }
    /// Dipanggil sekali saat permainan dibuka dan tiap pulau selesai dibangun.
    pub fn masuk(&mut self, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        // Pulau baru: tempat-tempat lama tidak berlaku, tujuan yang sedang jalan disusun ulang.
        if let Some(j) = &mut self.jalan {
            if self.daftar.get(j.id as usize).is_some_and(|m| m.pulau == self.simpan.pulau) {
                j.ulang_tujuan();
            } else {
                self.jalan = None;
            }
        }
        self.sisi = Default::default();
        self.sesi.pos_lalu = None;
        self.jeda = self.jeda.max(2.0);
        self.sambut(k, keluar);
        keluar.push(PerintahCerita::SegarkanFormasi);
    }
    pub fn langkah(&mut self, dt: f32, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>, gambar: &mut Vec<Gambar>) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        let lalu = self.sesi.pos_lalu.unwrap_or(k.pos);
        let mut kanvas = Kanvas { isi: Vec::new(), pemain: k.pos };
        self.waktu_berjalan(dt, k, lalu, keluar);
        let mut tumbang = false;
        for e in k.kejadian {
            match *e {
                KejadianTempur::MusuhMati { jenis, xp, .. } => {
                    self.simpan.album_musuh |= 1u32.checked_shl(jenis as u32).unwrap_or(0);
                    self.beri_xp(xp, keluar);
                    self.catat_harian(sb_isi::aturan::Tugas::Kalahkan, 1);
                    if let Some(j) = &mut self.jalan {
                        j.mati = j.mati.saturating_add(1);
                    }
                }
                KejadianTempur::Tumbang => tumbang = true,
                _ => {}
            }
        }
        if tumbang {
            self.saat_tumbang(k, keluar);
        }
        if self.sesi.menara.is_some() {
            self.langkah_menara(dt, k, keluar);
        } else {
            self.langkah_misi(dt, k, lalu, keluar, &mut kanvas);
            self.langkah_sisi(dt, k, lalu, keluar, &mut kanvas);
        }
        self.sesi.pos_lalu = Some(k.pos);
        kanvas.isi.truncate(BATAS_GAMBAR);
        gambar.append(&mut kanvas.isi);
    }
    pub fn aksi(&mut self, a: &AksiUi, k: &KonteksCerita, keluar: &mut Vec<PerintahCerita>) {
        match a {
            AksiUi::Buka(_) | AksiUi::Tutup | AksiUi::Ekspor => {}
            AksiUi::PilihNaga { slot, id } => self.pilih_naga(*slot, *id, keluar),
            AksiUi::BeriMakan(id) => self.beri_makan(*id, keluar),
            AksiUi::Evolusi(id) => self.evolusi(*id, keluar),
            AksiUi::PasangPusaka { id, slot, pusaka } => self.pasang_pusaka(*id, *slot, *pusaka, keluar),
            AksiUi::BeliPusaka(n) => self.beli_pusaka(*n, keluar),
            AksiUi::Bangun(n) => self.bangun(*n, keluar),
            AksiUi::Latih(n) => self.latih(*n, keluar),
            AksiUi::MulaiMisi(n) => self.mulai_misi(*n, keluar),
            AksiUi::UlangiMisi => {
                if let Some(id) = self.jalan.as_ref().map(|j| j.id) {
                    self.mulai_misi(id, keluar);
                }
            }
            AksiUi::PergiPulau(p) => self.pergi_pulau(*p, keluar),
            AksiUi::KirimJelajah { id, jam } => self.kirim_jelajah(*id, *jam, k, keluar),
            AksiUi::AmbilJelajah(id) => self.ambil_jelajah(*id, k, keluar),
            AksiUi::AmbilHarian(n) => self.ambil_harian(*n, keluar),
            AksiUi::MulaiMenara => self.mulai_menara(keluar),
            AksiUi::MulaiGerhana => self.mulai_gerhana(keluar),
            AksiUi::Atur(s) => {
                let mut s = *s;
                let rapi = |v: f32| if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.7 };
                (s.musik, s.bunyi, s.kesulitan, s.mutu) = (rapi(s.musik), rapi(s.bunyi), s.kesulitan.min(2), s.mutu.min(3));
                self.simpan.setelan = s;
                keluar.push(PerintahCerita::Simpan);
            }
            AksiUi::Impor(json) => match Self::muat(json) {
                Ok(s) => self.ganti_simpanan(s, keluar),
                Err(_) => warta(keluar, "Berkas simpanan itu tidak bisa dibaca. Kemajuanmu tetap aman."),
            },
            AksiUi::Hapus => self.ganti_simpanan(Simpanan::default(), keluar),
        }
    }
    pub fn regu(&self) -> [Option<Petarung>; 3] {
        self.simpan.formasi.map(|id| id.and_then(|id| self.petarung(id)))
    }
    /// Sifat terbang naga ini sesudah latihan penunggang dan Menara Angin.
    pub fn sifat(&self, id: u8) -> SifatNaga {
        let mut s = sb_isi::naga(id).sifat;
        let angin = self.simpan.bangunan[3];
        s.belok *= 1.0 + 0.03 * self.simpan.penunggang[0] as f32;
        if angin >= 1 {
            s.stamina *= 1.25;
        }
        if angin >= 2 {
            s.angkat *= 1.12;
        }
        if angin >= 3 {
            s.laju *= 1.06;
        }
        s
    }
    /// Pengaruh Balai Gamelan pada pamungkas: laju isi meter, meter awal 0..100, dan kekuatan jurus.
    pub fn gamelan(&self) -> (f32, f32, f32) {
        let t = self.simpan.bangunan[4];
        (if t >= 1 { 1.25 } else { 1.0 }, if t >= 3 { 35.0 } else { 0.0 }, if t >= 2 { 1.15 } else { 1.0 })
    }
    pub fn tujuan(&self) -> InfoTujuan {
        self.info.clone()
    }
    pub fn misi_jalan(&self) -> Option<u8> {
        self.jalan.as_ref().map(|j| j.id)
    }
    /// Sedang mendaki Menara Seribu Sayap.
    pub fn di_menara(&self) -> bool {
        self.sesi.menara.is_some()
    }

    /// Naga liar yang sedang berkeliling di dekat sarangnya, untuk digambar sebagai naga: nomor, letak, arah hadap.
    pub fn naga_liar(&self) -> &[(u8, Vec3, f32)] {
        &self.sisi.liar
    }
    /// Jurus dipakai: catat di album dan ikatan. Mengembalikan benar bila ini pertama kalinya.
    pub fn catat_ulti(&mut self, id: u8) -> bool {
        if id >= 64 {
            return false;
        }
        let baru = self.simpan.album_ulti & (1 << id) == 0;
        self.simpan.album_ulti |= 1 << id;
        for n in self.simpan.formasi.into_iter().flatten() {
            self.beri_ikatan(n, if n == id { 10 } else { 3 });
        }
        baru
    }
    /// Tiga hal yang hampir tercapai, untuk api unggun.
    pub fn hampir(&self) -> Vec<String> {
        self.tiga_terdekat()
    }

    fn ganti_simpanan(&mut self, s: Simpanan, keluar: &mut Vec<PerintahCerita>) {
        let daftar = self.daftar;
        *self = Self::dengan_misi(s, daftar);
        keluar.extend([PerintahCerita::BersihkanMusuh, PerintahCerita::PindahPulau(self.simpan.pulau), PerintahCerita::SegarkanFormasi, PerintahCerita::Simpan]);
    }

    fn pergi_pulau(&mut self, p: u8, keluar: &mut Vec<PerintahCerita>) {
        if p == self.simpan.pulau {
            return warta(keluar, "Kamu sudah berada di pulau itu.");
        }
        if p > self.simpan.pulau_terbuka || p > 6 {
            return warta(keluar, "Pulau itu belum bisa didatangi.");
        }
        self.simpan.pulau = p;
        self.akhiri_menara(keluar);
        self.sisi.lepas();
        (self.jalan, self.ajak, self.jeda) = (None, None, 3.0);
        keluar.extend([PerintahCerita::BersihkanMusuh, PerintahCerita::PindahPulau(p), PerintahCerita::Simpan]);
    }

    fn level_musuh(&self, misi_ke: usize) -> u8 {
        let p = (self.simpan.pulau as usize).min(6);
        let dasar = if p == 0 { 1 + (misi_ke.min(5) / 2) as u8 } else { MASUK.get(p).copied().unwrap_or(1) };
        dasar.saturating_add(self.simpan.gerhana.min(5) * 3)
    }
}

fn warta(keluar: &mut Vec<PerintahCerita>, teks: impl Into<String>) {
    keluar.push(PerintahCerita::Warta(teks.into()));
}

fn datar(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

/// Jarak titik ke ruas yang baru dilalui, supaya naga yang melesat tidak menembus gerbang tanpa terhitung.
fn jarak_ruas(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    // Lompatan jauh berarti pemain dipindahkan, bukan terbang.
    if d.length_squared() > 60.0 * 60.0 {
        return p.distance(b);
    }
    let t = ((p - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0);
    p.distance(a + d * t)
}

fn di_atas(k: &KonteksCerita, x: f32, z: f32, tinggi: f32) -> Vec3 {
    Vec3::new(x, k.medan.tanah(x, z).max(0.0) + tinggi, z)
}

fn keliling(k: &KonteksCerita, pusat: Vec3, sudut: f32, jari: f32, tinggi: f32) -> Vec3 {
    di_atas(k, pusat.x + sudut.sin() * jari, pusat.z + sudut.cos() * jari, tinggi)
}

/// Titik di medan, atau tempat cadangan yang tetap di sekitar pemain supaya tidak pernah buntu.
fn tempat(k: &KonteksCerita, jenis: JenisTitik, nomor: u8) -> (Vec3, f32) {
    match k.medan.cari(jenis, nomor) {
        Some(t) => (t.pos, t.jari),
        None => (keliling(k, k.pos, (jenis as u8 as f32) * 0.9 + nomor as f32 * 2.4, 250.0, 0.0), 30.0),
    }
}

fn munculkan(k: &KonteksCerita, jenis: impl Iterator<Item = JenisMusuh>, level: u8, keluar: &mut Vec<PerintahCerita>) {
    let maju = Vec3::new(k.kecepatan.x, 0.0, k.kecepatan.z).normalize_or(Vec3::Z);
    let pusat = k.pos + maju * 90.0;
    for (i, jenis) in jenis.enumerate() {
        let mut pos = keliling(k, pusat, i as f32 * 2.4, 25.0 + i as f32 * 4.0, 25.0);
        pos.y = pos.y.max(k.pos.y);
        keluar.push(PerintahCerita::Munculkan { jenis, pos, level });
    }
}

/// Penanda dunia: hanya yang dekat pemain.
struct Kanvas {
    isi: Vec<Gambar>,
    pemain: Vec3,
}

const EMAS: [f32; 4] = [1.0, 0.78, 0.35, 1.0];
const REDUP: [f32; 4] = [0.45, 0.4, 0.65, 0.7];

impl Kanvas {
    fn taruh(&mut self, pos: Vec3, g: Gambar) {
        if datar(pos, self.pemain) <= JARAK_GAMBAR {
            self.isi.push(g);
        }
    }
    fn tiang(&mut self, pos: Vec3, jari: f32) {
        self.taruh(pos, Gambar::Sinar { jenis: sb_kontrak::tampil::Sinar::Cahaya, dari: pos, ke: pos + Vec3::Y * 260.0, tebal: 4.0, warna: EMAS, benih: 0 });
        self.taruh(pos, Gambar::Cincin { pos: pos + Vec3::Y * 1.5, normal: Vec3::Y, jari, tebal: 1.2, warna: EMAS });
    }
    fn benda(&mut self, jenis: sb_kontrak::tampil::Benda, pos: Vec3, skala: f32, warna: [f32; 4], nyala: f32) {
        self.taruh(pos, Gambar::Benda { jenis, pos, putaran: glam::Quat::IDENTITY, skala: Vec3::splat(skala), warna, nyala });
    }
}
