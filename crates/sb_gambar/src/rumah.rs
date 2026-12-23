//! Desa: rumah-rumah dari Blender, satu panggilan gambar per jenis dan tingkat rincian.
use crate::gl::*;
use crate::medan::terlihat;
use crate::model::{Barang, Model, Salinan};
use crate::pelukis::Mutu;
use crate::tekstur::{JERAMI, KAYU, SISIK};
use glam::{Vec3, Vec4};
use sb_dunia::{JenisRumah, Rumah};
use sb_kontrak::hitung::halus;

const NAMA: [&str; JenisRumah::JUMLAH] = ["joglo", "limasan", "lumbung", "pendopo", "gapura"];

pub struct Desa {
    prog: Program,
    barang: Vec<Barang>,
    rumah: Vec<Rumah>,
    kumpul: Vec<Vec<Salinan>>,
}

impl Desa {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let vs = format!("{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"), include_str!("glsl/rumah.vert"));
        let fs = format!("#define SISIK {SISIK}.0\n#define KAYU {KAYU}.0\n#define JERAMI {JERAMI}.0\n{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/pudar.glsl"), include_str!("glsl/rumah.frag"));
        Ok(Self { prog: Program::baru(gl, "rumah", &vs, &fs)?, barang: vec![], rumah: vec![], kumpul: vec![vec![]; NAMA.len() * 2] })
    }

    pub fn pasang(&mut self, gl: &Gl, m: &Model) -> Result<(), String> {
        self.barang.clear();
        for nama in NAMA {
            for k in 0..2 {
                self.barang.push(Barang::baru(gl, m.cari(&format!("{nama}_{k}"))?)?);
            }
        }
        Ok(())
    }

    pub fn bangun(&mut self, rumah: &[Rumah]) {
        self.rumah = rumah.to_vec();
    }

    pub fn gambar(&mut self, gl: &Gl, kam: Vec3, bidang: &[Vec4; 6], mutu: Mutu, hitung: &Hitung) {
        if self.barang.is_empty() {
            return;
        }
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
        for (i, s) in self.kumpul.iter().enumerate() {
            let [a, b, _] = JenisRumah::SEMUA[i / 2].ukuran();
            self.prog.f4(gl, "uTajuk", [a.max(b), 0.0, 0.0, 0.0]);
            self.barang[i].gambar(gl, &self.prog, s, hitung);
        }
    }
}
