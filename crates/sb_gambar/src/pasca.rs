//! Kanvas dalam dan olah akhir. Bloom diambil dari kanal alfa, jadi tidak perlu gambar HDR.
use crate::gl::*;
use crate::langit::SEGITIGA;
use glow::HasContext;

const TINGKAT: usize = 4;

struct Ukuran {
    w: i32,
    h: i32,
    contoh: i32,
    fbo: glow::Framebuffer,
    warna: Option<glow::Renderbuffer>,
    dalam: glow::Renderbuffer,
    jadi: Sasaran,
    kecil: Vec<Sasaran>,
    berkas: Sasaran,
}

pub struct Pasca {
    ukuran: Option<Ukuran>,
    turun: Program,
    naik: Program,
    berkas: Program,
    akhir: Program,
    kosong: glow::VertexArray,
}

/// Bahan olah akhir satu bingkai.
pub struct Akhir {
    /// Letak matahari di layar (0..1) dan kuat berkas sinarnya.
    pub matahari: [f32; 4],
    /// Dorongan laju 0..1: tepi layar tertarik.
    pub laju: f32,
    pub tirai: [f32; 4],
    pub bloom: bool,
}

impl Pasca {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        Ok(Self {
            ukuran: None,
            turun: Program::baru(gl, "bloom turun", SEGITIGA, include_str!("glsl/turun.frag"))?,
            naik: Program::baru(gl, "bloom naik", SEGITIGA, include_str!("glsl/naik.frag"))?,
            berkas: Program::baru(gl, "berkas", SEGITIGA, include_str!("glsl/berkas.frag"))?,
            akhir: Program::baru(gl, "akhir", SEGITIGA, include_str!("glsl/akhir.frag"))?,
            kosong: larik(gl)?,
        })
    }

    pub fn ukuran(&self) -> (i32, i32) {
        self.ukuran.as_ref().map_or((0, 0), |u| (u.w, u.h))
    }

    pub fn atur(&mut self, gl: &Gl, w: i32, h: i32, contoh: i32) -> Result<(), String> {
        if self.ukuran.as_ref().is_some_and(|u| (u.w, u.h, u.contoh) == (w, h, contoh)) {
            return Ok(());
        }
        unsafe {
            if let Some(u) = self.ukuran.take() {
                gl.delete_framebuffer(u.fbo);
                gl.delete_renderbuffer(u.dalam);
                if let Some(r) = u.warna {
                    gl.delete_renderbuffer(r);
                }
                u.jadi.hapus(gl);
                u.berkas.hapus(gl);
                u.kecil.iter().for_each(|s| s.hapus(gl));
            }
            let contoh_nyata = contoh.min(gl.get_parameter_i32(glow::MAX_SAMPLES));
            let jadi = Sasaran::baru(gl, w, h, Saring::Halus)?;
            let fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            let warna = if contoh_nyata > 1 {
                let r = gl.create_renderbuffer()?;
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(r));
                gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, contoh_nyata, glow::RGBA8, w, h);
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(r));
                Some(r)
            } else {
                gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(jadi.tek), 0);
                None
            };
            let dalam = gl.create_renderbuffer()?;
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(dalam));
            gl.renderbuffer_storage_multisample(glow::RENDERBUFFER, if warna.is_some() { contoh_nyata } else { 0 }, glow::DEPTH_COMPONENT24, w, h);
            gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::RENDERBUFFER, Some(dalam));
            let s = gl.check_framebuffer_status(glow::FRAMEBUFFER);
            if s != glow::FRAMEBUFFER_COMPLETE {
                return Err(format!("kanvas dalam {w}x{h} ditolak GPU ({s:#x})"));
            }
            let kecil = (0..TINGKAT).map(|k| Sasaran::baru(gl, (w >> (k + 2)).max(1), (h >> (k + 2)).max(1), Saring::Halus)).collect::<Result<Vec<_>, _>>()?;
            let berkas = Sasaran::baru(gl, (w >> 3).max(1), (h >> 3).max(1), Saring::Halus)?;
            self.ukuran = Some(Ukuran { w, h, contoh, fbo, warna, dalam, jadi, kecil, berkas });
        }
        Ok(())
    }

    /// Mulai menggambar adegan ke kanvas dalam.
    pub fn buka(&self, gl: &Gl) {
        let Some(u) = &self.ukuran else { return };
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(u.fbo));
            gl.viewport(0, 0, u.w, u.h);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    /// Kirim ke layar berukuran `w`×`h`.
    pub fn tutup(&self, gl: &Gl, w: i32, h: i32, a: &Akhir, hitung: &Hitung) {
        let Some(u) = &self.ukuran else { return };
        let segitiga = || unsafe {
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            hitung.tambah(1);
        };
        unsafe {
            if u.warna.is_some() {
                gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(u.fbo));
                gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(u.jadi.fbo));
                gl.blit_framebuffer(0, 0, u.w, u.h, 0, 0, u.w, u.h, glow::COLOR_BUFFER_BIT, glow::NEAREST);
                gl.invalidate_framebuffer(glow::READ_FRAMEBUFFER, &[glow::COLOR_ATTACHMENT0, glow::DEPTH_ATTACHMENT]);
            }
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            gl.bind_vertex_array(Some(self.kosong));
            if a.bloom {
                self.turun.pakai(gl);
                let mut asal = u.jadi.tek;
                let mut lebar = (u.w, u.h);
                for (k, s) in u.kecil.iter().enumerate() {
                    s.pakai(gl);
                    pasang(gl, A, asal);
                    self.turun.f4(gl, "uL", [1.0 / lebar.0 as f32, 1.0 / lebar.1 as f32, if k == 0 { 1.0 } else { 0.0 }, 0.0]);
                    segitiga();
                    (asal, lebar) = (s.tek, (s.w, s.h));
                }
                u.berkas.pakai(gl);
                self.berkas.pakai(gl);
                self.berkas.f4(gl, "uM", a.matahari);
                pasang(gl, A, u.kecil[1].tek);
                segitiga();
                self.naik.pakai(gl);
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE);
                for k in (1..TINGKAT).rev() {
                    let (s, d) = (&u.kecil[k], &u.kecil[k - 1]);
                    d.pakai(gl);
                    pasang(gl, A, s.tek);
                    self.naik.f4(gl, "uL", [1.0 / s.w as f32, 1.0 / s.h as f32, 0.85, 0.0]);
                    segitiga();
                }
                gl.disable(glow::BLEND);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, w, h);
            self.akhir.pakai(gl);
            pasang(gl, A, u.jadi.tek);
            pasang(gl, A + 1, u.kecil[0].tek);
            pasang(gl, A + 2, u.berkas.tek);
            let skala = u.h as f32 / h.max(1) as f32;
            self.akhir.f4(gl, "uL", [1.0 / u.w as f32, 1.0 / u.h as f32, if a.bloom { 1.0 } else { 0.0 }, if skala < 0.98 { 0.35 } else { 0.0 }]);
            self.akhir.f1(gl, "uLaju", a.laju);
            self.akhir.f4(gl, "uTirai", a.tirai);
            segitiga();
            gl.enable(glow::DEPTH_TEST);
        }
    }
}
