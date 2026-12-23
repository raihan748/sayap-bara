//! Membaca `.sbm`, berkas model yang diekspor dari Blender oleh `alat/blender/umum.py`.
use crate::gl::*;
use glam::{Quat, Vec3};
use glow::HasContext;

/// Batas larik `uTulang` di `naga.vert`; tiga vec4 per tulang harus muat di 256 uniform.
pub const MAKS_TULANG: usize = 72;

/// Satu jaring: titik disimpan berkelompok per atribut, siap dikirim ke GPU apa adanya.
#[derive(Clone, Debug, PartialEq)]
pub struct Jaring {
    pub nama: String,
    pub bertulang: bool,
    pub kecil: [f32; 3],
    pub besar: [f32; 3],
    pub skala_uv: f32,
    pub banyak: usize,
    pub titik: Vec<u8>,
    pub indeks: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tulang {
    pub nama: String,
    /// Selalu lebih kecil dari nomor tulang ini sendiri.
    pub induk: Option<usize>,
    pub pos: Vec3,
}

/// Satu rekaman gerak: putaran tiap tulang dan geseran tulang pertama pada tiap bingkai.
#[derive(Clone, Debug, PartialEq)]
pub struct Klip {
    pub nama: String,
    pub fps: f32,
    pub tulang: usize,
    putar: Vec<[i16; 4]>,
    geser: Vec<Vec3>,
}

impl Klip {
    pub fn lama(&self) -> f32 {
        self.geser.len().saturating_sub(1) as f32 / self.fps
    }
    fn antara(&self, bingkai: f32) -> (usize, usize, f32) {
        let akhir = self.geser.len() - 1;
        let f = bingkai.clamp(0.0, akhir as f32);
        (f as usize, (f as usize + 1).min(akhir), f.fract())
    }
    pub fn putaran(&self, tulang: usize, bingkai: f32) -> Quat {
        let (a, b, t) = self.antara(bingkai);
        let q = |i: usize| self.putar.get(i * self.tulang + tulang).map_or(Quat::IDENTITY, |v| Quat::from_array(v.map(|x| f32::from(x) / 32767.0)));
        q(a).lerp(q(b), t)
    }
    pub fn geseran(&self, bingkai: f32) -> Vec3 {
        let (a, b, t) = self.antara(bingkai);
        self.geser[a].lerp(self.geser[b], t)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub tulang: Vec<Tulang>,
    pub jaring: Vec<Jaring>,
    /// Hanya tokoh dan bos; naga digerakkan oleh `gerak.rs`.
    pub klip: Vec<Klip>,
}

struct Pembaca<'a>(&'a [u8]);

impl<'a> Pembaca<'a> {
    fn ambil(&mut self, n: usize) -> Result<&'a [u8], String> {
        if n > self.0.len() {
            return Err("model terpotong".into());
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Ok(a)
    }
    fn u32(&mut self) -> Result<usize, String> {
        let b = self.ambil(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    }
    fn f32(&mut self) -> Result<f32, String> {
        let v = f32::from_bits(self.u32()? as u32);
        if v.is_finite() { Ok(v) } else { Err("model berisi angka rusak".into()) }
    }
}

impl Model {
    pub fn baca(isi: &[u8]) -> Result<Self, String> {
        let mut p = Pembaca(isi);
        if p.ambil(4)? != b"SBM1" {
            return Err("bukan berkas model Sayap Bara".into());
        }
        let (banyak, nt) = (p.u32()?, p.u32()?);
        if nt > MAKS_TULANG {
            return Err(format!("tulang terlalu banyak: {nt}"));
        }
        let mut tulang = vec![];
        for i in 0..nt {
            let nama = String::from_utf8_lossy(p.ambil(8)?).trim_end_matches('\0').to_string();
            let induk = p.u32()? as u32 as i32;
            if induk >= i as i32 {
                return Err(format!("tulang {nama}: induknya belum ada"));
            }
            tulang.push(Tulang { nama, induk: usize::try_from(induk).ok(), pos: Vec3::new(p.f32()?, p.f32()?, p.f32()?) });
        }
        let mut jaring = vec![];
        for _ in 0..banyak {
            let nama = String::from_utf8_lossy(p.ambil(24)?).trim_end_matches('\0').to_string();
            let bertulang = p.u32()? & 1 == 1;
            let (nt, ni) = (p.u32()?, p.u32()?);
            let kecil = [p.f32()?, p.f32()?, p.f32()?];
            let besar = [p.f32()?, p.f32()?, p.f32()?];
            let skala_uv = p.f32()?;
            if nt > 65_535 || ni % 3 != 0 || ni > 1 << 20 {
                return Err(format!("jaring {nama}: ukuran tidak masuk akal"));
            }
            let titik = p.ambil(nt * if bertulang { 28 } else { 20 })?.to_vec();
            let indeks: Vec<u16> = p.ambil(ni * 2)?.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
            p.ambil((4 - ni * 2 % 4) % 4)?;
            if indeks.iter().any(|&i| i as usize >= nt) {
                return Err(format!("jaring {nama}: segitiga menunjuk titik yang tidak ada"));
            }
            if bertulang && titik[nt * 20..nt * 24].iter().any(|&t| t as usize >= tulang.len()) {
                return Err(format!("jaring {nama}: menempel di tulang yang tidak ada"));
            }
            jaring.push(Jaring { nama, bertulang, kecil, besar, skala_uv, banyak: nt, titik, indeks });
        }
        let mut klip = vec![];
        if !p.0.is_empty() {
            if p.ambil(4)? != b"GRK1" {
                return Err("rekaman gerak tidak dikenal".into());
            }
            for _ in 0..p.u32()? {
                let nama = String::from_utf8_lossy(p.ambil(8)?).trim_end_matches('\0').to_string();
                let (n, fps) = (p.u32()?, p.f32()?);
                if n == 0 || n > 4096 || !(1.0..=120.0).contains(&fps) {
                    return Err(format!("gerak {nama}: ukuran tidak masuk akal"));
                }
                let putar = p.ambil(n * nt * 8)?.chunks_exact(8).map(|b| [0, 2, 4, 6].map(|i| i16::from_le_bytes([b[i], b[i + 1]]))).collect();
                let mut geser = Vec::with_capacity(n);
                for _ in 0..n {
                    geser.push(Vec3::new(p.f32()?, p.f32()?, p.f32()?));
                }
                klip.push(Klip { nama, fps, tulang: nt, putar, geser });
            }
        }
        Ok(Self { tulang, jaring, klip })
    }

    pub fn cari(&self, nama: &str) -> Result<&Jaring, String> {
        self.jaring.iter().find(|j| j.nama == nama).ok_or_else(|| format!("model {nama} tidak ada di berkas"))
    }
}

/// Letak satu salinan: posisi dan skala; kosinus, sinus, rona, pudar.
pub type Salinan = [f32; 8];

/// Jaring di GPU, digambar banyak sekaligus.
pub struct Barang {
    vao: glow::VertexArray,
    isi: glow::Buffer,
    pub indeks: i32,
    kecil: [f32; 4],
    besar: [f32; 4],
}

impl Barang {
    pub fn baru(gl: &Gl, j: &Jaring) -> Result<Self, String> {
        let vao = larik(gl)?;
        let v = penyangga(gl, glow::ARRAY_BUFFER, &j.titik, true)?;
        let n = j.banyak as i32;
        atribut(gl, v, 8, 0, &[(0, 4, glow::UNSIGNED_SHORT, 0, Baca::Biasa)]);
        atribut(gl, v, 4, 0, &[(1, 4, glow::BYTE, n * 8, Baca::Norma), (2, 4, glow::UNSIGNED_BYTE, n * 12, Baca::Norma), (3, 2, glow::SHORT, n * 16, Baca::Biasa)]);
        if j.bertulang {
            atribut(gl, v, 4, 0, &[(6, 4, glow::UNSIGNED_BYTE, n * 20, Baca::Bulat), (7, 4, glow::UNSIGNED_BYTE, n * 24, Baca::Norma)]);
        }
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, isi, 32, 1, &[(4, 4, glow::FLOAT, 0, Baca::Biasa), (5, 4, glow::FLOAT, 16, Baca::Biasa)]);
        penyangga(gl, glow::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&j.indeks), true)?;
        let ([a, b, c], [d, e, f]) = (j.kecil, j.besar);
        Ok(Self { vao, isi, indeks: j.indeks.len() as i32, kecil: [a, b, c, 0.0], besar: [d, e, f, j.skala_uv] })
    }

    pub fn gambar(&self, gl: &Gl, prog: &Program, salinan: &[Salinan], hitung: &Hitung) {
        if salinan.is_empty() {
            return;
        }
        prog.f4(gl, "uKecil", self.kecil);
        prog.f4(gl, "uBesar", self.besar);
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.isi));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(salinan), glow::STREAM_DRAW);
            gl.draw_elements_instanced(glow::TRIANGLES, self.indeks, glow::UNSIGNED_SHORT, 0, salinan.len() as i32);
        }
        hitung.tambah(self.indeks as u32 / 3 * salinan.len() as u32);
    }
}
