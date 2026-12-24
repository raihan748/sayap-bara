//! Menggambar `Gambar::Benda` dan `Gambar::Sosok` dari `benda.sbm` dan `musuh.sbm`.
//! Satu panggilan gambar per jaring yang dipakai; geraknya dihitung di shader titik, tanpa tulang.
use crate::gl::*;
use crate::model::{Jaring, Model};
use crate::pelukis::{Adegan, Mutu};
use crate::tekstur::{BATU, KAYU, SISIK};
use glam::{Mat4, Quat, Vec3};
use glow::HasContext;
use sb_kontrak::Gambar;
use sb_kontrak::tampil::{Benda, Sosok};

const BENDA: usize = Benda::NAMA.len();
/// Nomor jaring: benda lebih dulu, lalu sosok.
pub const JARING: usize = BENDA + Sosok::NAMA.len();

/// Tiga baris matriks 3×4, warna, lalu nyala, luka, fase, dan satu cadangan.
pub type Salinan = [f32; 20];

/// (jenis, acuan, arah, amplitudo) untuk `uGerak`: 0 diam, 1 kepak sayap, 2 juntai, 3 napas.
pub fn gerak(i: usize) -> [f32; 4] {
    const NAPAS: [f32; 4] = [3.0, 0.0, 0.0, 0.025];
    let kepak = |sumbu: f32, sudut: f32| [1.0, sumbu, 0.0, sudut];
    match i.checked_sub(BENDA) {
        None => [0.0; 4],
        Some(s) => match Sosok::NAMA.get(s).copied().unwrap_or("") {
            "bayang" => kepak(0.24, 0.55),
            "kembar" => kepak(0.56, 0.6),
            "penyelam" => kepak(0.2, 0.22),
            "penyanyi" => kepak(0.66, 0.45),
            "topeng" => kepak(0.22, 0.5),
            "pariinduk" => kepak(0.36, 0.38),
            "kawanan" => kepak(0.12, 0.75),
            "pengikat" => [2.0, -0.45, -1.0, 0.18],
            "ubur" => [2.0, 0.12, -1.0, 0.13],
            "penelankapal" => [2.0, 0.0, -1.0, 0.16],
            "akarmurka" => [2.0, 1.0, 1.0, 0.07],
            _ => NAPAS,
        },
    }
}

/// Jaring cadangan memakai fase sudut, sedangkan `fase` adalah detik.
fn laju_fase(s: Sosok) -> f32 {
    match s {
        Sosok::Kawanan => 13.0,
        Sosok::Bayang | Sosok::Kembar | Sosok::Penyelam | Sosok::Topeng | Sosok::PariInduk | Sosok::SiTopeng => 5.0,
        _ => 1.6,
    }
}

/// Letak lentera di tangan tokoh dan kuat cahayanya, untuk `uLampu`.
fn lampu(i: usize) -> [f32; 4] {
    match Benda::NAMA.get(i).copied().unwrap_or("") {
        "orang" => [0.158, 0.36, 0.22, 0.75],
        "raka" => [0.19, 0.70, 0.24, 0.95],
        // tanpa lentera; remang hangat dari desa di depannya
        "wulan" => [-0.25, 0.85, 0.75, 0.75],
        _ => [0.0; 4],
    }
}

/// Kerucut pandang yang longgar: tahan terhadap guling kamera dan layar selebar 2,4:1.
pub struct Pandang {
    lihat: Mat4,
    lereng: f32,
}

impl Pandang {
    pub fn baru(lihat: Mat4, fov: f32) -> Self {
        Self { lihat, lereng: (fov * 0.5).tan() * 2.6 }
    }
    pub fn kena(&self, pusat: Vec3, jari: f32) -> bool {
        let v = self.lihat.transform_point3(pusat);
        -v.z > -jari && v.x.hypot(v.y) <= (-v.z).max(0.0) * self.lereng + jari * self.lereng.hypot(1.0)
    }
}

/// Jari-jari bola pembatas dari titik asal, dengan ruang untuk gerak.
pub fn jari_jaring(j: &Jaring) -> f32 {
    Vec3::from_array([0, 1, 2].map(|i| j.kecil[i].abs().max((j.kecil[i] + j.besar[i] * 65535.0).abs()))).length() * 1.25
}

/// Nenek Wulan dan Raka memakai jaring cadangan dari `benda.sbm`, Si Penunggang Topeng jaring pasukannya.
pub fn jaring(s: Sosok) -> usize {
    match s {
        Sosok::Wulan => Benda::Wulan as usize,
        Sosok::Raka => Benda::Raka as usize,
        Sosok::SiTopeng => BENDA + Sosok::Topeng as usize,
        _ => BENDA + s as usize,
    }
}

/// Kumpulkan salinan per jaring. `jari` nol berarti jaringnya belum dimuat.
pub fn susun(daftar: &[Gambar], jari: &[f32; JARING], pandang: &Pandang, kumpul: &mut [Vec<Salinan>]) {
    kumpul.iter_mut().for_each(Vec::clear);
    for g in daftar {
        let (i, pos, putaran, skala, warna, ekor): (usize, Vec3, Quat, Vec3, [f32; 4], [f32; 4]) = match *g {
            Gambar::Benda { jenis, pos, putaran, skala, warna, nyala } => (jenis as usize, pos, putaran, skala, warna, [nyala, 0.0, 0.0, 0.0]),
            Gambar::Sosok { jenis, pos, putaran, skala, fase, luka, warna, nyala, .. } => {
                (jaring(jenis), pos, putaran, Vec3::splat(skala), warna, [nyala, luka.clamp(0.0, 1.0), fase * laju_fase(jenis), 0.0])
            }
            _ => continue,
        };
        let (Some(&r), Some(tujuan)) = (jari.get(i), kumpul.get_mut(i)) else { continue };
        let s = skala.abs();
        if r <= 0.0 || warna[3] <= 0.0 || s.min_element() < 1e-4 || !(pos.is_finite() && skala.is_finite() && putaran.is_finite()) || !pandang.kena(pos, r * s.max_element()) {
            continue;
        }
        let m = Mat4::from_scale_rotation_translation(skala, putaran.normalize(), pos);
        let mut d = [0.0; 20];
        for (k, v) in [m.row(0).to_array(), m.row(1).to_array(), m.row(2).to_array(), warna, ekor].into_iter().enumerate() {
            d[k * 4..k * 4 + 4].copy_from_slice(&v);
        }
        tujuan.push(d);
    }
}

struct Jala {
    vao: glow::VertexArray,
    isi: glow::Buffer,
    indeks: i32,
    kecil: [f32; 4],
    besar: [f32; 4],
}

impl Jala {
    fn baru(gl: &Gl, j: &Jaring) -> Result<Self, String> {
        let vao = larik(gl)?;
        let v = penyangga(gl, glow::ARRAY_BUFFER, &j.titik, true)?;
        let n = j.banyak as i32;
        atribut(gl, v, 8, 0, &[(0, 4, glow::UNSIGNED_SHORT, 0, Baca::Biasa)]);
        atribut(gl, v, 4, 0, &[(1, 4, glow::BYTE, n * 8, Baca::Norma), (2, 4, glow::UNSIGNED_BYTE, n * 12, Baca::Norma), (3, 2, glow::SHORT, n * 16, Baca::Biasa)]);
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        let salinan: [Atribut; 5] = std::array::from_fn(|k| (4 + k as u32, 4, glow::FLOAT, k as i32 * 16, Baca::Biasa));
        atribut(gl, isi, size_of::<Salinan>() as i32, 1, &salinan);
        penyangga(gl, glow::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&j.indeks), true)?;
        let ([a, b, c], [d, e, f]) = (j.kecil, j.besar);
        Ok(Self { vao, isi, indeks: j.indeks.len() as i32, kecil: [a, b, c, 0.0], besar: [d, e, f, j.skala_uv] })
    }
}

pub struct SosokGpu {
    prog: Program,
    jala: [Option<Jala>; JARING],
    jari: [f32; JARING],
    kumpul: Vec<Vec<Salinan>>,
}

impl SosokGpu {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let vs = format!("{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/sosok.vert"));
        let fs = format!("#define SISIK {SISIK}.0\n#define KAYU {KAYU}.0\n#define BATU {BATU}.0\n{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/pudar.glsl"), include_str!("glsl/sosok.frag"));
        Ok(Self { prog: Program::baru(gl, "sosok", &vs, &fs)?, jala: std::array::from_fn(|_| None), jari: [0.0; JARING], kumpul: vec![vec![]; JARING] })
    }

    /// `nama` adalah `benda` atau `musuh`.
    pub fn pasang(&mut self, gl: &Gl, nama: &str, m: &Model) -> Result<(), String> {
        let (awal, daftar): (usize, &[&str]) = if nama == "benda" { (0, &Benda::NAMA) } else { (BENDA, &Sosok::NAMA) };
        for ((n, jala), jari) in daftar.iter().zip(self.jala.iter_mut().skip(awal)).zip(self.jari.iter_mut().skip(awal)) {
            // Wulan dan Raka hanya ada di berkas benda, Sang Gerhana dan Si Penunggang Topeng hanya sebagai tokoh bertulang
            if awal > 0 && matches!(*n, "wulan" | "raka" | "gerhana" | "sitopeng") {
                continue;
            }
            let j = m.cari(n)?;
            *jala = Some(Jala::baru(gl, j)?);
            *jari = jari_jaring(j);
        }
        Ok(())
    }

    /// Bersama benda padat lain: menulis kedalaman, alfa keluaran adalah kekuatan bloom.
    /// `lewat`: sosok yang sudah digambar sebagai tokoh bertulang.
    pub fn gambar(&mut self, gl: &Gl, a: &Adegan, _mutu: Mutu, lewat: impl Fn(Sosok) -> bool, hitung: &Hitung) {
        let daftar: Vec<Gambar> = a.gambar.iter().filter(|g| !matches!(g, Gambar::Sosok { jenis, .. } if lewat(*jenis))).copied().collect();
        susun(&daftar, &self.jari, &Pandang::baru(a.lihat, a.fov), &mut self.kumpul);
        if self.kumpul.iter().all(Vec::is_empty) {
            return;
        }
        self.prog.pakai(gl);
        for (i, (s, j)) in self.kumpul.iter().zip(&self.jala).enumerate() {
            let (false, Some(j)) = (s.is_empty(), j) else { continue };
            self.prog.f4(gl, "uKecil", j.kecil);
            self.prog.f4(gl, "uBesar", j.besar);
            self.prog.f4(gl, "uGerak", gerak(i));
            self.prog.f4(gl, "uLampu", lampu(i));
            unsafe {
                gl.bind_vertex_array(Some(j.vao));
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(j.isi));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(s), glow::STREAM_DRAW);
                gl.draw_elements_instanced(glow::TRIANGLES, j.indeks, glow::UNSIGNED_SHORT, 0, s.len() as i32);
            }
            hitung.tambah(j.indeks as u32 / 3 * s.len() as u32);
        }
    }
}
