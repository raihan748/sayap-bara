//! Awan gumpal. Bentuk dan arah permukaannya dipanggang sekali, lalu tiap awan cukup satu papan
//! yang tetap bereaksi pada arah matahari.
use crate::gl::*;
use glam::Vec3;
use glow::HasContext;
use sb_kontrak::Acak;
use sb_kontrak::hitung::campur;

const KOLOM: i32 = 2;
const BARIS: i32 = 4;
const W: i32 = 512;
const H: i32 = 256;
/// Awan berputar kembali setelah hanyut sejauh ini.
const LEBAR: f32 = 9000.0;

struct Gumpal {
    pos: Vec3,
    lebar: f32,
    ragam: u32,
    cermin: f32,
}

pub struct Awan {
    prog: Program,
    vao: glow::VertexArray,
    isi: glow::Buffer,
    atlas: Sasaran,
    daftar: Vec<Gumpal>,
    data: Vec<([f32; 4], [f32; 4])>,
}

impl Awan {
    pub fn baru(gl: &Gl, derau: glow::Texture) -> Result<Self, String> {
        let atlas = panggang(gl, derau)?;
        let prog = Program::baru(gl, "awan", include_str!("glsl/awan.vert"), include_str!("glsl/awan.frag"))?;
        let vao = larik(gl)?;
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, isi, 32, 1, &[(0, 4, glow::FLOAT, 0, Baca::Biasa), (1, 4, glow::FLOAT, 16, Baca::Biasa)]);
        let mut r = Acak::baru(505);
        let daftar = (0..64)
            .map(|k| {
                // kisi 8×8 yang digoyang supaya langit tidak pernah kosong atau menumpuk
                let (a, b) = ((k % 8) as f32, (k / 8) as f32);
                let besar = r.f().powf(1.6);
                Gumpal {
                    pos: Vec3::new((a + r.f() * 0.9) / 8.0 * LEBAR, campur(420.0, 760.0, r.f()) + besar * 90.0, (b + r.f() * 0.9) / 8.0 * LEBAR - LEBAR * 0.5),
                    lebar: campur(330.0, 980.0, besar),
                    ragam: (r.f() * (KOLOM * BARIS) as f32) as u32,
                    cermin: if r.f() < 0.5 { -1.0 } else { 1.0 },
                }
            })
            .collect();
        Ok(Self { prog, vao, isi, atlas, daftar, data: vec![] })
    }

    pub fn gambar(&mut self, gl: &Gl, kam: Vec3, geser: f32, hitung: &Hitung) {
        self.data.clear();
        for g in &self.daftar {
            let x = (g.pos.x + geser).rem_euclid(LEBAR) - LEBAR * 0.5;
            self.data.push(([x, g.pos.y, g.pos.z, g.lebar], [(g.ragam as i32 % KOLOM) as f32, (g.ragam as i32 / KOLOM) as f32, g.cermin, 0.0]));
        }
        let jauh = |p: &([f32; 4], [f32; 4])| (Vec3::new(p.0[0], p.0[1], p.0[2]) - kam).length_squared();
        self.data.sort_by(|a, b| jauh(b).total_cmp(&jauh(a)));
        self.prog.pakai(gl);
        pasang(gl, A, self.atlas.tek);
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.isi));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&datar(&self.data)), glow::STREAM_DRAW);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, self.data.len() as i32);
        }
        hitung.tambah(self.data.len() as u32 * 2);
    }
}

fn datar(d: &[([f32; 4], [f32; 4])]) -> Vec<[f32; 8]> {
    d.iter().map(|(a, b)| [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]).collect()
}

/// Tiap ragam: puluhan bola berderau yang ditumpuk dari belakang ke depan.
fn panggang(gl: &Gl, derau: glow::Texture) -> Result<Sasaran, String> {
    let s = Sasaran::baru(gl, W * KOLOM, H * BARIS, Saring::Bertingkat)?;
    let prog = Program::baru(gl, "panggang awan", include_str!("glsl/gumpal.vert"), include_str!("glsl/gumpal.frag"))?;
    let mut r = Acak::baru(77);
    let vao = larik(gl)?;
    let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
    atribut(gl, isi, 32, 1, &[(0, 4, glow::FLOAT, 0, Baca::Biasa), (1, 4, glow::FLOAT, 16, Baca::Biasa)]);
    unsafe {
        s.pakai(gl);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(glow::COLOR_BUFFER_BIT);
        gl.disable(glow::DEPTH_TEST);
        gl.enable(glow::BLEND);
        gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        prog.pakai(gl);
        pasang(gl, DERAU, derau);
        for k in 0..KOLOM * BARIS {
            let menara = r.antara(0.35, 1.0);
            let puncak = r.antara(-0.35, 0.35);
            let mut bola: Vec<[f32; 8]> = (0..190)
                .map(|_| {
                    // x -1..1, dasar rata, puncak menggunung di sekitar `puncak`
                    let x = (r.f() + r.f() + r.f()) / 1.5 - 1.0;
                    let atap = (1.0 - ((x - puncak) / 0.95).powi(2)).max(0.0).powf(0.8) * menara + 0.12;
                    let y = r.f().powf(0.75) * atap;
                    let jari = campur(0.21, 0.09, y / 1.1) * r.antara(0.45, 1.35) * (1.0 - x.abs() * 0.5);
                    [x * 0.80, y * 0.72 - 0.36, r.f() + y * 0.35, jari, r.f(), r.f(), y / 1.12, 0.0]
                })
                .collect();
            bola.sort_by(|a, b| a[2].total_cmp(&b[2]));
            gl.viewport(k % KOLOM * W, k / KOLOM * H, W, H);
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(isi));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&bola), glow::STREAM_DRAW);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, bola.len() as i32);
        }
        gl.disable(glow::BLEND);
        gl.enable(glow::DEPTH_TEST);
        gl.delete_buffer(isi);
        gl.delete_vertex_array(vao);
        gl.delete_program(prog.id);
        pasang(gl, A, s.tek);
        gl.generate_mipmap(glow::TEXTURE_2D);
    }
    Ok(s)
}
