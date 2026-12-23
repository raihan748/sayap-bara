//! 14 musuh kecil, urutannya sama dengan `JenisMusuh`.
use sb_kontrak::isi::JenisMusuh::*;
use sb_kontrak::isi::*;

const fn m(jenis: JenisMusuh, nama: &'static str, petunjuk: &'static str, nyawa: f32, serang: f32, laju: f32, jari: f32, xp: u32) -> DataMusuh {
    DataMusuh { jenis, nama, petunjuk, nyawa, serang, laju, jari, xp }
}

pub static MUSUH: &[DataMusuh] = &[
    m(Bayang, "Bayang", "Ia menyerbu lurus. Elak ke samping, lalu sembur saat ia melambat.", 60.0, 9.0, 28.0, 3.0, 12),
    m(Kembar, "Bayang Kembar", "Jatuhkan keduanya hampir bersamaan, atau yang tumbang bangkit lagi.", 45.0, 7.0, 26.0, 2.8, 12),
    m(Pelontar, "Pelontar", "Menembak dari darat. Terbang rendah dan dekati selagi batunya melambung.", 70.0, 10.0, 8.0, 4.0, 16),
    m(Perisai, "Perisai Batu", "Lewati lalu serang dari belakang, atau saat ia baru menghantam.", 65.0, 12.0, 14.0, 4.5, 20),
    m(Penyelam, "Penyelam", "Lihat benang dari arah matahari, lalu berguling.", 55.0, 13.0, 34.0, 3.0, 18),
    m(Kawanan, "Kawanan Abu", "Ratusan jadi satu tubuh. Ledakan dan Kobaran menyapunya.", 80.0, 6.0, 30.0, 5.5, 16),
    m(Pengikat, "Pengikat", "Putuskan rantainya: hajar ia, menjauh, atau berguling.", 60.0, 7.0, 30.0, 3.0, 18),
    m(Penyanyi, "Penyanyi", "Ia menguatkan kawannya. Jatuhkan ia lebih dulu.", 55.0, 6.0, 24.0, 3.5, 22),
    m(Cermin, "Cermin", "Saat cerminnya naik ia memantulkan. Tunggu cerminnya turun.", 60.0, 9.0, 24.0, 3.5, 20),
    m(Penelan, "Penelan Cahaya", "Jangan berdiri di depan mulutnya; ia mencuri daya dan memulihkan diri.", 90.0, 10.0, 22.0, 5.0, 24),
    m(Ranjau, "Ranjau Es", "Sembur dari jauh sebelum cincinnya menutup.", 35.0, 18.0, 4.0, 3.0, 8),
    m(Ubur, "Ubur Petir", "Jaga jarak di luar lingkaran setrumnya.", 65.0, 11.0, 14.0, 4.0, 18),
    m(Topeng, "Pasukan Topeng", "Ia meniru unsurmu. Ganti naga untuk mengejutkannya.", 75.0, 8.0, 32.0, 3.5, 24),
    m(PariInduk, "Pari Induk", "Ia terus melahirkan Bayang. Kejar induknya.", 120.0, 8.0, 20.0, 7.0, 45),
];
