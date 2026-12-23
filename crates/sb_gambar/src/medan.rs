//! Medan pulau: petak 32×32 sel dalam pohon empat, satu panggilan gambar.
use crate::gl::*;
use crate::tekstur::{BATU, HUTAN, RUMPUT, SAWAH, TANAH};
use glam::{Mat4, Vec3, Vec4, Vec4Swizzles};
use glow::HasContext;
use sb_dunia::{N, PARUH, Pulau, SEL};

/// Sel per sisi petak.
const P: usize = 32;
const TINGKAT: usize = 6;
/// Jarak petak paling rinci. Tiap tingkat di atasnya dua kali lebih jauh.
const JANGKAU: f32 = 430.0;

/// Petak pohon empat: sudut dalam sel dan tingkatnya.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Petak {
    pub i: u16,
    pub j: u16,
    pub tingkat: u16,
}

/// Tinggi terendah dan tertinggi tiap petak di tiap tingkat.
pub struct Rentang(Vec<Vec<(f32, f32)>>);

impl Rentang {
    pub fn baru(tinggi: &[f32]) -> Self {
        let n0 = N / P;
        let mut lapis = vec![
            (0..n0 * n0)
                .map(|k| {
                    let (a, b) = (k % n0 * P, k / n0 * P);
                    let mut r = (f32::MAX, f32::MIN);
                    for j in b..=b + P {
                        for h in &tinggi[j * (N + 1) + a..=j * (N + 1) + a + P] {
                            r = (r.0.min(*h), r.1.max(*h));
                        }
                    }
                    r
                })
                .collect::<Vec<_>>(),
        ];
        while lapis.len() < TINGKAT {
            let l = &lapis[lapis.len() - 1];
            let n = (N / P) >> (lapis.len() - 1);
            let m = n / 2;
            let baru = (0..m * m)
                .map(|k| {
                    let (a, b) = (k % m * 2, k / m * 2);
                    [l[b * n + a], l[b * n + a + 1], l[(b + 1) * n + a], l[(b + 1) * n + a + 1]]
                        .into_iter()
                        .fold((f32::MAX, f32::MIN), |r, q| (r.0.min(q.0), r.1.max(q.1)))
                })
                .collect();
            lapis.push(baru);
        }
        Self(lapis)
    }
}

/// Enam bidang pandang dari matriks dunia-ke-layar.
pub fn bidang(vp: &Mat4) -> [Vec4; 6] {
    let r = [vp.row(0), vp.row(1), vp.row(2), vp.row(3)];
    [r[3] + r[0], r[3] - r[0], r[3] + r[1], r[3] - r[1], r[3] + r[2], r[3] - r[2]]
}

pub fn terlihat(b: &[Vec4; 6], bawah: Vec3, atas: Vec3) -> bool {
    b.iter().all(|p| {
        let q = Vec3::select(p.xyz().cmpge(Vec3::ZERO), atas, bawah);
        p.xyz().dot(q) + p.w >= 0.0
    })
}

/// Pilih petak yang perlu digambar. Tanpa `lihat`, seluruh peta dikembalikan.
pub fn pilih_petak(rentang: &Rentang, kam: Vec3, lihat: Option<&[Vec4; 6]>, hasil: &mut Vec<Petak>) {
    hasil.clear();
    fn turun(r: &Rentang, kam: Vec3, lihat: Option<&[Vec4; 6]>, t: usize, a: usize, b: usize, hasil: &mut Vec<Petak>) {
        let sisi = (P << t) as f32 * SEL;
        let n = (N / P) >> t;
        let (bawah, atas) = r.0[t][b * n + a];
        let lo = Vec3::new(a as f32 * sisi - PARUH, bawah, b as f32 * sisi - PARUH);
        let hi = Vec3::new(lo.x + sisi, atas, lo.z + sisi);
        if let Some(l) = lihat {
            // dasar laut tertutup air yang tidak tembus pandang
            if atas < -1.5 || !terlihat(l, lo, hi) {
                return;
            }
        }
        let d = (kam.clamp(lo, hi) - kam).length();
        if t > 0 && d < JANGKAU * (1 << (t - 1)) as f32 {
            for q in 0..4 {
                turun(r, kam, lihat, t - 1, a * 2 + q % 2, b * 2 + q / 2, hasil);
            }
        } else {
            hasil.push(Petak { i: (a * (P << t)) as u16, j: (b * (P << t)) as u16, tingkat: t as u16 });
        }
    }
    turun(rentang, kam, lihat, TINGKAT - 1, 0, 0, hasil);
    hasil.sort_by_key(|p| p.tingkat);
}

pub struct MedanGpu {
    prog: Program,
    vao: glow::VertexArray,
    isi: glow::Buffer,
    indeks: i32,
    petak: Vec<Petak>,
    data: Vec<[u16; 4]>,
    pulau: Option<(Rentang, [glow::Texture; 4])>,
}

fn program(gl: &Gl, pulau: u8) -> Result<Program, String> {
    let fs = format!(
        "#define PULAU {pulau}\n#define RUMPUT {RUMPUT}.0\n#define BATU {BATU}.0\n#define TANAH {TANAH}.0\n#define HUTAN {HUTAN}.0\n#define SAWAH {SAWAH}.0\n{}\n{}",
        include_str!("glsl/sinar.glsl"),
        include_str!("glsl/medan.frag")
    );
    Program::baru(gl, "medan", include_str!("glsl/medan.vert"), &fs)
}

impl MedanGpu {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let prog = program(gl, 0)?;
        let titik: Vec<[u8; 4]> = (0..=P).flat_map(|j| (0..=P).map(move |i| [i as u8, j as u8, 0, 0])).collect();
        let mut idx: Vec<u16> = vec![];
        for j in 0..P {
            for i in 0..P {
                let a = (j * (P + 1) + i) as u16;
                let (b, c, d) = (a + 1, a + P as u16 + 1, a + P as u16 + 2);
                // garis potong sama dengan rumus tinggi di sb_dunia
                idx.extend([a, c, b, b, c, d]);
            }
        }
        let vao = larik(gl)?;
        let v = penyangga(gl, glow::ARRAY_BUFFER, bytemuck::cast_slice(&titik), true)?;
        atribut(gl, v, 4, 0, &[(0, 2, glow::UNSIGNED_BYTE, 0, Baca::Biasa)]);
        let isi = penyangga(gl, glow::ARRAY_BUFFER, &[], false)?;
        atribut(gl, isi, 8, 1, &[(1, 4, glow::UNSIGNED_SHORT, 0, Baca::Biasa)]);
        penyangga(gl, glow::ELEMENT_ARRAY_BUFFER, bytemuck::cast_slice(&idx), true)?;
        Ok(Self { prog, vao, isi, indeks: idx.len() as i32, petak: vec![], data: vec![], pulau: None })
    }

    pub fn siapkan(&mut self, gl: &Gl, p: &Pulau) -> Result<(), String> {
        self.prog.ganti(gl, program(gl, p.nomor)?);
        let n1 = N + 1;
        let t = [
            tekstur(gl, Isi { w: n1, h: n1, dalam: glow::R32F, susun: glow::RED, jenis: glow::FLOAT, data: Some(bytemuck::cast_slice(&p.tinggi)) }, Saring::Dekat, false)?,
            tekstur(gl, Isi { w: N, h: N, dalam: glow::RGBA8, susun: glow::RGBA, jenis: glow::UNSIGNED_BYTE, data: Some(&p.normal) }, Saring::Bertingkat, false)?,
            tekstur(gl, Isi { w: N, h: N, dalam: glow::RGBA8, susun: glow::RGBA, jenis: glow::UNSIGNED_BYTE, data: Some(&p.bahan) }, Saring::Bertingkat, false)?,
            tekstur(gl, Isi { w: N, h: N, dalam: glow::RG8, susun: glow::RG, jenis: glow::UNSIGNED_BYTE, data: Some(&p.surya) }, Saring::Halus, false)?,
        ];
        if let Some((_, lama)) = self.pulau.replace((Rentang::baru(&p.tinggi), t)) {
            lama.into_iter().for_each(|t| unsafe { gl.delete_texture(t) });
        }
        Ok(())
    }

    /// Pasang tekstur pulau untuk semua shader di bingkai ini.
    pub fn pasang(&self, gl: &Gl) {
        if let Some((_, t)) = &self.pulau {
            for (s, t) in [TINGGI, NORMAL, BAHAN, SURYA].into_iter().zip(t) {
                pasang(gl, s, *t);
            }
        }
    }

    pub fn gambar(&mut self, gl: &Gl, kam: Vec3, b: &[Vec4; 6], hitung: &Hitung) {
        let Some((rentang, _)) = &self.pulau else { return };
        pilih_petak(rentang, kam, Some(b), &mut self.petak);
        self.data.clear();
        self.data.extend(self.petak.iter().map(|p| [p.i, p.j, 1 << p.tingkat, 0]));
        self.prog.pakai(gl);
        self.prog.f1(gl, "uJangkau", JANGKAU);
        unsafe {
            gl.bind_vertex_array(Some(self.vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(self.isi));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytemuck::cast_slice(&self.data), glow::STREAM_DRAW);
            gl.draw_elements_instanced(glow::TRIANGLES, self.indeks, glow::UNSIGNED_SHORT, 0, self.data.len() as i32);
        }
        hitung.tambah(self.indeks as u32 / 3 * self.data.len() as u32);
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn petak_menutup_seluruh_peta_tanpa_tumpang_tindih() {
        let tinggi: Vec<f32> = (0..(N + 1) * (N + 1)).map(|k| (k % 97) as f32).collect();
        let r = Rentang::baru(&tinggi);
        let mut petak = vec![];
        for kam in [Vec3::new(0.0, 50.0, 0.0), Vec3::new(-1900.0, 300.0, 1500.0), Vec3::new(9000.0, 10.0, 0.0)] {
            pilih_petak(&r, kam, None, &mut petak);
            let mut isi = vec![0u8; (N / P) * (N / P)];
            for p in &petak {
                let s = 1usize << p.tingkat;
                for j in 0..s {
                    for i in 0..s {
                        isi[(p.j as usize / P + j) * (N / P) + p.i as usize / P + i] += 1;
                    }
                }
            }
            assert!(isi.iter().all(|&v| v == 1));
            // petak bertetangga paling jauh berbeda satu tingkat, supaya peralihannya rapat
            for p in &petak {
                for q in &petak {
                    let (a, b) = ((P << p.tingkat) as u16, (P << q.tingkat) as u16);
                    let sentuh = p.i <= q.i + b && q.i <= p.i + a && p.j <= q.j + b && q.j <= p.j + a;
                    assert!(!sentuh || p.tingkat.abs_diff(q.tingkat) <= 1, "{p:?} {q:?}");
                }
            }
        }
    }
}
