//! Desa: rumah dan benda adat dari Blender, satu panggilan gambar per jenis dan tingkat rincian.
use crate::corak::corak;
use crate::gl::*;
use crate::medan::terlihat;
use crate::model::{Barang, Model, Salinan};
use crate::pelukis::Mutu;
use crate::tekstur::{JERAMI, KAYU, SISIK, TENUN, UKIRAN};
use glam::{Vec3, Vec4};
use sb_dunia::{JenisRumah, Rumah};
use sb_kontrak::Gambar;
use sb_kontrak::hitung::halus;
use sb_kontrak::tampil::Papan;

pub struct Desa {
    prog: Program,
    /// Dua tingkat rincian per jenis; kosong sampai berkas modelnya tiba.
    barang: Vec<Option<Barang>>,
    rumah: Vec<Rumah>,
    kumpul: Vec<Vec<Salinan>>,
    lapis: [f32; 4],
}

impl Desa {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let vs = format!("#define TENUN {TENUN}.0\n{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"), include_str!("glsl/rumah.vert"));
        let fs = format!("#define SISIK {SISIK}.0\n#define KAYU {KAYU}.0\n#define JERAMI {JERAMI}.0\n#define UKIRAN {UKIRAN}.0\n#define TENUN {TENUN}.0\n{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/pudar.glsl"), include_str!("glsl/rumah.frag"));
        Ok(Self { prog: Program::baru(gl, "rumah", &vs, &fs)?, barang: (0..JenisRumah::JUMLAH * 2).map(|_| None).collect(), rumah: vec![], kumpul: vec![vec![]; JenisRumah::JUMLAH * 2], lapis: [0.0; 4] })
    }

    /// Berkas `rumah` dan `adat` masing-masing mengisi jenis yang ada di dalamnya.
    pub fn pasang(&mut self, gl: &Gl, m: &Model) -> Result<(), String> {
        for (i, j) in JenisRumah::SEMUA.into_iter().enumerate() {
            for k in 0..2 {
                if let Ok(q) = m.cari(&format!("{}_{k}", j.nama())) {
                    self.barang[i * 2 + k] = Some(Barang::baru(gl, q)?);
                }
            }
        }
        Ok(())
    }

    pub fn bangun(&mut self, rumah: &[Rumah], pulau: u8) {
        self.rumah = rumah.to_vec();
        self.lapis = corak(pulau).lapis;
    }

    /// Asap dapur yang merembes dari atap, hanya di sekitar kamera.
    pub fn asap(&self, kam: Vec3, waktu: f32, keluar: &mut Vec<Gambar>) {
        use JenisRumah::{Bolon, Bugis, Gadang, Honai, Hunila, Limasan};
        let dapur = self.rumah.iter().enumerate().filter(|(i, r)| match r.jenis {
            Hunila | Gadang => true,
            Honai | Bolon => i % 2 == 0,
            Bugis | Limasan => i % 4 == 0,
            _ => false,
        });
        for (i, r) in dapur.filter(|(_, r)| Vec3::new(r.x, r.y, r.z).distance_squared(kam) < 520.0 * 520.0).take(18) {
            let atap = r.y + r.jenis.ukuran()[2] * r.skala * 0.82;
            for k in 0..6 {
                let u = (waktu * 0.075 + k as f32 / 6.0 + i as f32 * 0.37).fract();
                let ayun = (waktu * 0.5 + i as f32 + u * 5.0).sin() * 2.4 * u;
                keluar.push(Gambar::Papan {
                    jenis: Papan::Asap,
                    pos: Vec3::new(r.x + u * u * 16.0 + ayun, atap + u * 30.0, r.z - u * 5.0 + ayun * 0.4),
                    jari: 1.6 + 7.0 * u,
                    putar: i as f32 * 1.3 + k as f32 + u * 1.5,
                    warna: [0.80, 0.80, 0.84, 0.34 * halus(0.0, 0.12, u) * (1.0 - u)],
                    nyala: 0.0,
                });
            }
        }
    }

    pub fn gambar(&mut self, gl: &Gl, kam: Vec3, bidang: &[Vec4; 6], mutu: Mutu, hitung: &Hitung) {
        self.kumpul.iter_mut().for_each(Vec::clear);
        let batas = match mutu {
            Mutu::Rendah => 90.0,
            Mutu::Sedang => 190.0,
            Mutu::Tinggi => 320.0,
        };
        for r in &self.rumah {
            let [a, b, t] = r.jenis.ukuran();
            let (p, s) = (Vec3::new(r.x, r.y, r.z), a.max(b) * 1.5 * r.skala);
            if !terlihat(bidang, p - Vec3::new(s, 2.0, s), p + Vec3::new(s, t * r.skala, s)) {
                continue;
            }
            let (sin, cos) = r.hadap.sin_cos();
            // benda besar tetap rinci lebih jauh, benda kecil lebih cepat disederhanakan
            let batas = batas * (a.max(b).max(t * 0.6) * r.skala / 9.0).clamp(0.45, 2.2);
            let k = halus(batas * 1.06, batas * 0.94, p.distance(kam));
            let i = r.jenis as usize * 2;
            if k > 0.0 {
                self.kumpul[i].push([r.x, r.y, r.z, r.skala, cos, sin, r.rona, k]);
            }
            if k < 1.0 {
                self.kumpul[i + 1].push([r.x, r.y, r.z, r.skala, cos, sin, r.rona, if k > 0.0 { -k } else { 1.0 }]);
            }
        }
        self.prog.pakai(gl);
        self.prog.f4(gl, "uLapis", self.lapis);
        for (i, (s, barang)) in self.kumpul.iter().zip(&self.barang).enumerate() {
            let (false, Some(q)) = (s.is_empty(), barang) else { continue };
            let j = JenisRumah::SEMUA[i / 2];
            let [a, b, _] = j.ukuran();
            let goyang = if j == JenisRumah::Pinisi { 1.0 } else { 0.0 };
            // benda pipih tidak membayangi dirinya sendiri sejauh lebarnya
            self.prog.f4(gl, "uTajuk", [if b < 2.5 { b } else { a.max(b) }, goyang, 0.0, 0.0]);
            q.gambar(gl, &self.prog, s, hitung);
        }
    }
}
