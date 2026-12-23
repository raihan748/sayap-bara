//! Cahaya yang melayang: pelita terbang, kunang-kunang, dan pita batik di ujung sayap.
use crate::gl::*;
use glam::Vec3;
use glow::HasContext;
use std::collections::VecDeque;

/// Sekawanan pelita di dalam sebuah kotak.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pelita {
    pub pusat: Vec3,
    pub kotak: Vec3,
    /// 0 tidak ada .. 1 semuanya menyala.
    pub kuat: f32,
    /// Pelita biru yang terbang sendirian, dan terangnya.
    pub raka: Option<(Vec3, f32)>,
}

const SIMPUL: usize = 80;
/// Jarak waktu antar simpul pita.
const SELA: f32 = 1.0 / 30.0;
/// Potongan lengkung per simpul.
const HALUS: usize = 3;

#[derive(Clone, Copy)]
struct Simpul {
    pos: Vec3,
    lahir: f32,
    panjang: f32,
}

/// Jejak satu ujung sayap di udara.
#[derive(Default)]
struct Jejak {
    simpul: VecDeque<Simpul>,
}

impl Jejak {
    fn catat(&mut self, pos: Vec3, waktu: f32, umur: f32) {
        if let Some(&s) = self.simpul.front() {
            let jarak = s.pos.distance(pos);
            // naga berpindah mendadak: jangan tarik pita melintasi pulau
            if jarak > 30.0 {
                self.simpul.clear();
            } else if waktu - s.lahir < SELA {
                // simpul terdepan selalu menempel di ujung sayap
                if self.simpul.len() > 1 {
                    let asal = self.simpul[1];
                    self.simpul[0] = Simpul { pos, lahir: s.lahir, panjang: asal.panjang + asal.pos.distance(pos) };
                }
                return;
            } else {
                self.simpul.push_front(Simpul { pos, lahir: waktu, panjang: s.panjang + jarak });
            }
        }
        if self.simpul.is_empty() {
            self.simpul.push_front(Simpul { pos, lahir: waktu, panjang: 0.0 });
        }
        while self.simpul.len() > SIMPUL || self.simpul.back().is_some_and(|s| waktu - s.lahir > umur) {
            self.simpul.pop_back();
        }
    }

    /// Dua titik per simpul: letak, lalu panjang, sisi, umur, kuat.
    fn rajut(&self, kam: Vec3, waktu: f32, umur: f32, kuat: f32, hasil: &mut Vec<[f32; 8]>) {
        let n = self.simpul.len();
        if n < 3 {
            return;
        }
        // lengkung Catmull-Rom di antara simpul, supaya kepakan cepat tidak bersudut
        let titik = |j: usize| {
            let s = |i: isize| self.simpul[i.clamp(0, n as isize - 1) as usize];
            let (i, f) = ((j / HALUS) as isize, (j % HALUS) as f32 / HALUS as f32);
            let [a, b, c, d] = [s(i - 1), s(i), s(i + 1), s(i + 2)];
            let pos = b.pos + 0.5 * f * ((c.pos - a.pos) + f * ((2.0 * a.pos - 5.0 * b.pos + 4.0 * c.pos - d.pos) + f * (3.0 * (b.pos - c.pos) + d.pos - a.pos)));
            Simpul { pos, lahir: b.lahir + (c.lahir - b.lahir) * f, panjang: b.panjang + (c.panjang - b.panjang) * f }
        };
        let n = (n - 1) * HALUS + 1;
        for i in 0..n {
            let s = titik(i);
            let arah = titik(i.saturating_sub(1)).pos - titik((i + 1).min(n - 1)).pos;
            let sisi = arah.cross(s.pos - kam).normalize_or_zero();
            let a = ((waktu - s.lahir) / umur).clamp(0.0, 1.0);
            let lebar = 0.10 + 0.75 * a.sqrt();
            let ujung = if i + 1 == n { 1.0 } else { a };
            for k in [-1.0, 1.0] {
                let p = s.pos + sisi * lebar * k;
                let titik = [p.x, p.y, p.z, 1.0, s.panjang, k, ujung, kuat];
                // titik kembar menyambung dua pita dalam satu panggilan gambar
                if i == 0 && k < 0.0 && !hasil.is_empty() {
                    let akhir = hasil[hasil.len() - 1];
                    hasil.extend([akhir, titik]);
                }
                hasil.push(titik);
            }
        }
    }
}

pub struct Cahaya {
    butir: Program,
    pita: Program,
    kosong: glow::VertexArray,
    larik_pita: glow::VertexArray,
    isi: glow::Buffer,
    jejak: [Jejak; 2],
    data: Vec<[f32; 8]>,
}

impl Cahaya {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let butir = Program::baru(gl, "butir cahaya", include_str!("glsl/butir.vert"), include_str!("glsl/butir.frag"))?;
        let pita = Program::baru(gl, "pita sayap", include_str!("glsl/pita.vert"), include_str!("glsl/pita.frag"))?;
        let kosong = larik(gl)?;
        let larik_pita = larik(gl)?;
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, isi, 32, 0, &[(0, 4, glow::FLOAT, 0, Baca::Biasa), (1, 4, glow::FLOAT, 16, Baca::Biasa)]);
        Ok(Self { butir, pita, kosong, larik_pita, isi, jejak: Default::default(), data: vec![] })
    }

    pub fn segarkan(&mut self) {
        self.jejak.iter_mut().for_each(|j| j.simpul.clear());
    }

    pub fn catat(&mut self, ujung: [Vec3; 2], waktu: f32, umur: f32) {
        for (j, p) in self.jejak.iter_mut().zip(ujung) {
            j.catat(p, waktu, umur);
        }
    }

    /// Pencampuran harus sudah diatur untuk warna yang sudah dikalikan alfa.
    pub fn gambar_butir(&self, gl: &Gl, kam: Vec3, p: &Pelita, kunang: f32, banyak: [i32; 2], pendar: bool, hitung: &Hitung) {
        self.butir.pakai(gl);
        self.butir.f4(gl, "uTerang", if pendar { [0.0, 1.0, 0.0, 0.0] } else { [0.42, 1.8, 0.0, 0.0] });
        unsafe { gl.bind_vertex_array(Some(self.kosong)) };
        let raka = p.raka.map_or([0.0; 4], |(r, a)| r.extend(a).to_array());
        self.butir.f4(gl, "uRaka", raka);
        for (pusat, kotak, kuat, jenis, n) in [(p.pusat, p.kotak, p.kuat, 0.0, banyak[0]), (kam, Vec3::new(130.0, 70.0, 130.0), kunang, 1.0, banyak[1])] {
            if kuat > 0.01 {
                self.butir.f4(gl, "uPusat", pusat.extend(kuat).to_array());
                self.butir.f4(gl, "uKotak", kotak.extend(jenis).to_array());
                unsafe { gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, n) };
                hitung.tambah(n as u32 * 2);
            }
        }
    }

    pub fn gambar_pita(&mut self, gl: &Gl, kam: Vec3, waktu: f32, umur: f32, kuat: f32, hitung: &Hitung) {
        self.data.clear();
        if kuat > 0.01 {
            for j in &self.jejak {
                j.rajut(kam, waktu, umur, kuat, &mut self.data);
            }
        }
        if self.data.is_empty() {
            return;
        }
        self.pita.pakai(gl);
        unsafe {
            gl.bind_vertex_array(Some(self.larik_pita));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.isi));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&self.data), glow::STREAM_DRAW);
            gl.draw_arrays(glow::TRIANGLE_STRIP, 0, self.data.len() as i32);
        }
        hitung.tambah(self.data.len() as u32);
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn pita_mengikuti_ujung_dan_berumur_terbatas() {
        let mut j = Jejak::default();
        for i in 0..600 {
            let t = i as f32 / 60.0;
            j.catat(Vec3::new(t * 30.0, (t * 4.0).sin() * 5.0, 0.0), t, 1.5);
        }
        assert!(j.simpul.len() > 30 && j.simpul.len() <= SIMPUL);
        assert!(j.simpul.iter().zip(j.simpul.iter().skip(1)).all(|(a, b)| a.panjang >= b.panjang && a.lahir >= b.lahir));
        let mut d = vec![];
        j.rajut(Vec3::new(0.0, 10.0, 60.0), 10.0, 1.5, 1.0, &mut d);
        let satu = d.len();
        j.rajut(Vec3::new(0.0, 10.0, 60.0), 10.0, 1.5, 1.0, &mut d);
        assert_eq!(d.len(), satu * 2 + 2);
        assert!(d.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn pindah_jauh_memutus_pita() {
        let mut j = Jejak::default();
        for i in 0..60 {
            j.catat(Vec3::X * i as f32 * 0.5, i as f32 / 30.0, 1.5);
        }
        j.catat(Vec3::new(900.0, 0.0, 0.0), 2.1, 1.5);
        assert_eq!(j.simpul.len(), 1);
    }
}
