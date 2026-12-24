//! Panggung film: halaman menentukan kamera, naga, dan benda pada tiap bingkai lewat deretan angka.
//! Dipakai untuk merekam cuplikan; permainan biasa tidak menyentuhnya.
use glam::{EulerRot, Mat4, Quat, Vec3};
use sb_kontrak::tampil::{Benda, Bola, Gambar, NagaTampil, Papan, Sinar, Sosok};
use sb_kontrak::{KeadaanNaga, PoseNaga};

const PAPAN: [Papan; 8] = [Papan::Cahaya, Papan::Api, Papan::Asap, Papan::Bintang, Papan::Kelopak, Papan::Salju, Papan::Percik, Papan::Kunang];
const BOLA: [Bola; 8] = [Bola::Surya, Bola::Gerhana, Bola::Es, Bola::Air, Bola::Petir, Bola::Gelap, Bola::Perisai, Bola::Peluru];
const SINAR: [Sinar; 3] = [Sinar::Cahaya, Sinar::Petir, Sinar::Benang];
const BENDA: [Benda; 20] = [
    Benda::Tombak, Benda::Kristal, Benda::Batu, Benda::Stupa, Benda::Candi, Benda::Pohon, Benda::Akar, Benda::Lentera, Benda::Tulang, Benda::Gong,
    Benda::Peti, Benda::Telur, Benda::Gerbang, Benda::Menara, Benda::Orang, Benda::Perahu, Benda::Wulan, Benda::Raka, Benda::Pelita, Benda::Peluru,
];
const SOSOK: [Sosok; 22] = [
    Sosok::Bayang, Sosok::Kembar, Sosok::Pelontar, Sosok::Perisai, Sosok::Penyelam, Sosok::Pengikat, Sosok::Penyanyi, Sosok::Cermin, Sosok::Penelan,
    Sosok::Ranjau, Sosok::Ubur, Sosok::Topeng, Sosok::PariInduk, Sosok::AkarMurka, Sosok::WatuMurka, Sosok::PenelanKapal, Sosok::KidungBeku,
    Sosok::Wulan, Sosok::Raka, Sosok::Gerhana, Sosok::Kawanan, Sosok::SiTopeng,
];

/// Banyaknya angka untuk satu naga dan satu benda.
pub const LEBAR_NAGA: usize = 24;
pub const LEBAR_GAMBAR: usize = 24;

struct Baca<'a>(std::slice::Iter<'a, f32>);

impl Baca<'_> {
    fn a(&mut self) -> f32 {
        self.0.next().copied().filter(|v| v.is_finite()).unwrap_or(0.0)
    }
    fn v(&mut self) -> Vec3 {
        Vec3::new(self.a(), self.a(), self.a())
    }
    fn w(&mut self) -> [f32; 4] {
        [self.a(), self.a(), self.a(), self.a()]
    }
    /// Pilihan bernomor; nomor di luar daftar jatuh ke yang pertama.
    fn pilih<T: Copy>(&mut self, daftar: &[T]) -> Option<T> {
        let n = self.a().max(0.0) as usize;
        daftar.get(n).or(daftar.first()).copied()
    }
    /// Hadap, angguk, guling; maju ke +z.
    fn putaran(&mut self) -> Quat {
        let (h, a, g) = (self.a(), self.a(), self.a());
        Quat::from_euler(EulerRot::YXZ, h, -a, g)
    }
}

/// Satu bidikan kamera beserta suasananya.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bidik {
    pub kam: Vec3,
    pub lihat: Mat4,
    pub fov: f32,
    pub jam: f32,
    pub kabut: f32,
    pub pelita: f32,
    pub pusat: Vec3,
    pub pita: [f32; 2],
    pub laju: f32,
    pub tirai: [f32; 4],
}

impl Bidik {
    /// kamera xyz, tatap xyz, fov, guling, geser piksel xy (dalam radian), jam, kabut, pelita, pusat pelita xyz, pita 2, laju, tirai 4.
    pub fn baca(v: &[f32]) -> Option<Self> {
        if v.len() < 8 {
            return None;
        }
        let mut b = Baca(v.iter());
        let (kam, tatap, fov, guling, gx, gy) = (b.v(), b.v(), b.a(), b.a(), b.a(), b.a());
        let tatap = if tatap.distance_squared(kam) < 1e-4 { kam + Vec3::Z } else { tatap };
        let atas = if (tatap - kam).normalize().y.abs() > 0.999 { Vec3::Z } else { Vec3::Y };
        let lihat = Mat4::from_euler(EulerRot::XYZ, gy, gx, guling) * glam::camera::rh::view::look_at_mat4(kam, tatap, atas);
        Some(Self { kam, lihat, fov: fov.clamp(0.05, 2.4), jam: b.a().rem_euclid(1.0), kabut: b.a().max(0.0), pelita: b.a(), pusat: b.v(), pita: [b.a(), b.a()], laju: b.a(), tirai: b.w() })
    }
}

/// id, xyz, hadap, angguk, guling, kepak, tukik, belok, naik, laju, kembang, rahang, geleng, angguk kepala, di tanah, daya, skala, tahap, corak, hantu, gelap, bertunggangan.
pub fn naga(v: &[f32]) -> Vec<NagaTampil> {
    v.chunks_exact(LEBAR_NAGA)
        .map(|c| {
            let mut b = Baca(c.iter());
            let id = (b.a().max(0.0) as usize).min(sb_isi::NAGA.len() - 1) as u8;
            let (pos, putaran) = (b.v(), b.putaran());
            let mut pose = PoseNaga { kepak: b.a(), tukik: b.a(), belok: b.a(), naik: b.a(), laju: b.a(), kembang: b.a(), rahang: b.a(), lihat: [b.a(), b.a()], ..Default::default() };
            pose.di_tanah = b.a() > 0.5;
            NagaTampil {
                id,
                keadaan: KeadaanNaga { pos, putaran, kecepatan: putaran * Vec3::Z * pose.laju, pose, daya: b.a() },
                skala: b.a() * sb_isi::naga(id).skala,
                tahap: b.a().clamp(0.0, 2.0) as u8,
                corak: b.a().clamp(0.0, 4.0) as u8,
                hantu: b.a().clamp(0.0, 1.0),
                gelap: b.a().clamp(0.0, 1.0),
            }
        })
        .collect()
}

/// Angka pertama memilih macamnya menurut urutan di `Gambar`, sisanya menurut urutan isiannya.
pub fn gambar(v: &[f32]) -> Vec<Gambar> {
    v.chunks_exact(LEBAR_GAMBAR)
        .filter_map(|c| {
            let mut b = Baca(c.iter());
            Some(match b.a() as i32 {
                0 => Gambar::Papan { jenis: b.pilih(&PAPAN)?, pos: b.v(), jari: b.a(), putar: b.a(), warna: b.w(), nyala: b.a() },
                1 => Gambar::Bola { jenis: b.pilih(&BOLA)?, pos: b.v(), jari: b.a(), warna: b.w(), nyala: b.a() },
                2 => Gambar::Cincin { pos: b.v(), normal: b.v().normalize_or(Vec3::Y), jari: b.a(), tebal: b.a(), warna: b.w() },
                3 => Gambar::Mandala { motif: b.a().clamp(0.0, 7.0) as u8, pos: b.v(), normal: b.v().normalize_or(Vec3::Y), jari: b.a(), putar: b.a(), buka: b.a(), warna: b.w() },
                4 => Gambar::Sinar { jenis: b.pilih(&SINAR)?, dari: b.v(), ke: b.v(), tebal: b.a(), warna: b.w(), benih: b.a().max(0.0) as u32 },
                5 => Gambar::Corong { pos: b.v(), jari: b.a(), tinggi: b.a(), putar: b.a(), warna: b.w() },
                6 => Gambar::Ombak { pos: b.v(), arah: b.v().normalize_or(Vec3::Z), lebar: b.a(), tinggi: b.a(), warna: b.w() },
                7 => Gambar::Benda { jenis: b.pilih(&BENDA)?, pos: b.v(), putaran: b.putaran(), skala: b.v(), warna: b.w(), nyala: b.a() },
                8 => Gambar::Sosok { jenis: b.pilih(&SOSOK)?, pos: b.v(), putaran: b.putaran(), skala: b.a(), fase: b.a(), luka: b.a(), warna: b.w(), nyala: b.a(), aksi: [b.a(), b.a()] },
                9 => Gambar::Butir { jenis: b.pilih(&PAPAN)?, pos: b.v(), laju: b.v(), sebar: b.a(), jumlah: b.a().clamp(0.0, 400.0) as u16, umur: b.a(), besar: b.a(), jatuh: b.a(), warna: b.w(), nyala: b.a() },
                10 => Gambar::Tirai { warna: b.w() },
                11 => Gambar::Wayang { kuat: b.a() },
                _ => return None,
            })
        })
        .collect()
}

/// Naga pertama membawa penunggang; hanya ia yang juga memakai bayangan rinci dan pita sayap.
pub fn bertunggangan(v: &[f32]) -> bool {
    v.get(LEBAR_NAGA - 1).is_some_and(|x| *x > 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angka_halaman_menjadi_adegan() {
        let mut n = [0.0f32; LEBAR_NAGA];
        n[0] = 12.0;
        n[2] = 50.0;
        n[4] = std::f32::consts::FRAC_PI_2;
        n[11] = 30.0;
        n[18] = 1.0;
        let hasil = naga(&n);
        assert_eq!(hasil.len(), 1);
        assert_eq!(hasil[0].id, 12);
        assert!(!bertunggangan(&n) && !bertunggangan(&[]));
        n[LEBAR_NAGA - 1] = 1.0;
        assert!(bertunggangan(&n));
        assert!((hasil[0].keadaan.kecepatan - Vec3::X * 30.0).length() < 1e-3, "{:?}", hasil[0].keadaan.kecepatan);

        let mut g = [0.0f32; LEBAR_GAMBAR * 2];
        g[0] = 7.0;
        g[1] = 7.0;
        g[LEBAR_GAMBAR] = 99.0;
        assert!(matches!(gambar(&g)[..], [Gambar::Benda { jenis: Benda::Lentera, .. }]));
    }

    #[test]
    fn angka_rusak_tidak_membuat_panik() {
        let buruk = [f32::NAN, f32::INFINITY, -9e9, 1e30].repeat(18);
        let _ = (naga(&buruk), gambar(&buruk));
        assert!(Bidik::baca(&[]).is_none());
        let b = Bidik::baca(&[0.0; 24]).map(|b| b.lihat.is_finite());
        assert_eq!(b, Some(true));
    }
}
