//! Menggambar naga dan penunggangnya, termasuk peta bayangannya sendiri.
use crate::gerak::Gerak;
use crate::gl::*;
use crate::langit::SEGITIGA;
use crate::model::{Barang, MAKS_TULANG, Model};
use crate::pelukis::{Adegan, Mutu};
use glam::{Mat4, Vec3};
use glow::HasContext;

const BAYANG: i32 = 512;
/// Setengah lebar daerah yang tercakup peta bayangan.
const CAKUP: f32 = 15.0;

pub struct PetaBayang {
    pub tek: glow::Texture,
    fbo: glow::Framebuffer,
}

pub struct Naga {
    prog: Program,
    gelap: Program,
    pub bayang: PetaBayang,
    badan: Option<[Barang; 4]>,
    gerak: Option<Gerak>,
    warna: Option<glow::Texture>,
    arah: Option<Sasaran>,
    tulang: Vec<[f32; 4]>,
}

const SATU: [[f32; 8]; 1] = [[0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.0]];

impl Naga {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let kepala = format!("#define TULANG {}\n{}\n{}", MAKS_TULANG * 3, include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"));
        let vs = |bayang: u32| format!("#define BAYANG {bayang}\n{kepala}\n{}", include_str!("glsl/naga.vert"));
        let fs = format!("{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/naga.frag"));
        Ok(Self {
            prog: Program::baru(gl, "naga", &vs(0), &fs)?,
            gelap: Program::baru(gl, "bayangan naga", &vs(1), "void main(){}")?,
            bayang: peta_bayang(gl)?,
            badan: None,
            gerak: None,
            warna: None,
            arah: None,
            tulang: vec![],
        })
    }

    /// `nama` berkas model: bara, wyvern, ular, amfiter, kolosal, pari.
    pub fn pasang(&mut self, gl: &Gl, _nama: &str, m: &Model) -> Result<(), String> {
        let b = |nama: &str| Barang::baru(gl, m.cari(nama)?);
        self.badan = Some([b("bara_0")?, b("penunggang_0")?, b("bara_1")?, b("penunggang_1")?]);
        self.gerak = Some(Gerak::baru(&m.tulang)?);
        Ok(())
    }

    pub fn pasang_warna(&mut self, gl: &Gl, _nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.warna = Some(kosong(gl, unggah, true)?);
        Ok(())
    }

    /// Dari gambar tinggi, buat peta arah permukaan sekali saja di GPU.
    pub fn pasang_tinggi(&mut self, gl: &Gl, _nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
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
        self.arah = Some(s);
        Ok(())
    }

    pub fn segarkan(&mut self) {
        if let Some(g) = &mut self.gerak {
            g.segarkan();
        }
    }

    pub fn ujung_sayap(&self) -> Option<[Vec3; 2]> {
        self.gerak.as_ref().map(Gerak::ujung_sayap)
    }

    pub fn gerakkan(&mut self, a: &Adegan) {
        if let (Some(g), Some(n)) = (&mut self.gerak, a.naga) {
            let n = &n.keadaan;
            g.langkah(a.dt, &n.pose);
            g.matriks(Mat4::from_rotation_translation(n.putaran, n.pos), &mut self.tulang);
        }
    }

    /// Dunia ke peta bayangan: tegak lurus cahaya, jauh ke bawah supaya bayangan sampai ke tanah.
    pub fn cahaya(pos: Vec3, arah: Vec3) -> Mat4 {
        let atas = if arah.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let lihat = glam::camera::rh::view::look_at_mat4(pos + arah * 40.0, pos, atas);
        glam::camera::rh::proj::opengl::orthographic(-CAKUP, CAKUP, -CAKUP, CAKUP, 1.0, 440.0) * lihat
    }

    pub fn bayangkan(&self, gl: &Gl, ada: bool, hitung: &Hitung) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.bayang.fbo));
            gl.viewport(0, 0, BAYANG, BAYANG);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            let (Some(b), Some(g), true) = (&self.badan, &self.gerak, ada) else { return };
            gl.disable(glow::CULL_FACE);
            self.gelap.pakai(gl);
            self.gelap.f4s(gl, "uTulang", &self.tulang);
            self.gelap.f1(gl, "uKembung", g.kembung);
            for x in &b[2..] {
                x.gambar(gl, &self.gelap, &SATU, hitung);
            }
            gl.enable(glow::CULL_FACE);
        }
    }

    /// Naga bertubuh cahaya, digambar sesudah semua benda padat.
    pub fn gambar_hantu(&self, _gl: &Gl, _a: &Adegan, _hitung: &Hitung) {}

    pub fn gambar(&self, gl: &Gl, a: &Adegan, mutu: Mutu, hitung: &Hitung) {
        let (Some(b), Some(g), Some(warna), Some(arah), Some(n)) = (&self.badan, &self.gerak, self.warna, &self.arah, a.naga) else { return };
        let n = &n.keadaan;
        self.prog.pakai(gl);
        self.prog.f4s(gl, "uTulang", &self.tulang);
        self.prog.f1(gl, "uKembung", g.kembung);
        self.prog.f4(gl, "uDaya", [n.daya, n.pose.rahang, 0.0, 0.0]);
        pasang(gl, A, warna);
        pasang(gl, A + 1, arah.tek);
        let jauh = if mutu == Mutu::Rendah { 26.0 } else { 60.0 };
        let k = if n.pos.distance(a.kam) < jauh { 0 } else { 2 };
        unsafe { gl.disable(glow::CULL_FACE) };
        for x in &b[k..k + 2] {
            x.gambar(gl, &self.prog, &SATU, hitung);
        }
        unsafe { gl.enable(glow::CULL_FACE) };
    }
}

fn kosong(gl: &Gl, unggah: impl FnOnce() -> Result<(), String>, bertingkat: bool) -> Result<glow::Texture, String> {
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
