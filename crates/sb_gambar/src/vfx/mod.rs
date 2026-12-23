//! Menggambar semua `Gambar` selain benda padat dan makhluk: batik yang menyala di udara.
mod butir;
mod susun;

use crate::gl::*;
use crate::pelukis::{Adegan, Mutu};
use butir::Kolam;
use glow::HasContext;
use susun::{LANGKAH, LAPIS_CORONG, Susunan};

/// Titik per benda untuk jaring yang dibentuk dari nomor titik; kembar dengan shadernya.
const TITIK_CORONG: i32 = 24 * 8 * 6;
const TITIK_OMBAK: i32 = 32 * 8 * 6;

pub struct Vfx {
    papan: Program,
    bola: Program,
    datar: Program,
    sinar: Program,
    corong: Program,
    ombak: Program,
    layar: Program,
    larik: glow::VertexArray,
    kosong: glow::VertexArray,
    isi: glow::Buffer,
    kolam: Kolam,
    susunan: Susunan,
}

impl Vfx {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        macro_rules! program {
            ($n:literal) => {
                Program::baru(gl, $n, include_str!(concat!("../glsl/", $n, ".vert")), include_str!(concat!("../glsl/", $n, ".frag")))?
            };
        }
        let kosong = larik(gl)?;
        let larik = larik(gl)?;
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        Ok(Self {
            papan: program!("vfx_papan"),
            bola: program!("vfx_bola"),
            datar: program!("vfx_datar"),
            sinar: program!("vfx_sinar"),
            corong: program!("vfx_corong"),
            ombak: program!("vfx_ombak"),
            layar: program!("vfx_layar"),
            larik,
            kosong,
            isi,
            kolam: Kolam::default(),
            susunan: Susunan::default(),
        })
    }

    /// Sesudah semua benda padat dan awan. Pencampuran sudah ONE, ONE_MINUS_SRC_ALPHA; kedalaman hanya dibaca.
    pub fn gambar(&mut self, gl: &Gl, a: &Adegan, mutu: Mutu, hitung: &Hitung) {
        self.kolam.maju(a.dt, a.gambar, mutu);
        self.susunan.susun(a.gambar, &self.kolam, a.kam, a.fov, mutu);
        let s = &self.susunan;
        // kelir lebih dulu, supaya efek tetap berwarna di depan siluet
        if s.wayang > 0.004 {
            self.kelir(gl, s.wayang, hitung);
        }
        if !s.data.is_empty() {
            unsafe {
                gl.bind_vertex_array(Some(self.larik));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.isi));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&s.data), glow::STREAM_DRAW);
            }
            let urutan = [
                (&self.ombak, s.ombak, TITIK_OMBAK, 1, glow::TRIANGLES),
                (&self.corong, s.corong, TITIK_CORONG, LAPIS_CORONG, glow::TRIANGLES),
                (&self.datar, s.datar, 4, 1, glow::TRIANGLE_STRIP),
                (&self.bola, s.bola, 4, 1, glow::TRIANGLE_STRIP),
                (&self.papan, s.papan, 4, 1, glow::TRIANGLE_STRIP),
                (&self.sinar, s.sinar, 4, 1, glow::TRIANGLE_STRIP),
            ];
            for (prog, (awal, n), titik, lapis, bentuk) in urutan {
                if n == 0 {
                    continue;
                }
                prog.pakai(gl);
                let g = (awal * LANGKAH) as i32;
                let daftar = [0, 1, 2, 3].map(|k| (k, 4, glow::FLOAT, g + k as i32 * 16, Baca::Biasa));
                atribut(gl, self.isi, LANGKAH as i32, lapis, &daftar);
                let banyak = n as i32 * lapis as i32;
                unsafe { gl.draw_arrays_instanced(bentuk, 0, titik, banyak) };
                hitung.tambah((if bentuk == glow::TRIANGLES { titik / 3 } else { titik - 2 } * banyak) as u32);
            }
        }
        if s.tirai[3] > 0.004 {
            self.tirai(gl, s.tirai, hitung);
        }
    }

    fn layar_penuh(&self, gl: &Gl, ragam: f32, hitung: &Hitung) {
        self.layar.f1(gl, "uRagam", ragam);
        unsafe { gl.draw_arrays(glow::TRIANGLES, 0, 3) };
        hitung.tambah(1);
    }

    /// Kelir wayang tanpa membaca tekstur kedalaman: langit (kedalaman kosong) lolos uji biasa, benda padat lolos uji terbalik.
    fn kelir(&self, gl: &Gl, kuat: f32, hitung: &Hitung) {
        self.layar.pakai(gl);
        self.layar.f4(gl, "uW", [0.0, 0.0, 0.0, kuat]);
        unsafe {
            gl.bind_vertex_array(Some(self.kosong));
            // layar ini menutup cahaya di belakangnya, tidak menambah bloom
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE_MINUS_SRC_ALPHA);
        }
        self.layar_penuh(gl, 1.0, hitung);
        unsafe { gl.depth_func(glow::GREATER) };
        self.layar_penuh(gl, 2.0, hitung);
        unsafe {
            gl.depth_func(glow::LEQUAL);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        }
    }

    /// `warna` sudah dikalikan alfa.
    fn tirai(&self, gl: &Gl, warna: [f32; 4], hitung: &Hitung) {
        self.layar.pakai(gl);
        self.layar.f4(gl, "uW", warna);
        unsafe {
            gl.bind_vertex_array(Some(self.kosong));
            gl.disable(glow::DEPTH_TEST);
            gl.blend_func_separate(glow::ONE, glow::ONE_MINUS_SRC_ALPHA, glow::ZERO, glow::ONE_MINUS_SRC_ALPHA);
        }
        self.layar_penuh(gl, 0.0, hitung);
        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        }
    }
}
