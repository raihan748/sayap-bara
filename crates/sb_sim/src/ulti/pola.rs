//! Kuas bersama untuk semua koreografi.
use super::{Ingatan, kendali, langit, wilayah, wujud};
use glam::{Quat, Vec3};
use sb_kontrak::hitung::halus;
use sb_kontrak::isi::Pola;
use sb_kontrak::tampil::{Benda, Bola, Gambar, NagaTampil, Papan, Sinar, Sosok};
use sb_kontrak::tempur::Keluaran;
use sb_kontrak::{Acak, KeadaanNaga, Medan, PoseNaga, Unsur};
use std::f32::consts::{PI, TAU};

/// Bagian babak (awal, akhir) tempat kerusakannya masuk; awalnya juga puncak pertunjukan.
pub(super) fn jendela(p: Pola) -> (f32, f32) {
    match p {
        Pola::MatahariJatuh => (0.66, 0.9),
        Pola::GerhanaTotal => (0.65, 0.92),
        Pola::DasarSamudra => (0.55, 0.9),
        Pola::Teratai | Pola::TebasKilat => (0.6, 0.9),
        _ => (0.3, 0.9),
    }
}

pub(super) fn lukis(p: Pola, c: &mut Cat) {
    match p {
        Pola::Mandala => langit::mandala(c),
        Pola::SinarMekar => langit::sinar_mekar(c),
        Pola::GelombangKejut => langit::gelombang_kejut(c),
        Pola::MatahariJatuh => langit::matahari_jatuh(c),
        Pola::HujanTombak => langit::hujan_tombak(c),
        Pola::Teratai => langit::teratai(c),
        Pola::Wayang => langit::wayang(c),
        Pola::GerhanaTotal => langit::gerhana_total(c),
        Pola::DasarSamudra => langit::dasar_samudra(c),
        Pola::SambaranBeruntun => langit::sambaran(c),
        Pola::Topan => wilayah::topan(c),
        Pola::EmpatTopan => wilayah::empat_topan(c),
        Pola::HutanTumbuh => wilayah::hutan(c),
        Pola::CandiBangkit => wilayah::candi(c),
        Pola::GunungApi => wilayah::gunung_api(c),
        Pola::LenteraPulang => wilayah::lentera(c),
        Pola::TamanEs => wilayah::taman_es(c),
        Pola::Kawanan => kendali::kawanan(c),
        Pola::TebasKilat => kendali::tebas(c),
        Pola::BenangLilit => kendali::benang(c),
        Pola::CincinGong => kendali::gong(c),
        Pola::Ombak => kendali::ombak(c),
        Pola::NagaHantu => wujud::naga_hantu(c),
        Pola::ZirahWujud => wujud::zirah(c),
        Pola::BayanganKembar => wujud::kembar(c),
    }
}

pub(super) type Warna = [f32; 4];

pub(super) fn warna(u: Unsur) -> [[f32; 3]; 2] {
    match u {
        Unsur::Api => [[1.0, 0.45, 0.12], [1.0, 0.82, 0.3]],
        Unsur::Es => [[0.55, 0.85, 1.0], [0.9, 0.97, 1.0]],
        Unsur::Angin => [[0.45, 0.95, 0.75], [0.85, 1.0, 0.92]],
        Unsur::Tanah => [[0.72, 0.55, 0.32], [0.55, 0.85, 0.3]],
        Unsur::Petir => [[0.65, 0.55, 1.0], [0.95, 0.92, 0.55]],
        Unsur::Air => [[0.15, 0.55, 0.95], [0.45, 0.92, 0.95]],
        Unsur::Cahaya => [[1.0, 0.84, 0.42], [1.0, 0.96, 0.8]],
        Unsur::Bayangan => [[0.45, 0.16, 0.62], [0.95, 0.35, 0.55]],
    }
}

/// Satu babak pada satu bingkai.
pub(super) struct Cat<'a> {
    pub k: &'a mut Keluaran,
    pub medan: &'a dyn Medan,
    pub sasaran: &'a [Vec3],
    pub ingat: &'a mut Ingatan,
    /// Waktu jurus, waktu babak, dan kemajuan babak 0..1.
    pub t: f32,
    pub u: f32,
    pub f: f32,
    pub lama: f32,
    pub dt: f32,
    /// Di tanah.
    pub pusat: Vec3,
    /// Di udara: naga pemain, kursor kemudi, atau di atas pusat.
    pub inti: Vec3,
    pub pemilik: Vec3,
    pub arah: Vec3,
    pub jumlah: u32,
    /// Jari-jari babak.
    pub r: f32,
    pub unsur: Unsur,
    pub nomor: u8,
    pub benih: u32,
}

impl Cat<'_> {
    /// Muncul dan memudar halus.
    pub fn muncul(&self) -> f32 {
        halus(0.0, 0.15, self.f) * halus(1.0, 0.82, self.f)
    }

    pub fn w(&self, i: usize, a: f32) -> Warna {
        let [r, g, b] = warna(self.unsur)[i & 1];
        [r, g, b, a.clamp(0.0, 1.0)]
    }

    /// Angka 0..1 yang tetap untuk butir ke-i.
    pub fn acak(&self, i: u32, s: u32) -> f32 {
        Acak::baru(self.benih.wrapping_add(i.wrapping_mul(7919)).wrapping_add(s.wrapping_mul(104_729))).f()
    }

    /// Titik tersebar merata di lingkaran berjari `r` mengelilingi pusat, menempel tanah.
    pub fn sebar(&self, i: u32, r: f32) -> Vec3 {
        let sudut = i as f32 * 2.399_963 + self.acak(i, 1);
        let jauh = r * ((i as f32 + 0.5) / self.jumlah.max(1) as f32).sqrt().min(1.0);
        self.di_tanah(self.pusat + Vec3::new(sudut.cos(), 0.0, sudut.sin()) * jauh)
    }

    pub fn di_tanah(&self, p: Vec3) -> Vec3 {
        let h = self.medan.tanah(p.x, p.z);
        Vec3::new(p.x, if h.is_finite() { h.max(0.0) } else { 0.0 }, p.z)
    }

    pub fn lingkar(&self, sudut: f32, r: f32) -> Vec3 {
        Vec3::new(sudut.cos() * r, 0.0, sudut.sin() * r)
    }

    /// Benar satu kali tiap 1/`per_detik` detik.
    pub fn detak(&self, per_detik: f32) -> bool {
        self.u <= self.dt || (self.u * per_detik).floor() != ((self.u - self.dt) * per_detik).floor()
    }

    pub fn guncang(&mut self, g: f32) {
        self.k.guncang = self.k.guncang.max(g.clamp(0.0, 1.0));
    }

    pub fn taruh(&mut self, g: Gambar) {
        self.k.gambar.push(g);
    }

    pub fn papan(&mut self, jenis: Papan, pos: Vec3, jari: f32, warna: Warna) {
        let putar = self.t * 1.7 + pos.x * 0.1;
        self.taruh(Gambar::Papan { jenis, pos, jari, putar, warna, nyala: 1.0 });
    }

    pub fn bola(&mut self, jenis: Bola, pos: Vec3, jari: f32, warna: Warna) {
        self.taruh(Gambar::Bola { jenis, pos, jari, warna, nyala: 1.0 });
    }

    pub fn cincin(&mut self, pos: Vec3, normal: Vec3, jari: f32, tebal: f32, warna: Warna) {
        self.taruh(Gambar::Cincin { pos, normal: normal.normalize_or(Vec3::Y), jari, tebal, warna });
    }

    pub fn lantai(&mut self, pos: Vec3, jari: f32, putar: f32, buka: f32, warna: Warna) {
        let motif = self.unsur as u8;
        self.taruh(Gambar::Mandala { motif, pos: pos + Vec3::Y * 1.5, normal: Vec3::Y, jari, putar, buka, warna });
    }

    pub fn tegak(&mut self, pos: Vec3, jari: f32, putar: f32, buka: f32, warna: Warna) {
        let motif = self.unsur as u8;
        self.taruh(Gambar::Mandala { motif, pos, normal: -self.arah, jari, putar, buka, warna });
    }

    pub fn sinar(&mut self, jenis: Sinar, dari: Vec3, ke: Vec3, tebal: f32, warna: Warna) {
        // Petir berubah bentuk 12 kali per detik.
        let benih = self.benih.wrapping_add((self.t * 12.0) as u32).wrapping_add(dari.x.to_bits() ^ ke.z.to_bits());
        self.taruh(Gambar::Sinar { jenis, dari, ke, tebal, warna, benih });
    }

    pub fn benda(&mut self, jenis: Benda, pos: Vec3, putaran: Quat, skala: Vec3, warna: Warna, nyala: f32) {
        self.taruh(Gambar::Benda { jenis, pos, putaran, skala, warna, nyala });
    }

    pub fn sosok(&mut self, jenis: Sosok, pos: Vec3, hadap: f32, skala: f32, warna: Warna, nyala: f32) {
        // yang bertulang memakai detik dan menghantam berulang
        let (fase, aksi) = if jenis.bertulang().is_some() { (self.t, [1.0, (self.t / 2.4).fract()]) } else { (self.t * 3.0, [0.0; 2]) };
        self.taruh(Gambar::Sosok { jenis, pos, putaran: Quat::from_rotation_y(hadap), skala, fase, luka: 0.0, warna, nyala, aksi });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn butir(&mut self, jenis: Papan, pos: Vec3, laju: Vec3, sebar: f32, jumlah: u16, umur: f32, besar: f32, jatuh: f32, warna: Warna) {
        self.taruh(Gambar::Butir { jenis, pos, laju, sebar, jumlah, umur, besar, jatuh, warna, nyala: 0.9 });
    }

    /// Naga raksasa tembus cahaya yang menghadap arah geraknya.
    pub fn naga(&mut self, id: u8, pos: Vec3, gerak: Vec3, skala: f32, hantu: f32, gelap: f32) {
        let g = gerak.normalize_or(Vec3::Z);
        let putaran = Quat::from_rotation_y(g.x.atan2(g.z)) * Quat::from_rotation_x(-g.y.clamp(-1.0, 1.0).asin());
        let pose = PoseNaga { kepak: 1.1 + 0.4 * (self.t * TAU * 0.8).sin(), laju: 40.0, rahang: (self.f * PI).sin().max(0.0), ..PoseNaga::default() };
        let keadaan = KeadaanNaga { pos, putaran, kecepatan: g * 40.0, pose, daya: 1.0 };
        self.k.naga.push(NagaTampil { id, keadaan, skala: skala.clamp(3.0, 8.0), tahap: 2, corak: (id % 5), hantu: hantu.clamp(0.6, 1.0), gelap });
    }
}
