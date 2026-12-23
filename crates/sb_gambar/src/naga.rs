//! Menggambar naga dan penunggangnya, termasuk peta bayangannya sendiri.
use crate::gerak::Gerak;
use crate::gl::*;
use crate::langit::SEGITIGA;
use crate::model::{Barang, MAKS_TULANG, Model, Tulang};
use crate::pelukis::{Adegan, Mutu};
use glam::{Mat4, Quat, Vec3};
use glow::HasContext;
use sb_kontrak::NagaTampil;
use sb_kontrak::isi::Tubuh;

const BAYANG: i32 = 512;
/// Setengah lebar daerah yang tercakup peta bayangan.
pub const CAKUP: f32 = 15.0;

pub struct PetaBayang {
    pub tek: glow::Texture,
    fbo: glow::Framebuffer,
}

/// Lebar punggung di pelana tiap tubuh; kaki penunggang mengangkang mengikutinya.
const LEBAR: [f32; TUBUH] = [1.0, 0.72, 0.755, 0.747, 2.0, 1.9];
const TUBUH: usize = Tubuh::SEMUA.len();
/// Naga tambahan yang digambar paling banyak.
const LAIN: usize = 4;

/// Berkas satu tubuh; model dan gambarnya tiba terpisah.
#[derive(Default)]
struct Aset {
    /// Naga dekat, penunggang dekat, naga jauh, penunggang jauh; lalu rangkanya.
    model: Option<([Barang; 4], Vec<Tulang>)>,
    warna: Option<glow::Texture>,
    arah: Option<Sasaran>,
}

impl Aset {
    fn siap(&self) -> bool {
        self.model.is_some() && self.warna.is_some() && self.arah.is_some()
    }
}

/// Seekor naga yang sedang tampil.
struct Rupa {
    tampil: NagaTampil,
    /// Tubuh yang benar-benar dipakai: Bara bila miliknya belum dimuat.
    badan: usize,
    gerak: Gerak,
    tulang: Vec<[f32; 4]>,
}

/// Pelana naga pemain pada bingkai ini, untuk penunggang di `tokoh.rs`.
pub struct Tunggangan {
    pub pelana: Mat4,
    pub badan: Quat,
    pub kepala: Quat,
    pub selendang: [Quat; 6],
    pub skala: f32,
    pub lebar: f32,
    pub rahang: f32,
    pub daya: f32,
}

pub struct Naga {
    prog: Program,
    hantu: Program,
    gelap: Program,
    pub bayang: PetaBayang,
    aset: [Aset; TUBUH],
    pemain: Option<Rupa>,
    lain: Vec<Rupa>,
}

const SATU: [[f32; 8]; 1] = [[0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.0]];

fn nomor(nama: &str) -> Result<usize, String> {
    Tubuh::SEMUA.iter().position(|t| t.model() == nama).ok_or_else(|| format!("tubuh naga {nama} tidak dikenal"))
}

/// Batas jarak model rinci.
fn jauh(mutu: Mutu) -> f32 {
    if mutu == Mutu::Rendah { 26.0 } else { 60.0 }
}

fn linear(h: u32) -> Vec3 {
    Vec3::from([16, 8, 0].map(|g| (((h >> g) & 255) as f32 / 255.0).powf(2.2)))
}

/// Rona sisik, selaput, dan motif (linear); w adalah kekuatan pengganti warna tekstur.
/// Bara polos bernilai nol semua, jadi tampil persis seperti teksturnya.
fn rona(n: &NagaTampil, warna: [u32; 3]) -> [[f32; 4]; 3] {
    let asli = n.id == 0;
    let gelap = n.gelap.clamp(0.0, 1.0);
    let (nila, ungu) = (linear(0x17113a), linear(0xa858ff));
    let badan = |h: u32| {
        if asli { nila.extend(gelap * 0.9).to_array() } else { linear(h).lerp(nila, gelap * 0.9).extend(1.0).to_array() }
    };
    let corak = (n.corak % 4) as usize;
    let geser = Quat::from_axis_angle(Vec3::ONE.normalize(), [0.0, 0.7, -0.8, 2.6][corak]);
    let motif = (geser * linear(warna[2])).max(Vec3::ZERO).lerp(ungu, gelap);
    let kuat = if asli && corak == 0 { gelap } else { 1.0 };
    [badan(warna[0]), badan(warna[1]), motif.extend(kuat).to_array()]
}

/// Lanjutkan gerak naga yang sama, atau mulai yang baru.
fn hidup(aset: &[Aset; TUBUH], lama: Option<Rupa>, n: &NagaTampil, dt: f32) -> Option<Rupa> {
    let mau = sb_isi::naga(n.id).tubuh as usize;
    let badan = if aset.get(mau).is_some_and(Aset::siap) { mau } else { 0 };
    let mut r = match lama.filter(|r| r.tampil.id == n.id && r.badan == badan) {
        Some(r) => r,
        None => Rupa { tampil: *n, badan, gerak: Gerak::baru(&aset.get(badan)?.model.as_ref()?.1).ok()?, tulang: vec![] },
    };
    r.tampil = *n;
    r.gerak.atur_gaya(*Tubuh::SEMUA.get(badan)?);
    r.gerak.atur_kepala(1.0 + 0.08 * n.tahap.min(2) as f32);
    let k = &n.keadaan;
    r.gerak.langkah(dt, &k.pose);
    let skala = if n.skala > 0.0 { n.skala } else { 1.0 };
    r.gerak.matriks(Mat4::from_scale_rotation_translation(Vec3::splat(skala), k.putaran, k.pos), &mut r.tulang);
    Some(r)
}

impl Naga {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let kepala = format!("#define TULANG {}\n{}\n{}", MAKS_TULANG * 3, include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"));
        let vs = |bayang: u32| format!("#define BAYANG {bayang}\n{kepala}\n{}", include_str!("glsl/naga.vert"));
        let fs = |hantu: u32| format!("#define HANTU {hantu}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/naga.frag"));
        Ok(Self {
            prog: Program::baru(gl, "naga", &vs(0), &fs(0))?,
            hantu: Program::baru(gl, "naga cahaya", &vs(0), &fs(1))?,
            gelap: Program::baru(gl, "bayangan naga", &vs(1), "void main(){}")?,
            bayang: peta_bayang(gl)?,
            aset: Default::default(),
            pemain: None,
            lain: vec![],
        })
    }

    /// `nama` berkas model: bara, wyvern, ular, amfiter, kolosal, pari.
    pub fn pasang(&mut self, gl: &Gl, nama: &str, m: &Model) -> Result<(), String> {
        let i = nomor(nama)?;
        Gerak::baru(&m.tulang)?;
        let b = |j: String| Barang::baru(gl, m.cari(&j)?);
        let barang = [b(format!("{nama}_0"))?, b("penunggang_0".into())?, b(format!("{nama}_1"))?, b("penunggang_1".into())?];
        if let Some(a) = self.aset.get_mut(i) {
            a.model = Some((barang, m.tulang.clone()));
        }
        Ok(())
    }

    pub fn pasang_warna(&mut self, gl: &Gl, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let i = nomor(nama)?;
        let t = kosong(gl, unggah, true)?;
        if let Some(a) = self.aset.get_mut(i) {
            a.warna = Some(t);
        }
        Ok(())
    }

    /// Dari gambar tinggi, buat peta arah permukaan sekali saja di GPU.
    pub fn pasang_tinggi(&mut self, gl: &Gl, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let i = nomor(nama)?;
        let asal = kosong(gl, unggah, false)?;
        let s = Sasaran::baru(gl, 1024, 1024, Saring::Bertingkat)?;
        let prog = Program::baru(gl, "arah kulit", SEGITIGA, include_str!("glsl/arah.frag"))?;
        unsafe {
            let v = larik(gl)?;
            s.pakai(gl);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            prog.pakai(gl);
            pasang(gl, A, asal);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.enable(glow::DEPTH_TEST);
            pasang(gl, A, s.tek);
            gl.generate_mipmap(glow::TEXTURE_2D);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
            gl.delete_vertex_array(v);
            gl.delete_texture(asal);
            gl.delete_program(prog.id);
        }
        if let Some(a) = self.aset.get_mut(i) {
            a.arah = Some(s);
        }
        Ok(())
    }

    pub fn segarkan(&mut self) {
        for r in self.pemain.iter_mut().chain(&mut self.lain) {
            r.gerak.segarkan();
        }
    }

    /// Kosong bila penunggangnya terlalu jauh untuk digambar rinci.
    pub fn tunggangan(&self, kam: Vec3, mutu: Mutu) -> Option<Tunggangan> {
        let r = self.pemain.as_ref().filter(|r| r.tampil.hantu <= 0.0)?;
        let skala = if r.tampil.skala > 0.0 { r.tampil.skala } else { 1.0 };
        if r.tampil.keadaan.pos.distance(kam) > jauh(mutu) * skala.max(1.0) {
            return None;
        }
        let (pelana, badan, kepala, selendang) = r.gerak.tunggangan();
        Some(Tunggangan { pelana, badan, kepala, selendang, skala, lebar: LEBAR[r.badan], rahang: r.gerak.rahang(), daya: r.tampil.keadaan.daya })
    }

    /// Penunggang rinci sudah digambar: yang lama dikuncupkan ke genggamannya, tinggal pelana dan tali kekang.
    pub fn pegang(&mut self, genggam: Option<Vec3>) {
        let (Some(r), Some(p)) = (&mut self.pemain, genggam) else { return };
        for i in r.gerak.tulang_penunggang() {
            for (baris, x) in r.tulang[i * 3..i * 3 + 3].iter_mut().zip(p.to_array()) {
                *baris = [0.0, 0.0, 0.0, x];
            }
        }
    }

    pub fn ujung_sayap(&self) -> Option<[Vec3; 2]> {
        self.pemain.as_ref().map(|r| r.gerak.ujung_sayap())
    }

    pub fn gerakkan(&mut self, a: &Adegan) {
        let lama = self.pemain.take();
        self.pemain = a.naga.and_then(|n| hidup(&self.aset, lama, &n, a.dt));
        let mut lama = std::mem::take(&mut self.lain).into_iter();
        self.lain = a.naga_lain.iter().take(LAIN).filter_map(|n| hidup(&self.aset, lama.next(), n, a.dt)).collect();
    }

    /// Dunia ke peta bayangan: tegak lurus cahaya, jauh ke bawah supaya bayangan sampai ke tanah.
    pub fn cahaya(pos: Vec3, arah: Vec3, cakup: f32, mundur: f32, dalam: f32) -> Mat4 {
        let atas = if arah.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let lihat = glam::camera::rh::view::look_at_mat4(pos + arah * mundur, pos, atas);
        glam::camera::rh::proj::opengl::orthographic(-cakup, cakup, -cakup, cakup, 1.0, dalam) * lihat
    }

    pub fn bayangkan(&self, gl: &Gl, ada: bool, hitung: &Hitung) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.bayang.fbo));
            gl.viewport(0, 0, BAYANG, BAYANG);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            let (Some(r), true) = (&self.pemain, ada) else { return };
            let Some((b, _)) = self.aset.get(r.badan).and_then(|a| a.model.as_ref()) else { return };
            if r.tampil.hantu > 0.0 {
                return;
            }
            gl.disable(glow::CULL_FACE);
            self.gelap.pakai(gl);
            self.gelap.f4s(gl, "uTulang", &r.tulang);
            self.gelap.f1(gl, "uKembung", r.gerak.kembung);
            for x in &b[2..] {
                x.gambar(gl, &self.gelap, &SATU, hitung);
            }
            gl.enable(glow::CULL_FACE);
        }
    }

    /// Naga bertubuh cahaya, digambar sesudah semua benda padat.
    pub fn gambar_hantu(&self, gl: &Gl, a: &Adegan, hitung: &Hitung) {
        for r in self.pemain.iter().chain(&self.lain).filter(|r| r.tampil.hantu > 0.0) {
            self.satu(gl, a, &self.hantu, r, 60.0, false, hitung);
        }
    }

    pub fn gambar(&self, gl: &Gl, a: &Adegan, mutu: Mutu, hitung: &Hitung) {
        let jauh = jauh(mutu);
        unsafe { gl.disable(glow::CULL_FACE) };
        let pemain = self.pemain.iter().map(|r| (r, true));
        for (r, tunggang) in pemain.chain(self.lain.iter().map(|r| (r, false))).filter(|(r, _)| r.tampil.hantu <= 0.0) {
            self.satu(gl, a, &self.prog, r, jauh, tunggang, hitung);
        }
        unsafe { gl.enable(glow::CULL_FACE) };
    }

    #[allow(clippy::too_many_arguments)]
    fn satu(&self, gl: &Gl, a: &Adegan, prog: &Program, r: &Rupa, jauh: f32, tunggang: bool, hitung: &Hitung) {
        let Some(Aset { model: Some((b, _)), warna: Some(warna), arah: Some(arah) }) = self.aset.get(r.badan) else { return };
        let (n, k) = (&r.tampil, &r.tampil.keadaan);
        let [sisik, selaput, motif] = rona(n, sb_isi::naga(n.id).warna);
        prog.pakai(gl);
        prog.f4s(gl, "uTulang", &r.tulang);
        prog.f1(gl, "uKembung", r.gerak.kembung);
        prog.f4(gl, "uDaya", [k.daya, k.pose.rahang, n.tahap.min(2) as f32, n.hantu.clamp(0.0, 1.0)]);
        prog.f4(gl, "uSisik", sisik);
        prog.f4(gl, "uSelaput", selaput);
        prog.f4(gl, "uMotif", motif);
        pasang(gl, A, *warna);
        pasang(gl, A + 1, arah.tek);
        let [dekat, naik, jauh_, naik_jauh] = b;
        let (tubuh, orang) = if k.pos.distance(a.kam) < jauh * n.skala.max(1.0) { (dekat, naik) } else { (jauh_, naik_jauh) };
        tubuh.gambar(gl, prog, &SATU, hitung);
        if tunggang {
            orang.gambar(gl, prog, &SATU, hitung);
        }
    }
}

pub fn kosong(gl: &Gl, unggah: impl FnOnce() -> Result<(), String>, bertingkat: bool) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0 + A);
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        unggah()?;
        let kecil = if bertingkat {
            gl.generate_mipmap(glow::TEXTURE_2D);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
            glow::LINEAR_MIPMAP_LINEAR
        } else {
            glow::LINEAR
        };
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, kecil as i32);
        if gl.supported_extensions().contains("EXT_texture_filter_anisotropic") {
            gl.tex_parameter_f32(glow::TEXTURE_2D, 0x84FE, 4.0);
        }
        Ok(t)
    }
}

fn peta_bayang(gl: &Gl) -> Result<PetaBayang, String> {
    let n = BAYANG as usize;
    let tek = tekstur(gl, Isi { w: n, h: n, dalam: glow::DEPTH_COMPONENT16, susun: glow::DEPTH_COMPONENT, jenis: glow::UNSIGNED_SHORT, data: None }, Saring::Halus, false)?;
    unsafe {
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE as i32);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL as i32);
        let fbo = gl.create_framebuffer()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(tek), 0);
        gl.draw_buffers(&[glow::NONE]);
        gl.read_buffer(glow::NONE);
        Ok(PetaBayang { tek, fbo })
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn naga(id: u8, corak: u8, gelap: f32) -> NagaTampil {
        NagaTampil { id, keadaan: sb_kontrak::KeadaanNaga { pos: Vec3::ZERO, putaran: Quat::IDENTITY, kecepatan: Vec3::ZERO, pose: Default::default(), daya: 0.0 }, skala: 1.0, tahap: 0, corak, hantu: 0.0, gelap }
    }

    #[test]
    fn bara_polos_tidak_diwarnai_ulang() {
        let w = sb_isi::naga(0).warna;
        assert!(rona(&naga(0, 0, 0.0), w).iter().all(|v| v[3] == 0.0));
        assert!(rona(&naga(3, 0, 0.0), w).iter().all(|v| v[3] == 1.0));
        assert_eq!(rona(&naga(0, 2, 0.0), w)[2][3], 1.0);
        for c in 0..4 {
            assert!(rona(&naga(5, c, 1.0), w).iter().flatten().all(|v| v.is_finite() && *v >= 0.0));
        }
    }
}
