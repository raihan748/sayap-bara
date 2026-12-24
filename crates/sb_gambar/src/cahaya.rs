//! Cahaya yang melayang: pelita terbang, kunang-kunang, dan pita batik di ujung sayap.
use crate::gl::*;
use crate::model::Jaring;
use crate::sosok::Pandang;
use glam::{Vec3, Vec4};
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

fn acak(n: f32) -> f32 {
    let x = (f64::from(n) * 12.9898 + 4.1414).sin() * 43758.5453;
    (x - x.floor()) as f32
}

fn mulus(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Pelita {
    /// Pelita yang tampak: letak dan jari, lalu kuat, biru, angka acaknya, dan kerlip apinya.
    /// Tempatnya dihitung dari nomor dan waktu, lalu dibungkus di dalam kotak. `piksel`: satu per tinggi layar.
    pub fn susun(&self, banyak: usize, kam: Vec3, waktu: f32, piksel: f32, pandang: &Pandang, hasil: &mut Vec<[f32; 8]>) {
        hasil.clear();
        let t = waktu;
        for i in 0..if self.kuat > 0.01 { banyak } else { 0 } {
            let id = i as f32;
            let g = acak(id + 251.1);
            let hanyut = Vec3::new(t * 1.7 + (t * 0.21 + g * 40.0).sin() * 5.0, t * (1.1 + g * 1.3), t * 0.6 + (t * 0.17 + g * 70.0).cos() * 5.0);
            let q = (Vec3::new(acak(id + 1.0), acak(id + 71.3), acak(id + 163.7)) + (hanyut - self.pusat) / self.kotak).map(|v| v - v.floor()) - 0.5;
            let tepi = q.abs().to_array().into_iter().map(|v| mulus(0.5, 0.38, v)).product::<f32>();
            // yang pertama bisa menjadi pelita biru milik Raka
            let raka = self.raka.filter(|_| i == 0);
            let (pos, kuat) = raka.unwrap_or((self.pusat + q * self.kotak, mulus(g * 0.8, g * 0.8 + 0.2, self.kuat) * tepi));
            let d = pos.distance(kam);
            let r = 1.5 + acak(id + 9.0);
            // yang sangat jauh tetap paling kecil beberapa piksel supaya tidak berkedip
            let kecil = d * piksel * 2.2;
            let kuat = kuat * mulus(9.0, 26.0, d) * (1.0 + ((r / kecil.max(1e-6)).min(1.0) - 1.0) * 0.65);
            let r = r.max(kecil);
            if kuat < 0.004 || !pandang.kena(pos, r * 4.0) {
                continue;
            }
            let kerlip = 0.72 + 0.28 * (t * (5.0 + g * 4.0) + g * 80.0).sin() * (t * 2.3 + g * 30.0).sin();
            hasil.push([pos.x, pos.y, pos.z, r, kuat, if raka.is_some() { 1.0 } else { 0.0 }, g, kerlip]);
        }
    }
}

/// Jaring kertas pelita dari `benda.sbm`.
struct Kertas {
    larik: glow::VertexArray,
    indeks: i32,
    kecil: [f32; 4],
    besar: [f32; 4],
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

/// Atribut salinan pelita: letak dan jari, lalu kuat, biru, acak, kerlip.
const LETAK: [Atribut; 2] = [(4, 4, glow::FLOAT, 0, Baca::Biasa), (5, 4, glow::FLOAT, 16, Baca::Biasa)];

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
    pelita: Program,
    pita: Program,
    kosong: glow::VertexArray,
    /// Letak tiap pelita, dipakai kertas dan pendarnya.
    letak: glow::Buffer,
    larik_pendar: glow::VertexArray,
    kertas: Option<Kertas>,
    tampak: Vec<[f32; 8]>,
    larik_pita: glow::VertexArray,
    isi: glow::Buffer,
    jejak: [Jejak; 2],
    data: Vec<[f32; 8]>,
}

impl Cahaya {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let butir = Program::baru(gl, "butir cahaya", include_str!("glsl/butir.vert"), include_str!("glsl/butir.frag"))?;
        let pelita = Program::baru(gl, "pelita terbang", include_str!("glsl/pelita.vert"), include_str!("glsl/pelita.frag"))?;
        let pita = Program::baru(gl, "pita sayap", include_str!("glsl/pita.vert"), include_str!("glsl/pita.frag"))?;
        let kosong = larik(gl)?;
        let larik_pendar = larik(gl)?;
        let letak = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, letak, 32, 1, &LETAK);
        let larik_pita = larik(gl)?;
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, isi, 32, 0, &[(0, 4, glow::FLOAT, 0, Baca::Biasa), (1, 4, glow::FLOAT, 16, Baca::Biasa)]);
        Ok(Self { butir, pelita, pita, kosong, letak, larik_pendar, kertas: None, tampak: vec![], larik_pita, isi, jejak: Default::default(), data: vec![] })
    }

    /// Pasang jaring `pelita` dari `benda.sbm`.
    pub fn pasang(&mut self, gl: &Gl, j: &Jaring) -> Result<(), String> {
        let vao = larik(gl)?;
        let (v, n) = (penyangga(gl, glow::ARRAY_BUFFER, &j.titik, true)?, j.banyak as i32);
        atribut(gl, v, 8, 0, &[(0, 4, glow::UNSIGNED_SHORT, 0, Baca::Biasa)]);
        atribut(gl, v, 4, 0, &[(1, 4, glow::BYTE, n * 8, Baca::Norma), (2, 4, glow::UNSIGNED_BYTE, n * 12, Baca::Norma)]);
        atribut(gl, self.letak, 32, 1, &LETAK);
        penyangga(gl, glow::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&j.indeks), true)?;
        let penuh = |v: [f32; 3]| Vec3::from_array(v).extend(0.0).to_array();
        self.kertas = Some(Kertas { larik: vao, indeks: j.indeks.len() as i32, kecil: penuh(j.kecil), besar: penuh(j.besar) });
        Ok(())
    }

    pub fn segarkan(&mut self) {
        self.jejak.iter_mut().for_each(|j| j.simpul.clear());
    }

    pub fn catat(&mut self, ujung: [Vec3; 2], waktu: f32, umur: f32) {
        for (j, p) in self.jejak.iter_mut().zip(ujung) {
            j.catat(p, waktu, umur);
        }
    }

    /// Pencampuran harus sudah diatur untuk warna yang sudah dikalikan alfa, dengan kedalaman tidak ditulis dan semua sisi digambar.
    #[allow(clippy::too_many_arguments)]
    pub fn gambar_butir(&mut self, gl: &Gl, kam: Vec4, piksel: f32, pandang: &Pandang, p: &Pelita, kunang: f32, banyak: [i32; 2], pendar: bool, hitung: &Hitung) {
        let (mata, waktu) = (kam.truncate(), kam.w);
        p.susun(banyak[0] as usize, mata, waktu, piksel, pandang, &mut self.tampak);
        let terang = if pendar { [0.0, 1.0, 0.0, 0.0] } else { [0.42, 1.8, 0.0, 0.0] };
        let n = self.tampak.len() as i32;
        if let (true, Some(k)) = (n > 0, &self.kertas) {
            self.pelita.pakai(gl);
            self.pelita.f4(gl, "uTerang", terang);
            self.pelita.f4(gl, "uKecil", k.kecil);
            self.pelita.f4(gl, "uBesar", k.besar);
            unsafe {
                gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.letak));
                gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&self.tampak), glow::STREAM_DRAW);
                gl.bind_vertex_array(Some(k.larik));
                gl.depth_mask(true);
                gl.enable(glow::CULL_FACE);
                gl.draw_elements_instanced(glow::TRIANGLES, k.indeks, glow::UNSIGNED_SHORT, 0, n);
                gl.depth_mask(false);
                gl.disable(glow::CULL_FACE);
            }
            hitung.tambah(k.indeks as u32 / 3 * n as u32);
        }
        self.butir.pakai(gl);
        self.butir.f4(gl, "uTerang", terang);
        if n > 0 && self.kertas.is_some() {
            self.butir.f4(gl, "uKotak", [0.0; 4]);
            unsafe {
                gl.bind_vertex_array(Some(self.larik_pendar));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, n);
            }
            hitung.tambah(n as u32 * 2);
        }
        if kunang > 0.01 {
            self.butir.f4(gl, "uPusat", mata.extend(kunang).to_array());
            self.butir.f4(gl, "uKotak", [130.0, 70.0, 130.0, 1.0]);
            unsafe {
                gl.bind_vertex_array(Some(self.kosong));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, banyak[1]);
            }
            hitung.tambah(banyak[1] as u32 * 2);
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
    fn pelita_mengisi_kotaknya_dan_memudar_di_tepi() {
        let p = Pelita { pusat: Vec3::new(500.0, 120.0, -900.0), kotak: Vec3::new(640.0, 236.0, 640.0), kuat: 1.0, raka: Some((Vec3::new(500.0, 150.0, -960.0), 0.8)) };
        let kam = Vec3::new(500.0, 120.0, -880.0);
        let (luas, sempit) = (Pandang::baru(glam::Mat4::from_translation(Vec3::new(0.0, 0.0, -1e4)), 3.0), Pandang::baru(glam::camera::rh::view::look_at_mat4(kam, kam - Vec3::Z, Vec3::Y), 1.0));
        let (mut lalu, mut d) = (vec![], vec![]);
        for i in 0..600 {
            p.susun(320, kam, 900.0 + i as f32 / 60.0, 1.0 / 720.0, &luas, &mut d);
            assert!((150..=320).contains(&d.len()), "{}", d.len());
            assert_eq!(d[0][5], 1.0, "pelita biru selalu yang pertama");
            assert!(d.iter().skip(1).all(|v| v.iter().all(|x| x.is_finite()) && (Vec3::new(v[0], v[1], v[2]) - p.pusat).abs().cmple(p.kotak * 0.5 + 0.01).all() && v[5] == 0.0));
            // yang berpindah dari satu sisi kotak ke sisi lain harus sudah padam lebih dulu
            for v in &d {
                let asal = lalu.iter().find(|l: &&[f32; 8]| l[6] == v[6]);
                assert!(asal.map_or(v[4] < 0.05 || i == 0, |l| (l[4] - v[4]).abs() < 0.1), "pelita muncul mendadak pada kuat {}", v[4]);
            }
            std::mem::swap(&mut lalu, &mut d);
        }
        p.susun(320, kam, 900.0, 1.0 / 720.0, &sempit, &mut d);
        assert!(d.len() < lalu.len() && !d.is_empty(), "yang di belakang kamera tidak ikut digambar");
        Pelita { kuat: 0.0, ..p }.susun(320, kam, 900.0, 1.0 / 720.0, &luas, &mut d);
        assert!(d.is_empty());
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
