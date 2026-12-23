use sb_gambar::Model;
use std::path::Path;

fn berkas(n: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../model/jadi").join(n)).unwrap()
}

#[test]
fn model_dari_blender_terbaca_dan_sesuai_anggaran() {
    for (nama, dekat, jauh, kb) in [("pohon.sbm", 400, 100, 200), ("rumah.sbm", 1700, 420, 190), ("adat.sbm", 2000, 460, 760), ("bara.sbm", 9000, 3000, 320)] {
        let isi = berkas(nama);
        assert!(isi.len() < kb * 1024, "{nama} {} KB", isi.len() / 1024);
        for j in Model::baca(&isi).unwrap().jaring {
            let batas = if j.nama.ends_with("_0") { dekat } else { jauh };
            assert!(j.indeks.len() / 3 <= batas, "{} {} segitiga", j.nama, j.indeks.len() / 3);
            // cakar naga menggantung 3,1 m di bawah pusat badannya
            let dasar = if j.nama.starts_with("bajo") { -7.2 } else { -3.4 }; // tiangnya berdiri di dasar laut
            assert!(j.kecil[1] > dasar && j.besar[1] * 65535.0 < 26.0, "{} tingginya janggal", j.nama);
        }
    }
}

#[test]
fn ukuran_model_cocok_dengan_dunia() {
    use sb_dunia::JenisRumah;
    let (rumah, adat) = (Model::baca(&berkas("rumah.sbm")).unwrap(), Model::baca(&berkas("adat.sbm")).unwrap());
    for (i, j) in JenisRumah::SEMUA.into_iter().enumerate() {
        let (u, nama, m) = (j.ukuran(), j.nama(), if i < 5 { &rumah } else { &adat });
        for k in 0..2 {
            let q = m.cari(&format!("{nama}_{k}")).unwrap();
            let atas = [0, 1, 2].map(|i| q.kecil[i] + q.besar[i] * 65535.0);
            // halangan di dunia dihitung dari ukuran ini, jadi modelnya tidak boleh jauh berbeda
            assert!((atas[0] - u[0]).abs() < 0.8, "{nama}_{k} lebar {} harusnya {}", atas[0], u[0]);
            assert!((atas[1] - u[2]).abs() < 0.8, "{nama}_{k} tinggi {} harusnya {}", atas[1], u[2]);
        }
    }
}

#[test]
fn berkas_rusak_ditolak_dengan_pesan() {
    let isi = berkas("pohon.sbm");
    for n in [0, 3, 8, 30, 70, 500, isi.len() - 1] {
        assert!(Model::baca(&isi[..n]).is_err(), "terpotong di {n}");
    }
    let mut r = sb_kontrak::Acak::baru(1);
    for _ in 0..400 {
        let mut b = isi.clone();
        for _ in 0..4 {
            let k = (r.f() * 900.0) as usize;
            b[k] = (r.f() * 255.0) as u8;
        }
        let _ = Model::baca(&b); // boleh galat, tidak boleh panik
    }
    assert!(Model::baca(b"<!doctype html>").unwrap_err().contains("bukan"));
}

#[test]
fn enam_tubuh_naga_lengkap_dan_hemat() {
    use sb_kontrak::isi::Tubuh;
    let nama_tulang = |n: &str| Model::baca(&berkas(&format!("{n}.sbm"))).unwrap().tulang.into_iter().map(|t| t.nama).collect::<Vec<_>>();
    let acuan = nama_tulang("bara");
    assert_eq!(acuan.len(), 61);
    for t in Tubuh::SEMUA {
        let nama = t.model();
        let isi = berkas(&format!("{nama}.sbm"));
        assert!(isi.len() < 320 * 1024, "{nama} {} KB", isi.len() / 1024);
        let gambar = berkas(&format!("{nama}_warna.webp")).len() + berkas(&format!("{nama}_tinggi.webp")).len();
        assert!(gambar <= 320 * 1024, "tekstur {nama} {} KB", gambar / 1024);
        let m = Model::baca(&isi).unwrap();
        assert!(sb_gambar::Gerak::baru(&m.tulang).is_ok());
        assert_eq!(nama_tulang(nama), acuan);
        for (k, batas) in [(0, 9000), (1, 3000)] {
            let mut jumlah = 0;
            for j in [format!("{nama}_{k}"), format!("penunggang_{k}")] {
                let q = m.cari(&j).unwrap();
                assert!(q.bertulang && q.kecil[1] > -3.4 && q.besar[1] * 65535.0 < 16.0, "{nama}/{j}");
                jumlah += q.indeks.len() / 3;
                assert!(q.indeks.len() / 3 <= batas, "{nama}/{j} {} segitiga", q.indeks.len() / 3);
            }
            assert!(jumlah <= batas + batas / 6, "{nama} beserta penunggang {jumlah}");
        }
    }
}
