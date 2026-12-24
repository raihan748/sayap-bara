//! Musuh kecil: model bertulang dan bertekstur dari Blender, satu panggilan gambar untuk semua yang sejenis.
//! Tiap jenis punya jaring dekat (bertekstur) dan jaring jauh (warna titik); selama belum terunduh, `sosok.rs` memakai jaring cadangannya.
use crate::gl::*;
use crate::model::{Barang, Klip, MAKS_TULANG, Model, Salinan, Tulang};
use crate::naga::kosong;
use crate::pelukis::{Adegan, Mutu};
use crate::sosok::{Pandang, jari_jaring};
use crate::tokoh::{pose, ramu_arah};
use glam::{Mat4, Vec3};
use glow::HasContext;
use sb_kontrak::Gambar;
use sb_kontrak::hitung::halus;
use sb_kontrak::tampil::Sosok;

pub const BANYAK: usize = Sosok::MUSUH;
/// Baris matriks per kiriman: 16 KB, batas terkecil yang dijamin WebGL2.
const BARIS: usize = 1024;
/// Kekuatan rona unsur; corak dari Blender tetap terbaca.
const RONA: f32 = 0.40;
/// Lebar petak ukiran musuh.
const PETAK: i32 = 512;

pub fn nama(s: usize) -> &'static str {
    Sosok::NAMA.get(s).filter(|_| s < BANYAK).copied().unwrap_or("")
}

fn nomor(n: &str) -> Option<usize> {
    Sosok::NAMA.iter().take(BANYAK).position(|x| *x == n)
}

pub fn milik(n: &str) -> bool {
    nomor(n).is_some()
}

/// Porsi jaring dekat pada jarak `d`, dalam satuan jari-jari makhluk.
/// Di pita peralihan keduanya digambar berayak, jadi tidak ada loncatan bentuk.
pub fn porsi_dekat(d: f32, mutu: Mutu) -> f32 {
    let batas = match mutu {
        Mutu::Rendah => 14.0,
        Mutu::Sedang => 21.0,
        Mutu::Tinggi => 26.0,
    };
    1.0 - halus(batas * 0.88, batas, d)
}

/// Rona unsur: arah warnanya saja, bukan gelapnya, kecuali siluet yang memang hampir hitam.
pub fn rona(w: [f32; 4]) -> [f32; 3] {
    let terang = w[0].max(w[1]).max(w[2]).max(1e-3);
    [0, 1, 2].map(|k| (1.0 + (w[k] / terang - 1.0) * RONA) * halus(0.02, 0.16, terang))
}

struct Rangka {
    dekat: Barang,
    jauh: Barang,
    tulang: Vec<Tulang>,
    klip: Vec<Klip>,
    jari: f32,
}

#[derive(Default)]
struct Aset {
    model: Option<Rangka>,
    warna: Option<glow::Texture>,
    arah: Option<Sasaran>,
}

impl Aset {
    fn siap(&self) -> bool {
        self.model.is_some() && self.warna.is_some() && self.arah.is_some()
    }
}

/// Satu kiriman: paling banyak `BARIS` baris tulang untuk satu jenis.
#[derive(Default)]
struct Kiriman {
    jenis: usize,
    tulang: Vec<[f32; 4]>,
    dekat: Vec<Salinan>,
    jauh: Vec<Salinan>,
}

pub struct MusuhGpu {
    prog: Program,
    ubo: glow::Buffer,
    aset: [Aset; BANYAK],
    kirim: Vec<Kiriman>,
    pakai: usize,
    perlu: [bool; BANYAK],
    pose: Vec<[f32; 4]>,
}

impl MusuhGpu {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let vs = format!("#define BARIS {BARIS}\n{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"), include_str!("glsl/musuh.vert"));
        let fs = format!("#define MUSUH\n{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/pudar.glsl"), include_str!("glsl/tokoh.frag"));
        let prog = Program::baru(gl, "musuh", &vs, &fs)?;
        let ubo = unsafe {
            if let Some(i) = gl.get_uniform_block_index(prog.id, "Rangka") {
                gl.uniform_block_binding(prog.id, i, 1);
            }
            let u = gl.create_buffer()?;
            gl.bind_buffer(glow::UNIFORM_BUFFER, Some(u));
            gl.buffer_data_size(glow::UNIFORM_BUFFER, BARIS as i32 * 16, glow::STREAM_DRAW);
            u
        };
        Ok(Self { prog, ubo, aset: Default::default(), kirim: vec![], pakai: 0, perlu: [false; BANYAK], pose: vec![] })
    }

    pub fn pasang(&mut self, gl: &Gl, nama: &str, m: &Model) -> Result<(), String> {
        let i = nomor(nama).ok_or("musuh tidak dikenal")?;
        if m.tulang.is_empty() || m.tulang.len() > MAKS_TULANG || m.klip.iter().any(|k| k.tulang != m.tulang.len()) {
            return Err(format!("musuh {nama}: rangka dan geraknya tidak cocok"));
        }
        let (a, b) = (m.cari(&format!("{nama}_0"))?, m.cari(&format!("{nama}_1"))?);
        self.aset[i].model = Some(Rangka { dekat: Barang::baru(gl, a)?, jauh: Barang::baru(gl, b)?, tulang: m.tulang.clone(), klip: m.klip.clone(), jari: jari_jaring(a) });
        Ok(())
    }

    pub fn pasang_warna(&mut self, gl: &Gl, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.aset[nomor(nama).ok_or("musuh tidak dikenal")?].warna = Some(kosong(gl, unggah, true)?);
        Ok(())
    }

    pub fn pasang_arah(&mut self, gl: &Gl, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.aset[nomor(nama).ok_or("musuh tidak dikenal")?].arah = Some(ramu_arah(gl, PETAK, unggah)?);
        Ok(())
    }

    pub fn siap(&self, s: Sosok) -> bool {
        self.aset.get(s as usize).is_some_and(Aset::siap)
    }

    /// Yang pernah tampil, siap atau belum; halaman mengunduh yang belum ada.
    pub fn perlu(&self) -> impl Iterator<Item = &'static str> + '_ {
        (0..BANYAK).filter(|i| self.perlu[*i]).map(nama)
    }

    /// Pose semua musuh yang terlihat, dikelompokkan per jenis.
    pub fn gerakkan(&mut self, a: &Adegan, mutu: Mutu) {
        self.pakai = 0;
        let pandang = Pandang::baru(a.lihat, a.fov);
        let mut kini: [Option<usize>; BANYAK] = [None; BANYAK];
        for g in a.gambar {
            let Gambar::Sosok { jenis, pos, putaran, skala, fase, luka, warna, nyala, aksi } = *g else { continue };
            let i = jenis as usize;
            if i >= BANYAK {
                continue;
            }
            self.perlu[i] = true;
            let Some(r) = self.aset[i].model.as_ref().filter(|_| self.aset[i].siap()) else { continue };
            if !(skala > 1e-4 && warna[3] > 0.0 && pos.is_finite() && skala.is_finite() && putaran.is_finite() && pandang.kena(pos, skala * r.jari)) {
                continue;
            }
            let banyak = r.tulang.len() * 3;
            let n = match kini[i].filter(|n| self.kirim[*n].tulang.len() + banyak <= BARIS) {
                Some(n) => n,
                None => {
                    if self.pakai == self.kirim.len() {
                        self.kirim.push(Kiriman::default());
                    }
                    let k = &mut self.kirim[self.pakai];
                    (k.jenis, self.pakai) = (i, self.pakai + 1);
                    k.tulang.clear();
                    k.dekat.clear();
                    k.jauh.clear();
                    *kini[i].insert(self.pakai - 1)
                }
            };
            let dunia = Mat4::from_scale_rotation_translation(Vec3::splat(skala), putaran.normalize(), pos);
            pose(&r.tulang, &r.klip, fase, aksi, dunia, &mut self.pose);
            let k = &mut self.kirim[n];
            let awal = k.tulang.len() as f32;
            k.tulang.extend_from_slice(&self.pose);
            let [x, y, z] = rona(warna);
            let salin = |alfa: f32| [x, y, z, alfa, awal, nyala.clamp(0.0, 1.0), luka.clamp(0.0, 1.0), skala];
            // yang sedang memudar tidak ikut peralihan, supaya ayakannya tidak bertumpuk
            let f = porsi_dekat(pos.distance(a.kam) / skala, mutu);
            let f = if warna[3] < 1.0 { f.round() } else { f };
            if f > 0.0 {
                k.dekat.push(salin(if f < 1.0 { f } else { warna[3] }));
            }
            if f < 1.0 {
                k.jauh.push(salin(if f > 0.0 { -f } else { warna[3] }));
            }
        }
    }

    pub fn gambar(&self, gl: &Gl, hitung: &Hitung) {
        if self.pakai == 0 {
            return;
        }
        self.prog.pakai(gl);
        unsafe { gl.bind_buffer_base(glow::UNIFORM_BUFFER, 1, Some(self.ubo)) };
        for k in &self.kirim[..self.pakai] {
            let Aset { model: Some(r), warna: Some(warna), arah: Some(arah) } = &self.aset[k.jenis] else { continue };
            unsafe {
                gl.bind_buffer(glow::UNIFORM_BUFFER, Some(self.ubo));
                gl.buffer_data_size(glow::UNIFORM_BUFFER, BARIS as i32 * 16, glow::STREAM_DRAW);
                gl.buffer_sub_data_u8_slice(glow::UNIFORM_BUFFER, 0, bytemuck::cast_slice(&k.tulang));
            }
            crate::gl::pasang(gl, A, *warna);
            crate::gl::pasang(gl, A + 1, arah.tek);
            r.dekat.gambar(gl, &self.prog, &k.dekat, hitung);
            r.jauh.gambar(gl, &self.prog, &k.jauh, hitung);
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn peralihan_jaring_mulus_dan_rona_tidak_menggelapkan() {
        for m in [Mutu::Rendah, Mutu::Sedang, Mutu::Tinggi] {
            assert_eq!((porsi_dekat(3.0, m), porsi_dekat(60.0, m)), (1.0, 0.0));
            let p: Vec<f32> = (0..400).map(|i| porsi_dekat(i as f32 * 0.1, m)).collect();
            assert!(p.windows(2).all(|w| w[1] <= w[0] && w[0] - w[1] < 0.12));
        }
        // rona badan musuh paling gelap di permainan tetap membuat teksturnya terlihat
        let r = rona([0.16, 0.13, 0.30, 1.0]);
        assert!(r.iter().all(|x| (0.55..=1.0).contains(x)), "{r:?}");
        // lakon wayang tetap siluet
        assert!(rona([0.03, 0.015, 0.02, 1.0]).iter().all(|x| *x < 0.05));
        assert!(milik("bayang") && milik("kawanan") && !milik("akarmurka") && !milik("sitopeng") && nama(14).is_empty());
    }
}
