//! Hutan: model Blender di dekat kamera, gambar datar dari model yang sama di kejauhan.
use crate::corak::{Corak, corak};
use crate::gl::*;
use crate::medan::terlihat;
use crate::model::{Barang, Model, Salinan};
use crate::pelukis::Mutu;
use bytemuck::Zeroable;
use glam::{Mat4, Vec3, Vec4};
use glow::HasContext;
use sb_dunia::{JenisPohon, PARUH, Pohon};
use sb_kontrak::hitung::halus;

const NAMA: [&str; JenisPohon::JUMLAH] = ["rindang", "jati", "kelapa", "flamboyan", "cemara", "meranggas", "perdu", "batu"];
/// Enam jenis pertama cukup tinggi untuk terlihat dari jauh.
const TINGGI_JAUH: usize = 6;
const SISI: usize = 32;
const LEBAR: f32 = PARUH * 2.0 / SISI as f32;
/// Sudut pandang gambar datar; harus sama dengan `jauh.vert`.
const TEGAK: [f32; 3] = [0.05, 0.60, 1.25];
const UBIN: i32 = 256;

struct Sel {
    dari: usize,
    sampai: usize,
    bawah: Vec3,
    atas: Vec3,
}

struct Lembar {
    warna: Sasaran,
    arah: Sasaran,
}

pub struct Hutan {
    dekat: Program,
    jauh: Program,
    barang: Vec<Barang>,
    tipe: [[f32; 4]; TINGGI_JAUH],
    daun: Option<glow::Texture>,
    lembar: Option<Lembar>,
    vao: glow::VertexArray,
    isi: glow::Buffer,
    pohon: Vec<Pohon>,
    sel: Vec<Sel>,
    kumpul: Vec<Vec<Salinan>>,
    datar: Vec<Salinan>,
    corak: &'static Corak,
}

fn program(gl: &Gl, panggang: u32) -> Result<Program, String> {
    let vs = format!("{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"), include_str!("glsl/pohon.vert"));
    let fs = format!("#define PANGGANG {panggang}\n{}\n{}\n{}", include_str!("glsl/pudar.glsl"), include_str!("glsl/daun.glsl"), include_str!("glsl/pohon.frag"));
    Program::baru(gl, "pohon", &vs, &fs)
}

impl Hutan {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let vs = format!("{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/jauh.vert"));
        let fs = format!("{}\n{}\n{}", include_str!("glsl/pudar.glsl"), include_str!("glsl/daun.glsl"), include_str!("glsl/jauh.frag"));
        let vao = larik(gl)?;
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, isi, 32, 1, &[(0, 4, glow::FLOAT, 0, Baca::Biasa), (1, 4, glow::FLOAT, 16, Baca::Biasa)]);
        Ok(Self {
            dekat: program(gl, 0)?,
            jauh: Program::baru(gl, "pohon jauh", &vs, &fs)?,
            barang: vec![],
            tipe: [[1.0; 4]; TINGGI_JAUH],
            daun: None,
            lembar: None,
            vao,
            isi,
            pohon: vec![],
            sel: vec![],
            kumpul: vec![vec![]; NAMA.len() * 2],
            datar: vec![],
            corak: corak(0),
        })
    }

    pub fn pasang(&mut self, gl: &Gl, m: &Model) -> Result<(), String> {
        self.barang.clear();
        for (i, nama) in NAMA.iter().enumerate() {
            for k in 0..2 {
                let j = m.cari(&format!("{nama}_{k}"))?;
                if k == 0 && i < TINGGI_JAUH {
                    let ujung = |a: usize| j.kecil[a].abs().max((j.kecil[a] + j.besar[a] * 65535.0).abs());
                    let atas = j.kecil[1] + j.besar[1] * 65535.0;
                    self.tipe[i] = [ujung(0).max(ujung(2)), atas, atas * 0.5, JenisPohon::tajuk(jenis(i)).1];
                }
                self.barang.push(Barang::baru(gl, j)?);
            }
        }
        Ok(())
    }

    pub fn pasang_daun(&mut self, gl: &Gl, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        unsafe {
            let t = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0 + A);
            gl.bind_texture(glow::TEXTURE_2D, Some(t));
            unggah()?;
            gl.generate_mipmap(glow::TEXTURE_2D);
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR as i32);
            // pengecilan berhenti sebelum empat gambar daun saling bocor
            gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
            self.daun = Some(t);
        }
        Ok(())
    }

    pub fn tanam(&mut self, pohon: &[Pohon], pulau: u8) {
        self.corak = corak(pulau);
        let nomor = |p: &Pohon| {
            let k = |v: f32| (((v + PARUH) / LEBAR) as usize).min(SISI - 1);
            k(p.z) * SISI + k(p.x)
        };
        self.pohon = pohon.to_vec();
        self.pohon.sort_by_key(nomor);
        self.sel.clear();
        let mut dari = 0;
        while dari < self.pohon.len() {
            let n = nomor(&self.pohon[dari]);
            let sampai = dari + self.pohon[dari..].iter().take_while(|p| nomor(p) == n).count();
            let (mut bawah, mut atas) = (Vec3::MAX, Vec3::MIN);
            for p in &self.pohon[dari..sampai] {
                let r = 6.0 * p.skala;
                bawah = bawah.min(Vec3::new(p.x - r, p.y - 1.0, p.z - r));
                atas = atas.max(Vec3::new(p.x + r, p.y + 14.0 * p.skala, p.z + r));
            }
            self.sel.push(Sel { dari, sampai, bawah, atas });
            dari = sampai;
        }
    }

    pub fn perlu_panggang(&self) -> bool {
        self.lembar.is_none() && self.daun.is_some() && !self.barang.is_empty()
    }

    /// Potret tiap pohon tinggi dari tiga ketinggian pandang: warnanya, lalu arah permukaannya.
    pub fn panggang(&mut self, gl: &Gl, ubo: glow::Buffer) {
        let hasil = (|| {
            let (w, h) = (UBIN * TINGGI_JAUH as i32, UBIN * TEGAK.len() as i32);
            let l = Lembar { warna: Sasaran::baru(gl, w, h, Saring::Bertingkat)?, arah: Sasaran::baru(gl, w, h, Saring::Bertingkat)? };
            for (s, mode, dasar) in [(&l.warna, 1, [0.36, 0.46, 0.20, 0.0]), (&l.arah, 2, [0.5, 0.5, 1.0, 0.6])] {
                let dalam = unsafe {
                    s.pakai(gl);
                    let d = gl.create_renderbuffer()?;
                    gl.bind_renderbuffer(glow::RENDERBUFFER, Some(d));
                    gl.renderbuffer_storage(glow::RENDERBUFFER, glow::DEPTH_COMPONENT16, w, h);
                    gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(d));
                    gl.clear_color(dasar[0], dasar[1], dasar[2], dasar[3]);
                    gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
                    gl.disable(glow::CULL_FACE);
                    d
                };
                let prog = program(gl, mode)?;
                prog.pakai(gl);
                prog.f1(gl, "uTepi", 0.5);
                if let Some(d) = self.daun {
                    pasang(gl, A, d);
                }
                for (i, t) in self.tipe.iter().enumerate() {
                    for (b, e) in TEGAK.iter().enumerate() {
                        let arah = Vec3::new(0.0, e.sin(), e.cos());
                        let pusat = Vec3::Y * t[2];
                        let lihat = glam::camera::rh::view::look_at_mat4(pusat + arah * 40.0, pusat, Vec3::Y);
                        let (x, y) = (t[0] * 1.06, (t[1] * 0.5 * e.cos() + t[0] * e.sin()) * 1.06);
                        let vp = glam::camera::rh::proj::opengl::orthographic(-x, x, -y, y, 1.0, 80.0) * lihat;
                        let f = Bingkai { vp: vp.to_cols_array(), bayang: Mat4::from_mat3(glam::Mat3::from_mat4(lihat)).to_cols_array(), cahaya: [0.0, 1.0, 0.0, 1.0], ..Bingkai::zeroed() };
                        unsafe {
                            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(ubo));
                            gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytemuck::bytes_of(&f));
                            gl.viewport(i as i32 * UBIN, b as i32 * UBIN, UBIN, UBIN);
                        }
                        prog.f4(gl, "uTajuk", [t[3], t[1], 0.0, 0.0]);
                        self.barang[i * 2].gambar(gl, &prog, &[[0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.0]], &Hitung::default());
                    }
                }
                unsafe {
                    gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, None);
                    gl.delete_renderbuffer(dalam);
                    gl.delete_program(prog.id);
                    gl.enable(glow::CULL_FACE);
                }
            }
            for s in [&l.warna, &l.arah] {
                pasang(gl, A, s.tek);
                unsafe {
                    gl.generate_mipmap(glow::TEXTURE_2D);
                    gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
                }
            }
            Ok::<_, String>(l)
        })();
        match hasil {
            Ok(l) => self.lembar = Some(l),
            // tanpa gambar datar, hutan jauh kosong tetapi permainan tetap berjalan
            Err(_) => self.daun = None,
        }
    }

    /// Bagi pohon yang terlihat ke dalam tiga tingkat rincian.
    pub fn pilih(&mut self, kam: Vec3, bidang: &[Vec4; 6], mutu: Mutu) {
        self.kumpul.iter_mut().for_each(Vec::clear);
        self.datar.clear();
        let (satu, dua, kecil) = match mutu {
            Mutu::Rendah => (60.0, 130.0, 170.0),
            Mutu::Sedang => (100.0, 230.0, 280.0),
            Mutu::Tinggi => (160.0, 380.0, 420.0),
        };
        for s in &self.sel {
            if !terlihat(bidang, s.bawah, s.atas) {
                continue;
            }
            let dekat = (kam.clamp(s.bawah, s.atas) - kam).length();
            for p in &self.pohon[s.dari..s.sampai] {
                let i = p.jenis as usize;
                let datar = |pudar: f32| [p.x, p.y, p.z, p.skala, i as f32, if p.putar > std::f32::consts::PI { -1.0 } else { 1.0 }, p.rona, pudar];
                if dekat > dua * 1.1 {
                    if i < TINGGI_JAUH {
                        self.datar.push(datar(1.0));
                        continue;
                    }
                    if dekat > kecil {
                        continue;
                    }
                }
                let d = Vec3::new(p.x - kam.x, p.y - kam.y, p.z - kam.z).length();
                let (sin, cos) = p.putar.sin_cos();
                let utuh = |pudar: f32| [p.x, p.y, p.z, p.skala, cos, sin, p.rona, pudar];
                let a = halus(satu * 1.08, satu * 0.92, d);
                if a > 0.0 {
                    self.kumpul[i * 2].push(utuh(a));
                }
                if i < TINGGI_JAUH {
                    let b = halus(dua * 1.1, dua * 0.9, d);
                    if a < 1.0 && b > 0.0 {
                        self.kumpul[i * 2 + 1].push(utuh(if a > 0.0 { -a } else { b }));
                    }
                    if b < 1.0 {
                        self.datar.push(datar(if b > 0.0 { -b } else { 1.0 }));
                    }
                } else if a < 1.0 && d < kecil {
                    self.kumpul[i * 2 + 1].push(utuh(if a > 0.0 { -a } else { halus(kecil, kecil * 0.8, d) }));
                }
            }
        }
    }

    fn mulai(gl: &Gl, contoh: bool) {
        unsafe {
            gl.disable(glow::CULL_FACE);
            // alfa dipakai untuk menghaluskan tepi daun, bukan untuk bloom
            gl.color_mask(true, true, true, false);
            if contoh {
                gl.enable(glow::SAMPLE_ALPHA_TO_COVERAGE);
            }
        }
    }

    fn usai(gl: &Gl) {
        unsafe {
            gl.disable(glow::SAMPLE_ALPHA_TO_COVERAGE);
            gl.color_mask(true, true, true, true);
            gl.enable(glow::CULL_FACE);
        }
    }

    pub fn gambar_dekat(&self, gl: &Gl, contoh: bool, hitung: &Hitung) {
        let Some(daun) = self.daun else { return };
        if self.barang.is_empty() {
            return;
        }
        Self::mulai(gl, contoh);
        self.dekat.pakai(gl);
        self.dekat.f1(gl, "uTepi", if contoh { 0.05 } else { 0.5 });
        self.dekat.f4s(gl, "uDaun", &self.corak.daun);
        self.dekat.f4(gl, "uLapis", self.corak.lapis);
        pasang(gl, A, daun);
        for (k, s) in self.kumpul.iter().enumerate() {
            let (tinggi, jari) = jenis(k / 2).tajuk();
            self.dekat.f4(gl, "uTajuk", [jari, tinggi, 0.0, 0.0]);
            self.barang[k].gambar(gl, &self.dekat, s, hitung);
        }
        Self::usai(gl);
    }

    pub fn gambar_jauh(&self, gl: &Gl, contoh: bool, hitung: &Hitung) {
        let Some(l) = &self.lembar else { return };
        if self.datar.is_empty() {
            return;
        }
        Self::mulai(gl, contoh);
        self.jauh.pakai(gl);
        self.jauh.f1(gl, "uTepi", if contoh { 0.05 } else { 0.5 });
        self.jauh.f4s(gl, "uTipe", &self.tipe);
        self.jauh.f4s(gl, "uDaun", &self.corak.daun);
        self.jauh.f4(gl, "uLapis", self.corak.lapis);
        pasang(gl, A, l.warna.tek);
        pasang(gl, A + 1, l.arah.tek);
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.isi));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&self.datar), glow::STREAM_DRAW);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, self.datar.len() as i32);
        }
        hitung.tambah(self.datar.len() as u32 * 2);
        Self::usai(gl);
    }
}

fn jenis(i: usize) -> JenisPohon {
    [JenisPohon::Rindang, JenisPohon::Jati, JenisPohon::Kelapa, JenisPohon::Flamboyan, JenisPohon::Cemara, JenisPohon::Meranggas, JenisPohon::Perdu, JenisPohon::Batu][i.min(7)]
}
