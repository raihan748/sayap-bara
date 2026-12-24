//! Merangkai semua bagian menjadi satu bingkai.
use crate::awan::Awan;
use crate::cahaya::{Cahaya, Pelita};
use crate::gl::*;
use crate::langit::Langit;
use crate::laut::Laut;
use crate::medan::{MedanGpu, bidang};
use crate::model::Model;
use crate::naga::Naga;
use crate::pasca::{Akhir, Pasca};
use crate::pohon::Hutan;
use crate::rumah::Desa;
use crate::sosok::{Pandang, SosokGpu};
use crate::musuh::MusuhGpu;
use crate::tokoh::TokohGpu;
use crate::suasana::Suasana;
use crate::tekstur;
use bytemuck::Zeroable;
use crate::vfx::Vfx;
use glam::{Mat4, Vec3, Vec4};
use glow::HasContext;
use sb_dunia::Pulau;
use sb_kontrak::tampil::{Bola, Sosok};
use sb_kontrak::{Gambar, NagaTampil};
use sb_kontrak::hitung::{halus, redam};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mutu {
    Rendah,
    Sedang,
    Tinggi,
}

impl Mutu {
    pub fn dari(n: u32) -> Self {
        match n {
            0 | 1 => Self::Rendah,
            2 => Self::Sedang,
            _ => Self::Tinggi,
        }
    }
}

/// Semua yang perlu diketahui untuk menggambar satu bingkai.
pub struct Adegan<'a> {
    pub waktu: f32,
    pub dt: f32,
    /// 0..1, 0 tengah malam.
    pub jam: f32,
    pub lihat: Mat4,
    pub kam: Vec3,
    pub fov: f32,
    pub laju: f32,
    /// Seberapa rendah naga menyapu air, 0..1.
    pub sapu: f32,
    pub naga: Option<&'a NagaTampil>,
    /// Bos berwujud naga, bayangan kembar, naga raksasa cahaya. Paling banyak 4 yang digambar.
    pub naga_lain: &'a [NagaTampil],
    /// Efek, makhluk, dan benda pada bingkai ini.
    pub gambar: &'a [Gambar],
    /// Nomor pulau 0..7, menentukan warna alam.
    pub pulau: u8,
    pub pelita: Pelita,
    /// Pita batik di ujung sayap: kuat 0..1 dan umurnya dalam detik.
    pub pita: [f32; 2],
    /// Pengali kabut lembah; 1 biasa.
    pub kabut: f32,
    /// Warna yang menutupi gambar, dan seberapa rapat 0..1.
    pub tirai: [f32; 4],
}

pub struct Pelukis {
    gl: Gl,
    pub mutu: Mutu,
    pub hitung: Hitung,
    /// Bagian yang dilewati, untuk mengukur biaya masing-masing: 1 medan, 2 laut, 4 langit, 8 awan, 16 MSAA, 32 bloom, 64 pohon, 128 rumah, 256 naga, 512 cahaya melayang, 1024 efek dan makhluk.
    pub lewati: u32,
    layar: (i32, i32),
    skala: f32,
    ubo: glow::Buffer,
    rinci: glow::Texture,
    derau: glow::Texture,
    medan: MedanGpu,
    langit: Langit,
    laut: Laut,
    awan: Awan,
    cahaya: Cahaya,
    hutan: Hutan,
    desa: Desa,
    naga: Naga,
    sosok: SosokGpu,
    tokoh: TokohGpu,
    musuh: MusuhGpu,
    vfx: Vfx,
    pasca: Pasca,
    laju: f32,
}

impl Pelukis {
    pub fn baru(gl: Gl, mutu: Mutu) -> Result<Self, String> {
        let n = tekstur::SISI;
        let rinci = tekstur_lapis(&gl, n, tekstur::LAPIS, &tekstur::rinci())?;
        let derau = tekstur(&gl, n)?;
        let ubo = unsafe {
            let b = gl.create_buffer()?;
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(b));
            gl.buffer_data_size(glow::UNIFORM_BUFFER, size_of::<Bingkai>() as i32, glow::DYNAMIC_DRAW);
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(b));
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.enable(glow::CULL_FACE);
            b
        };
        Ok(Self {
            medan: MedanGpu::baru(&gl)?,
            langit: Langit::baru(&gl)?,
            laut: Laut::baru(&gl)?,
            awan: Awan::baru(&gl, derau)?,
            cahaya: Cahaya::baru(&gl)?,
            hutan: Hutan::baru(&gl)?,
            desa: Desa::baru(&gl)?,
            naga: Naga::baru(&gl)?,
            sosok: SosokGpu::baru(&gl)?,
            tokoh: TokohGpu::baru(&gl)?,
            musuh: MusuhGpu::baru(&gl)?,
            vfx: Vfx::baru(&gl)?,
            pasca: Pasca::baru(&gl)?,
            gl,
            mutu,
            hitung: Hitung::default(),
            lewati: 0,
            layar: (1, 1),
            skala: 1.0,
            ubo,
            rinci,
            derau,
            laju: 0.0,
        })
    }

    pub fn siapkan_pulau(&mut self, p: &Pulau) -> Result<(), String> {
        self.hutan.tanam(&p.pohon, p.nomor);
        self.desa.bangun(&p.rumah, p.nomor);
        self.awan.siapkan(p.nomor);
        self.langit.siapkan(&self.gl, p.nomor)?;
        self.laut.siapkan(&self.gl, p.nomor)?;
        self.medan.siapkan(&self.gl, p)
    }

    /// Terima berkas model `pohon`, `rumah`, `adat`, `benda`, `musuh`, atau salah satu naga.
    pub fn pasang_model(&mut self, nama: &str, isi: &[u8]) -> Result<(), String> {
        let m = Model::baca(isi).map_err(|e| format!("{nama}: {e}"))?;
        match nama {
            "pohon" => self.hutan.pasang(&self.gl, &m),
            "rumah" | "adat" => self.desa.pasang(&self.gl, &m),
            "benda" | "musuh" => {
                if nama == "benda" {
                    self.cahaya.pasang(&self.gl, m.cari("pelita")?)?;
                }
                self.sosok.pasang(&self.gl, nama, &m)
            }
            _ if crate::musuh::milik(nama) => self.musuh.pasang(&self.gl, nama, &m),
            _ if crate::tokoh::milik(nama) => self.tokoh.pasang(&self.gl, nama, &m),
            _ => self.naga.pasang(&self.gl, nama, &m),
        }
    }

    /// Terima gambar `daun`, `bara_warna`, atau `bara_tinggi`. `unggah` mengisi tekstur yang sedang terikat.
    pub fn pasang_gambar(&mut self, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        match nama {
            "daun" => self.hutan.pasang_daun(&self.gl, unggah),
            _ => match nama.rsplit_once('_') {
                Some((n, "warna")) if crate::musuh::milik(n) => self.musuh.pasang_warna(&self.gl, n, unggah),
                Some((n, "arah")) if crate::musuh::milik(n) => self.musuh.pasang_arah(&self.gl, n, unggah),
                Some((n, "warna")) if crate::tokoh::milik(n) => self.tokoh.pasang_warna(&self.gl, n, unggah),
                Some((n, "arah")) => self.tokoh.pasang_arah(&self.gl, n, unggah),
                Some((n, "warna")) => self.naga.pasang_warna(&self.gl, n, unggah),
                Some((n, "tinggi")) => self.naga.pasang_tinggi(&self.gl, n, unggah),
                _ => Err(format!("gambar {nama} tidak dikenal")),
            },
        }
    }

    /// Bos dan tokoh yang pernah hendak digambar, untuk diunduh bila belum ada.
    pub fn tokoh_perlu(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.tokoh.perlu().chain(self.musuh.perlu())
    }

    /// Naga berpindah tempat mendadak: gerak lanjutannya dimulai dari awal.
    pub fn segarkan(&mut self) {
        self.naga.segarkan();
        self.tokoh.segarkan();
        self.cahaya.segarkan();
        self.laju = 0.0;
    }

    /// Ukuran layar dalam piksel, dan porsi yang benar-benar digambar (0,5..1).
    pub fn ukuran(&mut self, w: u32, h: u32, skala: f32) -> Result<(), String> {
        self.layar = (w.max(1) as i32, h.max(1) as i32);
        self.skala = skala.clamp(0.4, 1.0);
        let k = |v: i32| (((v as f32 * self.skala / 8.0).round() as i32) * 8).max(8);
        let (a, b) = if self.skala >= 0.99 { self.layar } else { (k(self.layar.0), k(self.layar.1)) };
        self.pasca.atur(&self.gl, a, b, if self.mutu == Mutu::Rendah || self.lewati & 16 != 0 { 0 } else { 4 })
    }

    pub fn aspek(&self) -> f32 {
        self.layar.0 as f32 / self.layar.1 as f32
    }

    pub fn gambar(&mut self, a: &Adegan) {
        let gl = self.gl.clone();
        let gl = &gl;
        let mut semua = a.gambar.to_vec();
        if self.mutu != Mutu::Rendah && self.lewati & 128 == 0 {
            self.desa.asap(a.kam, a.waktu, &mut semua);
        }
        // selama model Sang Gerhana diunduh, ia tampil sebagai bola gelap
        if !self.tokoh.siap(Sosok::Gerhana) {
            for g in &mut semua {
                if let Gambar::Sosok { jenis: Sosok::Gerhana, pos, skala, warna, nyala, .. } = *g {
                    self.tokoh.minta(Sosok::Gerhana);
                    *g = Gambar::Bola { jenis: Bola::Gerhana, pos, jari: skala, warna, nyala };
                }
            }
        }
        let a = &Adegan { gambar: &semua, ..*a };
        self.hitung.nol();
        let s = Suasana::pada(a.jam, a.pulau);
        let proyeksi = glam::camera::rh::proj::opengl::perspective(a.fov, self.aspek(), 0.6, 14_000.0);
        let vp = proyeksi * a.lihat;
        let mut putar = a.lihat;
        putar.w_axis = Vec4::W;
        let (w, h) = self.pasca.ukuran();
        self.laju = redam(self.laju, halus(48.0, 112.0, a.laju), 3.0, a.dt);
        self.naga.gerakkan(a);
        self.tokoh.gerakkan(a);
        self.musuh.gerakkan(a, self.mutu);
        let genggam = self.naga.tunggangan(a.kam, self.mutu).and_then(|t| self.tokoh.tunggang(&t, a));
        self.naga.pegang(genggam);
        let sorot = self.tokoh.sorot(a.kam, s.arah, a.naga.map(|n| n.keadaan.pos.distance(a.kam)));
        let b = Bingkai {
            vp: vp.to_cols_array(),
            balik: (proyeksi * putar).inverse().to_cols_array(),
            bayang: sorot.or_else(|| a.naga.map(|n| Naga::cahaya(n.keadaan.pos, s.arah, crate::naga::CAKUP, 40.0, 440.0))).unwrap_or(Mat4::from_scale(Vec3::ZERO)).to_cols_array(),
            kam: a.kam.extend(a.waktu).to_array(),
            cahaya: s.arah.extend(s.porsi).to_array(),
            warna: s.cahaya.extend(s.malam).to_array(),
            atas: s.atas.extend(if s.sore { 1.0 } else { 0.0 }).to_array(),
            cakrawala: s.cakrawala.extend([1.0, 1.15, 0.85, 0.8, 1.5, 0.9, 1.1][a.pulau.min(6) as usize] / 2900.0).to_array(),
            pijar: s.pijar.extend(s.lembah * a.kabut).to_array(),
            amb_atas: s.amb_atas.extend(a.waktu * 5.0).to_array(),
            amb_bawah: s.amb_bawah.extend(self.laju).to_array(),
            matahari: s.matahari.extend(a.pulau as f32).to_array(),
            bulan: s.bulan.extend(0.0).to_array(),
            layar: [w as f32, h as f32, 1.0 / w.max(1) as f32, 1.0 / h.max(1) as f32],
            ..Bingkai::zeroed()
        };
        let bidang = bidang(&vp);
        unsafe {
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, 0, Some(self.ubo));
            gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytemuck::bytes_of(&b));
            self.medan.pasang(gl);
            pasang(gl, DERAU, self.derau);
            gl.active_texture(glow::TEXTURE0 + RINCI);
            gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(self.rinci));
        }
        let ada = |b: u32| self.lewati & b == 0;
        if self.hutan.perlu_panggang() {
            self.hutan.panggang(gl, self.ubo);
            unsafe { gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytemuck::bytes_of(&b)) };
        }
        if a.naga.is_some() {
            if let Some(u) = self.naga.ujung_sayap() {
                self.cahaya.catat(u, a.waktu, a.pita[1]);
            }
        }
        // peta bayangan dibersihkan walau naga tidak ada, supaya bayangan lama tidak tertinggal
        self.naga.bayangkan(gl, a.naga.is_some() && ada(256), &self.hitung);
        if ada(1024) {
            self.tokoh.bayangkan(gl, &self.hitung);
        }
        pasang(gl, DERAU + 1, self.naga.bayang.tek);
        self.pasca.buka(gl);
        if ada(256) {
            self.naga.gambar(gl, a, self.mutu, &self.hitung);
        }
        if ada(1024) {
            self.tokoh.gambar(gl, &self.hitung);
            self.musuh.gambar(gl, &self.hitung);
            let (tokoh, musuh) = (&self.tokoh, &self.musuh);
            self.sosok.gambar(gl, a, self.mutu, |s| tokoh.siap(s) || musuh.siap(s), &self.hitung);
        }
        let contoh = self.mutu != Mutu::Rendah && ada(16);
        if ada(128) {
            self.desa.gambar(gl, a.kam, &bidang, self.mutu, &self.hitung);
        }
        if ada(64) {
            self.hutan.pilih(a.kam, &bidang, self.mutu);
            self.hutan.gambar_dekat(gl, contoh, &self.hitung);
        }
        if ada(1) {
            self.medan.gambar(gl, a.kam, &bidang, &self.hitung);
        }
        if ada(64) {
            self.hutan.gambar_jauh(gl, contoh, &self.hitung);
        }
        let jejak = a.naga.map_or([0.0; 4], |n| [n.keadaan.pos.x, n.keadaan.pos.z, 0.0, a.sapu]);
        if ada(2) {
            self.laut.gambar(gl, jejak, &self.hitung);
        }
        if ada(4) {
            self.langit.gambar(gl, &self.hitung);
        }
        unsafe {
            gl.enable(glow::BLEND);
            // alfa kanvas (cahaya bloom) ikut tertutup oleh benda tembus pandang di depannya
            gl.blend_func_separate(glow::SRC_ALPHA, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE_MINUS_SRC_ALPHA);
            gl.depth_mask(false);
            gl.disable(glow::CULL_FACE);
        }
        if ada(8) {
            self.awan.gambar(gl, a.kam, a.waktu * 5.0, &self.hitung);
        }
        if ada(512) {
            // cahaya: warnanya sudah dikalikan alfa, dan alfanya menambah bloom
            unsafe { gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA) };
            let remang = halus(0.34, 0.06, s.matahari.y);
            let banyak = if self.mutu == Mutu::Rendah { [150, 70] } else { [320, 150] };
            self.cahaya.gambar_butir(gl, a.kam.extend(a.waktu), 1.0 / h.max(1) as f32, &Pandang::baru(a.lihat, a.fov), &a.pelita, 0.18 + 0.82 * remang, banyak, self.mutu != Mutu::Rendah, &self.hitung);
            if a.naga.is_some() {
                self.cahaya.gambar_pita(gl, a.kam, a.waktu, a.pita[1], a.pita[0], &self.hitung);
            }
        }
        unsafe { gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA) };
        self.naga.gambar_hantu(gl, a, &self.hitung);
        if ada(1024) {
            self.vfx.gambar(gl, a, self.mutu, &self.hitung);
        }
        unsafe {
            gl.enable(glow::CULL_FACE);
            gl.depth_mask(true);
            gl.disable(glow::BLEND);
        }
        // letak matahari di layar untuk berkas sinar
        let m = proyeksi * putar * s.matahari.extend(0.0);
        let (mx, my) = (m.x / m.w.max(1e-3) * 0.5 + 0.5, m.y / m.w.max(1e-3) * 0.5 + 0.5);
        let tepi = halus(0.75, 0.35, (mx - 0.5).abs().max((my - 0.5).abs()));
        let kuat = if m.w > 0.0 { tepi * halus(-0.06, 0.04, s.matahari.y) * halus(0.75, 0.25, s.matahari.y) } else { 0.0 };
        self.pasca.tutup(gl, self.layar.0, self.layar.1, &Akhir { matahari: [mx, my, kuat, 0.0], laju: self.laju, tirai: a.tirai, bloom: self.mutu != Mutu::Rendah && ada(32) }, &self.hitung);
    }
}

fn tekstur(gl: &Gl, n: usize) -> Result<glow::Texture, String> {
    crate::gl::tekstur(gl, Isi { w: n, h: n, dalam: glow::RGBA8, susun: glow::RGBA, jenis: glow::UNSIGNED_BYTE, data: Some(&tekstur::derau()) }, Saring::Bertingkat, true)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn suasana_sinambung_sepanjang_hari() {
        let vek = |s: &Suasana| [s.atas, s.cakrawala, s.pijar, s.cahaya, s.amb_atas, s.amb_bawah];
        let (a, b) = (Suasana::pada(0.0, 0), Suasana::pada(1.0 - 1e-6, 0));
        assert!(vek(&a).iter().zip(vek(&b)).all(|(x, y)| x.distance(y) < 0.01));
        let mut lalu = Suasana::pada(0.0, 0);
        for i in 1..=4000 {
            let s = Suasana::pada(i as f32 / 4000.0, 0);
            for (x, y) in vek(&lalu).iter().zip(vek(&s)) {
                assert!(x.distance(y) < 0.05 && y.is_finite(), "loncat di {i}");
            }
            assert!((s.arah.length() - 1.0).abs() < 1e-4 && s.arah.y > 0.0);
            lalu = s;
        }
        assert!(Suasana::pada(f32::NAN, 0).atas.is_finite());
    }
}
