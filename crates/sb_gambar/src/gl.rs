//! Pembungkus tipis WebGL2: program, tekstur, larik titik, dan sasaran gambar.
use bytemuck::{Pod, Zeroable};
use glow::HasContext;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

pub type Gl = Rc<glow::Context>;

/// Tiap pengambil tekstur selalu berada di satuan yang sama di semua shader,
/// jadi tekstur bersama cukup dipasang sekali per bingkai.
const PENGAMBIL: [(&str, i32); 10] = [
    ("uTinggi", 0),
    ("uNormal", 1),
    ("uBahan", 2),
    ("uSurya", 3),
    ("uRinci", 4),
    ("uDerau", 5),
    ("uBayang", 6),
    ("uA", 7),
    ("uB", 8),
    ("uC", 9),
];
pub const TINGGI: u32 = 0;
pub const NORMAL: u32 = 1;
pub const BAHAN: u32 = 2;
pub const SURYA: u32 = 3;
pub const RINCI: u32 = 4;
pub const DERAU: u32 = 5;
pub const A: u32 = 7;

const KEPALA: &str = "#version 300 es\nprecision highp float; precision highp int; precision highp sampler2DArray; precision highp sampler2DShadow;\n";
const BERSAMA: &str = include_str!("glsl/bersama.glsl");

/// Data yang sama untuk semua shader dalam satu bingkai. Susunannya kembar dengan `bersama.glsl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Bingkai {
    pub vp: [f32; 16],
    /// Dari titik layar kembali ke arah pandang.
    pub balik: [f32; 16],
    /// Dunia ke peta bayangan naga.
    pub bayang: [f32; 16],
    pub kam: [f32; 4],
    pub cahaya: [f32; 4],
    pub warna: [f32; 4],
    pub atas: [f32; 4],
    pub cakrawala: [f32; 4],
    pub pijar: [f32; 4],
    pub amb_atas: [f32; 4],
    pub amb_bawah: [f32; 4],
    pub matahari: [f32; 4],
    pub bulan: [f32; 4],
    pub layar: [f32; 4],
}

/// Biaya gambar satu bingkai.
#[derive(Default)]
pub struct Hitung {
    pub panggilan: Cell<u32>,
    pub segitiga: Cell<u32>,
}

impl Hitung {
    pub fn tambah(&self, segitiga: u32) {
        self.panggilan.set(self.panggilan.get() + 1);
        self.segitiga.set(self.segitiga.get() + segitiga);
    }
    pub fn nol(&self) {
        self.panggilan.set(0);
        self.segitiga.set(0);
    }
}

pub struct Program {
    pub id: glow::Program,
    lok: HashMap<String, glow::UniformLocation>,
}

impl Program {
    /// Ganti isi program, misalnya setelah pindah pulau.
    pub fn ganti(&mut self, gl: &Gl, baru: Self) {
        unsafe { gl.delete_program(self.id) };
        *self = baru;
    }

    pub fn baru(gl: &Gl, nama: &str, vs: &str, fs: &str) -> Result<Self, String> {
        unsafe {
            let id = gl.create_program()?;
            let mut bagian = vec![];
            for (jenis, isi) in [(glow::VERTEX_SHADER, vs), (glow::FRAGMENT_SHADER, fs)] {
                let s = gl.create_shader(jenis)?;
                gl.shader_source(s, &format!("{KEPALA}{BERSAMA}\n#line 1\n{isi}"));
                gl.compile_shader(s);
                gl.attach_shader(id, s);
                bagian.push(s);
            }
            gl.link_program(id);
            if !gl.get_program_link_status(id) {
                let mut pesan = format!("shader {nama}: {}", gl.get_program_info_log(id));
                for s in &bagian {
                    if !gl.get_shader_compile_status(*s) {
                        pesan += &format!("\n{}", gl.get_shader_info_log(*s));
                    }
                }
                return Err(pesan);
            }
            for s in bagian {
                gl.delete_shader(s);
            }
            if let Some(i) = gl.get_uniform_block_index(id, "Bingkai") {
                gl.uniform_block_binding(id, i, 0);
            }
            gl.use_program(Some(id));
            let mut lok = HashMap::new();
            for i in 0..gl.get_active_uniforms(id) {
                if let Some(u) = gl.get_active_uniform(id, i) {
                    let nama = u.name.trim_end_matches("[0]").to_string();
                    if let Some(l) = gl.get_uniform_location(id, &nama) {
                        if let Some((_, n)) = PENGAMBIL.iter().find(|p| p.0 == nama) {
                            gl.uniform_1_i32(Some(&l), *n);
                        }
                        lok.insert(nama, l);
                    }
                }
            }
            Ok(Self { id, lok })
        }
    }

    pub fn pakai(&self, gl: &Gl) {
        unsafe { gl.use_program(Some(self.id)) }
    }
    pub fn f1(&self, gl: &Gl, nama: &str, v: f32) {
        unsafe { gl.uniform_1_f32(self.lok.get(nama), v) }
    }
    pub fn f4s(&self, gl: &Gl, nama: &str, v: &[[f32; 4]]) {
        unsafe { gl.uniform_4_f32_slice(self.lok.get(nama), bytemuck::cast_slice(v)) }
    }
    pub fn f4(&self, gl: &Gl, nama: &str, v: [f32; 4]) {
        unsafe { gl.uniform_4_f32_slice(self.lok.get(nama), &v) }
    }
}

/// Cara membaca tekstur.
#[derive(Clone, Copy, PartialEq)]
pub enum Saring {
    Dekat,
    Halus,
    /// Halus dengan tingkat pengecilan.
    Bertingkat,
}

pub struct Isi<'a> {
    pub w: usize,
    pub h: usize,
    pub dalam: u32,
    pub susun: u32,
    pub jenis: u32,
    pub data: Option<&'a [u8]>,
}

pub fn tekstur(gl: &Gl, isi: Isi, saring: Saring, ulang: bool) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0 + A);
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(glow::TEXTURE_2D, 0, isi.dalam as i32, isi.w as i32, isi.h as i32, 0, isi.susun, isi.jenis, glow::PixelUnpackData::Slice(isi.data));
        atur(gl, glow::TEXTURE_2D, saring, ulang);
        Ok(t)
    }
}

pub fn tekstur_lapis(gl: &Gl, w: usize, lapis: usize, data: &[u8]) -> Result<glow::Texture, String> {
    unsafe {
        let t = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0 + A);
        gl.bind_texture(glow::TEXTURE_2D_ARRAY, Some(t));
        let w = w as i32;
        gl.tex_image_3d(glow::TEXTURE_2D_ARRAY, 0, glow::RGBA8 as i32, w, w, lapis as i32, 0, glow::RGBA, glow::UNSIGNED_BYTE, glow::PixelUnpackData::Slice(Some(data)));
        atur(gl, glow::TEXTURE_2D_ARRAY, Saring::Bertingkat, true);
        if gl.supported_extensions().contains("EXT_texture_filter_anisotropic") {
            gl.tex_parameter_f32(glow::TEXTURE_2D_ARRAY, 0x84FE, 4.0);
        }
        Ok(t)
    }
}

unsafe fn atur(gl: &Gl, t: u32, saring: Saring, ulang: bool) {
    unsafe {
        let (kecil, besar) = match saring {
            Saring::Dekat => (glow::NEAREST, glow::NEAREST),
            Saring::Halus => (glow::LINEAR, glow::LINEAR),
            Saring::Bertingkat => (glow::LINEAR_MIPMAP_LINEAR, glow::LINEAR),
        };
        gl.tex_parameter_i32(t, glow::TEXTURE_MIN_FILTER, kecil as i32);
        gl.tex_parameter_i32(t, glow::TEXTURE_MAG_FILTER, besar as i32);
        let bungkus = if ulang { glow::REPEAT } else { glow::CLAMP_TO_EDGE } as i32;
        gl.tex_parameter_i32(t, glow::TEXTURE_WRAP_S, bungkus);
        gl.tex_parameter_i32(t, glow::TEXTURE_WRAP_T, bungkus);
        if saring == Saring::Bertingkat {
            gl.generate_mipmap(t);
        }
    }
}

pub fn pasang(gl: &Gl, satuan: u32, t: glow::Texture) {
    unsafe {
        gl.active_texture(glow::TEXTURE0 + satuan);
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
    }
}

/// Satu atribut titik: (nomor, banyak, jenis, geser, cara baca).
#[derive(Clone, Copy)]
pub enum Baca {
    /// Bilangan pecahan, atau bulat yang dibaca apa adanya sebagai pecahan.
    Biasa,
    /// Bulat yang dipetakan ke 0..1 atau -1..1.
    Norma,
    /// Bulat tetap bulat.
    Bulat,
}
pub type Atribut = (u32, i32, u32, i32, Baca);

pub fn penyangga(gl: &Gl, jenis: u32, data: &[u8], tetap: bool) -> Result<glow::Buffer, String> {
    unsafe {
        let b = gl.create_buffer()?;
        gl.bind_buffer(jenis, Some(b));
        gl.buffer_data_u8_slice(jenis, data, if tetap { glow::STATIC_DRAW } else { glow::DYNAMIC_DRAW });
        Ok(b)
    }
}

/// Pasang atribut dari `b` ke larik titik yang sedang terikat.
pub fn atribut(gl: &Gl, b: glow::Buffer, langkah: i32, per: u32, daftar: &[Atribut]) {
    unsafe {
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(b));
        for &(n, banyak, jenis, geser, baca) in daftar {
            gl.enable_vertex_attrib_array(n);
            match baca {
                Baca::Bulat => gl.vertex_attrib_pointer_i32(n, banyak, jenis, langkah, geser),
                _ => gl.vertex_attrib_pointer_f32(n, banyak, jenis, matches!(baca, Baca::Norma), langkah, geser),
            }
            gl.vertex_attrib_divisor(n, per);
        }
    }
}

pub fn larik(gl: &Gl) -> Result<glow::VertexArray, String> {
    unsafe {
        let v = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(v));
        Ok(v)
    }
}

/// Sasaran gambar satu tekstur, untuk memanggang dan olah akhir.
pub struct Sasaran {
    pub fbo: glow::Framebuffer,
    pub tek: glow::Texture,
    pub w: i32,
    pub h: i32,
}

impl Sasaran {
    pub fn baru(gl: &Gl, w: i32, h: i32, saring: Saring) -> Result<Self, String> {
        unsafe {
            let tek = tekstur(gl, Isi { w: w as usize, h: h as usize, dalam: glow::RGBA8, susun: glow::RGBA, jenis: glow::UNSIGNED_BYTE, data: None }, saring, false)?;
            let fbo = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tek), 0);
            Ok(Self { fbo, tek, w, h })
        }
    }
    pub fn pakai(&self, gl: &Gl) {
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.fbo));
            gl.viewport(0, 0, self.w, self.h);
        }
    }
    pub fn hapus(&self, gl: &Gl) {
        unsafe {
            gl.delete_framebuffer(self.fbo);
            gl.delete_texture(self.tek);
        }
    }
}
