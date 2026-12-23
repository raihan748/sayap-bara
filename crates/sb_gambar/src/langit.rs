//! Langit digambar sesudah benda padat, jadi piksel yang tertutup tidak dihitung.
use crate::gl::*;
use glow::HasContext;

/// Shader dirakit khusus untuk satu pulau: tabel warna yang dibaca per piksel mahal di GPU kecil.
fn program(gl: &Gl, pulau: u8) -> Result<Program, String> {
    Program::baru(gl, "langit", SEGITIGA, &format!("#define PULAU {pulau}\n{}", include_str!("glsl/langit.frag")))
}

pub struct Langit {
    prog: Program,
    kosong: glow::VertexArray,
}

impl Langit {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        Ok(Self { prog: program(gl, 0)?, kosong: larik(gl)? })
    }
    pub fn siapkan(&mut self, gl: &Gl, pulau: u8) -> Result<(), String> {
        self.prog.ganti(gl, program(gl, pulau)?);
        Ok(())
    }

    pub fn gambar(&self, gl: &Gl, hitung: &Hitung) {
        self.prog.pakai(gl);
        unsafe {
            gl.bind_vertex_array(Some(self.kosong));
            gl.depth_mask(false);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.depth_mask(true);
        }
        hitung.tambah(1);
    }
}

/// Satu segitiga yang menutup layar, tepat di bidang terjauh.
pub const SEGITIGA: &str = "out vec2 vU; void main(){ vec2 p=vec2(gl_VertexID==1?3.0:-1.0,gl_VertexID==2?3.0:-1.0); vU=p*0.5+0.5; gl_Position=vec4(p,1.0,1.0); }";
