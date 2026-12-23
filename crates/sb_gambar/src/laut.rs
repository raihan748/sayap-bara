//! Laut: cakram melingkar di sekitar kamera, makin jauh makin renggang.
use crate::gl::*;
use glow::HasContext;

pub struct Laut {
    prog: Program,
    vao: glow::VertexArray,
    indeks: i32,
    riak: glow::Texture,
}

fn program(gl: &Gl, pulau: u8) -> Result<Program, String> {
    let fs = format!("#define PULAU {pulau}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/laut.frag"));
    Program::baru(gl, "laut", include_str!("glsl/laut.vert"), &fs)
}

impl Laut {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let prog = program(gl, 0)?;
        const S: u16 = 72;
        let mut titik = vec![[0.0f32; 2]];
        let mut idx: Vec<u16> = (0..S).flat_map(|i| [0, 1 + (i + 1) % S, 1 + i]).collect();
        let mut r = 4.0f32;
        let mut k = 0u16;
        while r < 11_000.0 {
            for i in 0..S {
                let a = i as f32 / S as f32 * std::f32::consts::TAU;
                titik.push([a.cos() * r, a.sin() * r]);
            }
            if k > 0 {
                for i in 0..S {
                    let (a, b) = (1 + (k - 1) * S + i, 1 + (k - 1) * S + (i + 1) % S);
                    idx.extend([a, b, a + S, b, b + S, a + S]);
                }
            }
            k += 1;
            r *= 1.2;
        }
        let vao = larik(gl)?;
        let v = penyangga(gl, glow::ARRAY_BUFFER, bytemuck::cast_slice(&titik), true)?;
        atribut(gl, v, 8, 0, &[(0, 2, glow::FLOAT, 0, Baca::Biasa)]);
        penyangga(gl, glow::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&idx), true)?;
        let n = crate::tekstur::SISI;
        let riak = tekstur(gl, Isi { w: n, h: n, dalam: glow::RGBA8, susun: glow::RGBA, jenis: glow::UNSIGNED_BYTE, data: Some(&crate::tekstur::riak()) }, Saring::Bertingkat, true)?;
        Ok(Self { prog, vao, indeks: idx.len() as i32, riak })
    }

    pub fn siapkan(&mut self, gl: &Gl, pulau: u8) -> Result<(), String> {
        self.prog.ganti(gl, program(gl, pulau)?);
        Ok(())
    }

    /// `jejak`: titik di bawah naga dan kuatnya sapuan sayap di air.
    pub fn gambar(&self, gl: &Gl, jejak: [f32; 4], hitung: &Hitung) {
        self.prog.pakai(gl);
        self.prog.f4(gl, "uJejak", jejak);
        pasang(gl, A, self.riak);
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_elements(glow::TRIANGLES, self.indeks, glow::UNSIGNED_SHORT, 0);
        }
        hitung.tambah(self.indeks as u32 / 3);
    }
}
