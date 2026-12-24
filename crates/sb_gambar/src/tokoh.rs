//! Bos dan tokoh cerita: model bertulang, bertekstur, dengan rekaman gerak dari Blender.
use crate::gl::*;
use crate::langit::SEGITIGA;
use crate::model::{Barang, Klip, MAKS_TULANG, Model, Tulang};
use crate::naga::{Naga, Tunggangan, kosong};
use crate::pelukis::Adegan;
use crate::sosok::Pandang;
use glam::{Mat4, Quat, Vec3};
use glow::HasContext;
use sb_kontrak::Gambar;
use sb_kontrak::hitung::redam;
use sb_kontrak::tampil::Sosok;

const BANYAK: usize = 9;
const PENUNGGANG: usize = 6;
const GERHANA: usize = 7;
const SITOPENG: usize = 8;
/// Satuan pahatan penunggang dalam meter naga.
const BESAR: f32 = 2.2;
pub const NAMA: [&str; BANYAK] = ["akarmurka", "watumurka", "penelankapal", "kidungbeku", "wulan", "raka", "penunggang", "gerhana", "sitopeng"];
/// Kaki bos darat diangkat supaya menapak pada jarak yang dipakai simulasi (0,8 jari-jari).
const ANGKAT: [f32; BANYAK] = [0.18, 0.30, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
/// Lentera di tangan atau remang di depan tokoh: letak di model dan kuatnya.
const LAMPU: [[f32; 4]; BANYAK] = [[0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], [-0.25, 0.85, 0.75, 0.75], [0.19, 0.70, 0.24, 0.95], [0.0, 0.30, 0.22, 0.30], [0.0, -0.42, 0.95, 0.45], [0.0, 0.52, 0.72, 0.10]];
/// Kekuatan rona dari permainan; tokoh manusia tidak diwarnai ulang.
const RONA: f32 = 0.45;

fn nomor(nama: &str) -> Result<usize, String> {
    NAMA.iter().position(|n| *n == nama).ok_or_else(|| format!("tokoh {nama} tidak dikenal"))
}

/// Tempat tokoh di `NAMA`; penunggang menyela di antara Raka dan Sang Gerhana karena ia bukan sosok lepas.
fn letak(s: Sosok) -> Option<usize> {
    match s {
        Sosok::Gerhana => Some(GERHANA),
        Sosok::SiTopeng => Some(SITOPENG),
        _ => s.bertulang(),
    }
}

fn manusia(i: usize) -> bool {
    (4..=PENUNGGANG).contains(&i)
}

pub fn milik(nama: &str) -> bool {
    NAMA.contains(&nama)
}

/// Letak dan putaran tulang pada satu saat, sudah menjadi tiga baris matriks per tulang.
/// `aksi`: nomor rekaman (0 tanpa aksi) dan porsinya 0..1, ditumpuk di atas gerak diam.
pub fn pose(tulang: &[Tulang], klip: &[Klip], fase: f32, aksi: [f32; 2], dunia: Mat4, keluar: &mut Vec<[f32; 4]>) {
    pose_dengan(tulang, klip, fase, aksi, dunia, |_| Quat::IDENTITY, keluar);
}

/// Sama, dengan putaran tambahan per tulang yang diterapkan lebih dulu daripada rekamannya.
fn pose_dengan(tulang: &[Tulang], klip: &[Klip], fase: f32, aksi: [f32; 2], dunia: Mat4, tambah: impl Fn(usize) -> Quat, keluar: &mut Vec<[f32; 4]>) {
    let diam = klip.first().map(|k| (k, (fase.max(0.0) % k.lama().max(0.01)) * k.fps));
    let laku = (aksi[0] >= 0.5).then(|| klip.get(aksi[0].round() as usize)).flatten().map(|k| (k, aksi[1].clamp(0.0, 1.0) * k.lama() * k.fps));
    let mut m: Vec<Mat4> = Vec::with_capacity(tulang.len());
    keluar.clear();
    for (i, t) in tulang.iter().enumerate() {
        let q = |x: Option<(&Klip, f32)>| x.map_or(Quat::IDENTITY, |(k, f)| k.putaran(i, f));
        let putar = tambah(i) * q(diam) * q(laku);
        let (induk, mut pos) = match t.induk.and_then(|j| m.get(j).zip(tulang.get(j))) {
            Some((a, b)) => (*a, t.pos - b.pos),
            None => (dunia, t.pos),
        };
        if i == 0 {
            pos += diam.map_or(Vec3::ZERO, |(k, f)| k.geseran(f)) + laku.map_or(Vec3::ZERO, |(k, f)| k.geseran(f));
        }
        let a = induk * Mat4::from_rotation_translation(putar, pos);
        let kulit = a * Mat4::from_translation(-t.pos);
        keluar.extend([kulit.row(0).to_array(), kulit.row(1).to_array(), kulit.row(2).to_array()]);
        m.push(a);
    }
}

#[derive(Default)]
struct Aset {
    model: Option<(Barang, Vec<Tulang>, Vec<Klip>)>,
    warna: Option<glow::Texture>,
    arah: Option<Sasaran>,
}

impl Aset {
    fn siap(&self) -> bool {
        self.model.is_some() && self.warna.is_some() && self.arah.is_some()
    }
}

struct Tampil {
    i: usize,
    pos: Vec3,
    skala: f32,
    rona: [f32; 4],
    keadaan: [f32; 4],
    lampu: [f32; 4],
    tulang: Vec<[f32; 4]>,
}

pub struct TokohGpu {
    prog: Program,
    gelap: Program,
    aset: [Aset; BANYAK],
    ada: Vec<Tampil>,
    /// Yang pernah hendak digambar, siap atau belum; halaman mengunduh yang belum ada.
    perlu: [bool; BANYAK],
    aba: Aba,
}

/// Aba-aba penunggang: menunjuk saat naganya menyembur, mengepal ke langit saat pamungkasnya penuh.
#[derive(Default)]
struct Aba {
    tunjuk: f32,
    sorak: f32,
    daya: Option<f32>,
}

impl Aba {
    fn langkah(&mut self, dt: f32, rahang: f32, daya: f32) -> [f32; 2] {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        self.tunjuk = redam(self.tunjuk, ((rahang - 0.25) * 2.0).clamp(0.0, 1.0), 7.0, dt);
        if self.daya.is_some_and(|d| d < 0.97) && daya >= 0.97 {
            self.sorak = 1.0;
        }
        self.daya = Some(daya);
        self.sorak = (self.sorak - dt / 2.2).max(0.0);
        if self.sorak > 0.0 && self.tunjuk < 0.3 { [2.0, 1.0 - self.sorak] } else { [1.0, 0.3 * self.tunjuk] }
    }
}

const SATU: [[f32; 8]; 1] = [[0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.5, 1.0]];

/// Empat petak abu-abu dalam satu gambar menjadi empat kanal satu tekstur selebar `petak`.
pub(crate) fn ramu_arah(gl: &Gl, petak: i32, unggah: impl FnOnce() -> Result<(), String>) -> Result<Sasaran, String> {
    let asal = kosong(gl, unggah, false)?;
    let s = Sasaran::baru(gl, petak, petak, Saring::Bertingkat)?;
    let prog = Program::baru(gl, "petak kulit", SEGITIGA, include_str!("glsl/petak.frag"))?;
    unsafe {
        let v = larik(gl)?;
        s.pakai(gl);
        gl.disable(glow::DEPTH_TEST);
        gl.disable(glow::BLEND);
        prog.pakai(gl);
        crate::gl::pasang(gl, A, asal);
        gl.draw_arrays(glow::TRIANGLES, 0, 3);
        gl.enable(glow::DEPTH_TEST);
        crate::gl::pasang(gl, A, s.tek);
        gl.generate_mipmap(glow::TEXTURE_2D);
        gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAX_LEVEL, 5);
        if gl.supported_extensions().contains("EXT_texture_filter_anisotropic") {
            gl.tex_parameter_f32(glow::TEXTURE_2D, 0x84FE, 4.0);
        }
        gl.delete_vertex_array(v);
        gl.delete_texture(asal);
        gl.delete_program(prog.id);
    }
    Ok(s)
}

impl TokohGpu {
    pub fn baru(gl: &Gl) -> Result<Self, String> {
        let kepala = format!("#define TULANG {}\n{}\n{}", MAKS_TULANG * 3, include_str!("glsl/sinar.glsl"), include_str!("glsl/barang.glsl"));
        let vs = |bayang: u32| format!("#define BAYANG {bayang}\n{kepala}\n{}", include_str!("glsl/naga.vert"));
        let fs = format!("{}\n{}\n{}", include_str!("glsl/sinar.glsl"), include_str!("glsl/pudar.glsl"), include_str!("glsl/tokoh.frag"));
        Ok(Self { prog: Program::baru(gl, "tokoh", &vs(0), &fs)?, gelap: Program::baru(gl, "bayangan tokoh", &vs(1), "void main(){}")?, aset: Default::default(), ada: vec![], perlu: [false; BANYAK], aba: Aba::default() })
    }

    pub fn pasang(&mut self, gl: &Gl, nama: &str, m: &Model) -> Result<(), String> {
        let i = nomor(nama)?;
        if m.tulang.is_empty() || m.klip.iter().any(|k| k.tulang != m.tulang.len()) {
            return Err(format!("tokoh {nama}: rangka dan geraknya tidak cocok"));
        }
        let b = Barang::baru(gl, m.cari(&format!("{nama}_0")).or_else(|_| m.cari(nama))?)?;
        self.aset[i].model = Some((b, m.tulang.clone(), m.klip.clone()));
        Ok(())
    }

    pub fn pasang_warna(&mut self, gl: &Gl, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let i = nomor(nama)?;
        self.aset[i].warna = Some(kosong(gl, unggah, true)?);
        Ok(())
    }

    /// Gambar berisi empat petak abu-abu: miring x, miring y, celah, kasar. Dijadikan satu tekstur.
    pub fn pasang_arah(&mut self, gl: &Gl, nama: &str, unggah: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        let i = nomor(nama)?;
        self.aset[i].arah = Some(ramu_arah(gl, 1024, unggah)?);
        Ok(())
    }

    /// Sosok ini digambar di sini; kalau tidak, pakai jaring cadangan di `sosok.rs`.
    pub fn siap(&self, s: Sosok) -> bool {
        letak(s).and_then(|i| self.aset.get(i)).is_some_and(Aset::siap)
    }

    pub fn perlu(&self) -> impl Iterator<Item = &'static str> + '_ {
        NAMA.iter().zip(self.perlu).filter(|(_, p)| *p).map(|(n, _)| *n)
    }

    /// Catat bahwa sosok ini diperlukan walau belum bisa digambar.
    pub fn minta(&mut self, s: Sosok) {
        if let Some(p) = letak(s).and_then(|i| self.perlu.get_mut(i)) {
            *p = true;
        }
    }

    /// Hitung pose semua tokoh yang terlihat pada bingkai ini.
    pub fn gerakkan(&mut self, a: &Adegan) {
        self.ada.clear();
        let pandang = Pandang::baru(a.lihat, a.fov);
        for g in a.gambar {
            let Gambar::Sosok { jenis, pos, putaran, skala, fase, luka, warna, nyala, aksi } = *g else { continue };
            let Some(i) = letak(jenis) else { continue };
            self.perlu[i] = true;
            let Some((_, tulang, klip)) = self.aset[i].model.as_ref().filter(|_| self.aset[i].siap()) else { continue };
            if !(skala > 1e-4 && warna[3] > 0.0 && pos.is_finite() && skala.is_finite() && putaran.is_finite() && pandang.kena(pos, skala * 2.3)) {
                continue;
            }
            let dunia = Mat4::from_scale_rotation_translation(Vec3::splat(skala), putaran.normalize(), pos + Vec3::Y * ANGKAT[i] * skala);
            let mut t = Vec::with_capacity(tulang.len() * 3);
            pose(tulang, klip, fase, aksi, dunia, &mut t);
            let [x, y, z, kuat] = LAMPU[i];
            let mut lampu = dunia.transform_point3(Vec3::new(x, y, z));
            if let Some(j) = tulang.iter().position(|t| t.nama == "lentera") {
                let p = Vec3::new(x, y, z).extend(1.0);
                lampu = Vec3::from([0, 1, 2].map(|k| glam::Vec4::from(t[j * 3 + k]).dot(p)));
            }
            let manusia = manusia(i);
            let terang = warna[0].max(warna[1]).max(warna[2]).max(1e-3);
            let rona = [0, 1, 2].map(|k| if manusia { 1.0 } else { 1.0 + (warna[k] / terang - 1.0) * RONA });
            self.ada.push(Tampil { i, pos, skala, rona: [rona[0], rona[1], rona[2], warna[3]], keadaan: [nyala.clamp(0.0, 1.0), luka.clamp(0.0, 1.0), if manusia { 1.0 } else { 0.0 }, skala], lampu: [lampu.x, lampu.y, lampu.z, kuat], tulang: t });
        }
    }

    pub fn segarkan(&mut self) {
        self.aba = Aba::default();
    }

    /// Dudukkan penunggang di pelana naga pemain. Mengembalikan letak genggamannya bila ia digambar di sini.
    pub fn tunggang(&mut self, t: &Tunggangan, a: &Adegan) -> Option<Vec3> {
        let aksi = self.aba.langkah(a.dt, t.rahang, t.daya);
        self.perlu[PENUNGGANG] = true;
        let aset = Some(&self.aset[PENUNGGANG]).filter(|x| x.siap())?;
        let (_, tulang, klip) = aset.model.as_ref()?;
        let dunia = t.pelana * Mat4::from_scale(Vec3::splat(BESAR));
        if !dunia.is_finite() {
            return None;
        }
        let buka = |q: f32| Quat::from_rotation_z(0.47 * q * (t.lebar - 1.0)) * Quat::from_rotation_y(0.51 * q * (t.lebar - 1.0));
        let bagi = |q: Quat, x: f32| Quat::IDENTITY.slerp(q, x);
        let tambah: Vec<Quat> = tulang
            .iter()
            .map(|b| match b.nama.as_str() {
                "pinggang" => bagi(t.badan, 0.6),
                "dada" => bagi(t.badan, 0.4),
                "leher" => bagi(t.kepala, 0.4),
                "kepala" => bagi(t.kepala, 0.6),
                "ujung" => bagi(t.selendang[1], 0.8),
                "pahaL" => buka(1.0),
                "pahaR" => buka(-1.0),
                n => n.strip_prefix("sel").and_then(|x| x.parse::<usize>().ok()).and_then(|i| t.selendang.get(i)).copied().unwrap_or(Quat::IDENTITY),
            })
            .collect();
        let mut m = Vec::with_capacity(tulang.len() * 3);
        pose_dengan(tulang, klip, a.waktu, aksi, dunia, |i| tambah[i], &mut m);
        let titik = |j: usize, p: Vec3| Vec3::from([0, 1, 2].map(|k| glam::Vec4::from(m[j * 3 + k]).dot(p.extend(1.0))));
        let tangan = tulang.iter().position(|b| b.nama == "tanganL")?;
        let genggam = titik(tangan, tulang[tangan].pos + Vec3::new(-0.004, 0.0, 0.028));
        let [x, y, z, kuat] = LAMPU[PENUNGGANG];
        let (pos, lampu, skala) = (dunia.transform_point3(Vec3::Y * 0.25), dunia.transform_point3(Vec3::new(x, y, z)), BESAR * t.skala);
        self.ada.push(Tampil { i: PENUNGGANG, pos, skala, rona: [1.0; 4], keadaan: [0.8, 0.0, 1.0, skala], lampu: [lampu.x, lampu.y, lampu.z, kuat], tulang: m });
        Some(genggam)
    }

    /// Peta bayangan untuk tokoh yang disorot kamera; `naga` jarak naga pemain ke kamera.
    pub fn sorot(&self, kam: Vec3, arah: Vec3, naga: Option<f32>) -> Option<Mat4> {
        let t = self.ada.iter().filter(|t| t.i != PENUNGGANG).min_by(|a, b| (a.pos.distance(kam) / a.skala).total_cmp(&(b.pos.distance(kam) / b.skala)))?;
        let d = t.pos.distance(kam);
        if d > t.skala * 14.0 || naga.is_some_and(|n| n < 30.0 && n < d * 3.0) {
            return None;
        }
        let (tengah, cakup) = if manusia(t.i) { (0.45, 1.15) } else { (0.15, 1.9) };
        Some(Naga::cahaya(t.pos + Vec3::Y * tengah * t.skala, arah, cakup * t.skala, t.skala * 3.0 + 3.0, t.skala * 9.0 + 12.0))
    }

    /// Peta bayangannya sudah dibuka dan dibersihkan oleh `Naga::bayangkan`.
    pub fn bayangkan(&self, gl: &Gl, hitung: &Hitung) {
        if self.ada.is_empty() {
            return;
        }
        unsafe { gl.disable(glow::CULL_FACE) };
        self.gelap.pakai(gl);
        self.gelap.f1(gl, "uKembung", 0.0);
        for t in self.ada.iter().filter(|t| t.rona[3] > 0.5) {
            if let Some((b, ..)) = &self.aset[t.i].model {
                self.gelap.f4s(gl, "uTulang", &t.tulang);
                b.gambar(gl, &self.gelap, &SATU, hitung);
            }
        }
        unsafe { gl.enable(glow::CULL_FACE) };
    }

    pub fn gambar(&self, gl: &Gl, hitung: &Hitung) {
        if self.ada.is_empty() {
            return;
        }
        unsafe { gl.disable(glow::CULL_FACE) };
        self.prog.pakai(gl);
        self.prog.f1(gl, "uKembung", 0.0);
        for t in &self.ada {
            let Aset { model: Some((b, ..)), warna: Some(warna), arah: Some(arah) } = &self.aset[t.i] else { continue };
            self.prog.f4s(gl, "uTulang", &t.tulang);
            self.prog.f4(gl, "uRona", t.rona);
            self.prog.f4(gl, "uKeadaan", t.keadaan);
            self.prog.f4(gl, "uLampu", t.lampu);
            crate::gl::pasang(gl, A, *warna);
            crate::gl::pasang(gl, A + 1, arah.tek);
            b.gambar(gl, &self.prog, &SATU, hitung);
        }
        unsafe { gl.enable(glow::CULL_FACE) };
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn penunggang_menunjuk_saat_menyembur_dan_bersorak_saat_daya_penuh() {
        let mut a = Aba::default();
        // daya yang sudah penuh sejak awal bukan alasan bersorak
        for _ in 0..60 {
            assert_eq!(a.langkah(1.0 / 60.0, 0.0, 1.0), [1.0, 0.0]);
        }
        let mut lalu = [1.0, 0.0];
        for _ in 0..90 {
            let k = a.langkah(1.0 / 60.0, 1.0, 0.4);
            assert!(k[0] == 1.0 && (0.0..0.05).contains(&(k[1] - lalu[1])), "{lalu:?} -> {k:?}");
            lalu = k;
        }
        assert!(lalu[1] > 0.29, "lengannya belum terulur: {lalu:?}");
        for _ in 0..120 {
            lalu = a.langkah(1.0 / 60.0, 0.0, 0.4);
        }
        assert!(lalu[1] < 0.01, "lengannya tidak turun: {lalu:?}");
        // melewati penuh sekali: satu sorakan utuh dari sikap diam ke sikap diam
        let catatan: Vec<_> = (0..200).map(|_| a.langkah(1.0 / 60.0, 0.0, 1.0)).collect();
        assert!(catatan[0][0] == 2.0 && catatan[0][1] < 0.02);
        assert!((130..=133).contains(&catatan.iter().filter(|k| k[0] == 2.0).count()), "lamanya bukan 2,2 detik");
        assert_eq!(catatan[199][0], 1.0);
        assert!(a.langkah(f32::NAN, 0.0, 1.0)[1].is_finite());
    }

    #[test]
    fn penunggang_duduk_di_pelana_dan_tali_kekang_sampai_ke_genggamannya() {
        let baca = |n: &str| Model::baca(&std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../model/jadi/{n}.sbm"))).unwrap()).unwrap();
        let (orang, naga) = (baca("penunggang"), baca("bara"));
        for n in ["pinggang", "dada", "leher", "kepala", "ujung", "pahaL", "pahaR", "tanganL", "sel0", "sel5"] {
            assert!(orang.tulang.iter().any(|t| t.nama == n), "tulang {n} hilang");
        }
        // selendang dan kepalanya bersendi di tempat yang sama dengan rangka naga
        let cari = |m: &Model, n: &str| m.tulang.iter().find(|t| t.nama == n).unwrap().pos;
        let pelana = cari(&naga, "rider");
        for i in 0..6 {
            let n = format!("sel{i}");
            assert!((cari(&orang, &n) * BESAR).distance(cari(&naga, &n) - pelana) < 0.02, "{n}");
        }
        assert!((cari(&orang, "kepala") * BESAR).distance(cari(&naga, "rkep") - pelana) < 0.06);
    }
}
