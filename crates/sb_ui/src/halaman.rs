//! Menu sebagai HTML murni, tanpa browser.
use crate::aksi::tulis_aksi;
use crate::rupa::{esc, lambang, nama_unsur, wajah};
use sb_isi::aturan::*;
use sb_isi::{BANGUNAN, KARTU, MISI, MUSUH, NAGA, PULAU, PUSAKA, ULTI};
use sb_kontrak::Simpanan;
use sb_kontrak::isi::{CaraDapat, DataNaga, JenisTitik, Tujuan};
use sb_kontrak::simpan::{NagaPunya, Setelan};
use sb_kontrak::ui::{AksiUi, HasilUi, LayarUi};

const TAHAP: [&str; 3] = ["Muda", "Dewasa", "Purba"];

fn tombol(a: AksiUi, label: &str) -> String {
    format!(r#"<button type="button" class="ui-tombol" data-aksi="{}">{label}</button>"#, esc(&tulis_aksi(&a)))
}
/// Tombol yang tidak bisa dipakai menuliskan alasannya.
fn boleh(a: AksiUi, label: &str, alasan: Option<String>) -> String {
    match alasan {
        None => tombol(a, label),
        Some(s) => format!(r#"<button type="button" class="ui-tombol" disabled>{label}<small>{}</small></button>"#, esc(&s)),
    }
}
fn kurang(sisik: u32, harga: u32) -> Option<String> {
    (sisik < harga).then(|| format!("Kurang {} Sisik", harga - sisik))
}
fn kartu(judul: &str, isi: &str) -> String {
    format!(r#"<section class="ui-kartu"><h3>{judul}</h3>{isi}</section>"#)
}
fn bilah(maju: u32, penuh: u32) -> String {
    let p = (maju.min(penuh) * 100).checked_div(penuh).unwrap_or(0);
    format!(r#"<span class="ui-bilah" role="img" aria-label="{maju} dari {penuh}"><i style="width:{p}%"></i></span>"#)
}
fn kisi(isi: String) -> String {
    format!(r#"<div class="ui-kisi">{isi}</div>"#)
}

/// Potret naga dari lembar `naga.webp` (6 x 4, urut nomor naga), dengan lambang unsurnya.
fn rupa(id: u8) -> String {
    format!(r#"<span class="ui-rupa">{}{}</span>"#, wajah(id), lambang(sb_isi::naga(id).unsur))
}
fn nama_naga(id: u8) -> String {
    esc(sb_isi::naga(id).nama)
}
fn cara_dapat(c: CaraDapat) -> String {
    match c {
        CaraDapat::Awal => "Menemanimu sejak awal".into(),
        CaraDapat::Misi(m) => format!("Hadiah misi {}", esc(sb_isi::misi(m).nama)),
        CaraDapat::Jinak { pulau, .. } => format!("Jinakkan di sarang naga pulau {}", esc(sb_isi::pulau(pulau).nama)),
        CaraDapat::Rahasia => "Rahasia".into(),
    }
}

/// Isi pulau yang bisa dituntaskan: nama, sudah, dan seluruhnya.
fn rincian(s: &Simpanan, pulau: u8) -> [(&'static str, usize, usize); 6] {
    let milik = |k: &u32, j: JenisTitik| k / 10_000 == pulau as u32 && k / 100 % 100 == j as u32;
    let titik = |j: JenisTitik| s.titik.iter().filter(|k| milik(k, j)).count();
    // yang dijemput dihitung dari misi tamat, dan balapan dari rekornya
    let jemput = |tamat: bool| {
        let misi = MISI.iter().enumerate().filter(|(i, m)| m.pulau == pulau && (!tamat || s.misi_selesai.contains(&(*i as u8))));
        misi.flat_map(|(_, m)| m.tujuan).filter(|t| matches!(t, Tujuan::Jemput { .. })).count()
    };
    let liar = NAGA.iter().enumerate().filter(|(_, d)| matches!(d.dapat, CaraDapat::Jinak { pulau: p, .. } if p == pulau));
    [
        ("Menara", titik(JenisTitik::Menara), 8),
        ("Balapan", s.rekor.iter().filter(|r| milik(&r.0, JenisTitik::Balapan)).count(), 4),
        ("Peti", titik(JenisTitik::Peti), 15),
        ("Teka-teki", titik(JenisTitik::Teka), 5),
        ("Naga liar", liar.clone().filter(|(i, _)| s.punya(*i as u8).is_some()).count(), liar.count()),
        ("Warga dijemput", jemput(true), jemput(false)),
    ]
}

fn peta(s: &Simpanan) -> String {
    let isi = PULAU.iter().enumerate().map(|(i, p)| {
        let i = i as u8;
        let buka = i <= s.pulau_terbuka;
        let selesai = MISI.iter().enumerate().filter(|(m, d)| d.pulau == i && s.misi_selesai.contains(&(*m as u8))).count();
        let cerita = MISI.iter().filter(|d| d.pulau == i).count();
        let rinci: String = rincian(s, i).iter().filter(|x| x.2 > 0).map(|(n, ada, t)| format!("<li>{n} {ada}/{t}</li>")).collect();
        let pergi = boleh(
            AksiUi::PergiPulau(i),
            "Terbang ke sana",
            if !buka { Some("Terkunci, lanjutkan cerita dulu".into()) } else { (i == s.pulau).then(|| "Kamu sedang di sini".into()) },
        );
        let badan = format!(
            r#"<p>{} {} Level {}.</p><p class="ui-adat">{}</p><p>Cerita {selesai}/{cerita}</p>{}<ul class="ui-rinci">{rinci}</ul>{pergi}"#,
            lambang(p.unsur),
            esc(p.kalimat),
            p.level,
            esc(p.adat),
            bilah(selesai as u32, cerita as u32),
        );
        kartu(&esc(p.nama), &badan).replacen("ui-kartu", &format!("ui-kartu ui-kain kain-{i}"), 1)
    });
    kisi(isi.collect())
}

fn misi(s: &Simpanan, aktif: Option<u8>) -> String {
    let mut terbuka = [false; 256];
    let isi = MISI.iter().enumerate().take(256).map(|(i, m)| {
        let id = i as u8;
        let selesai = s.misi_selesai.contains(&id);
        // hanya misi pertama yang belum selesai di tiap pulau yang bisa dimulai
        let giliran = !selesai && m.pulau <= s.pulau_terbuka && !std::mem::replace(&mut terbuka[m.pulau as usize], true);
        let aksi = if aktif == Some(id) {
            tombol(AksiUi::UlangiMisi, "Ulangi dari awal")
        } else if selesai {
            tombol(AksiUi::MulaiMisi(id), "Mainkan lagi")
        } else {
            boleh(AksiUi::MulaiMisi(id), "Mulai misi", (!giliran).then(|| "Selesaikan misi sebelumnya".into()))
        };
        let tanda = if aktif == Some(id) { "Sedang berjalan" } else if selesai { "Selesai" } else { "Belum selesai" };
        let h = m.hadiah;
        let badan = format!("<p>{}: {tanda}</p><p>{}</p><p>Hadiah {} XP, {} Sisik</p>{aksi}", esc(sb_isi::pulau(m.pulau).nama), esc(m.ringkas), h.xp, h.sisik);
        kartu(&esc(m.nama), &badan)
    });
    kisi(isi.collect())
}

fn formasi(s: &Simpanan) -> String {
    let terisi = s.formasi.iter().flatten().count();
    let slot: String = s
        .formasi
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let badan = match f {
                Some(id) => format!(
                    "{}<p>{}</p>{}{}",
                    rupa(*id),
                    nama_naga(*id),
                    tombol(AksiUi::Buka(LayarUi::Kandang(*id)), "Lihat naga"),
                    boleh(AksiUi::PilihNaga { slot: i as u8, id: None }, "Kosongkan", (terisi <= 1).then(|| "Butuh minimal satu naga".into()))
                ),
                None => "<p>Kosong. Pilih naga dari kandang.</p>".into(),
            };
            kartu(&format!("Tempat {}", i + 1), &badan)
        })
        .collect();
    let kandang: String = s
        .naga
        .iter()
        .map(|n| {
            let d = sb_isi::naga(n.id);
            let pasang: String = (0..3u8)
                .map(|k| {
                    let sudah = s.formasi.get(k as usize) == Some(&Some(n.id));
                    boleh(AksiUi::PilihNaga { slot: k, id: Some(n.id) }, &format!("Taruh di {}", k + 1), sudah.then(|| "Sudah di sini".into()))
                })
                .collect();
            let badan = format!(
                r#"{}<p>{}, level {}</p><div class="ui-baris">{pasang}</div>{}"#,
                rupa(n.id),
                esc(d.peran),
                n.level,
                tombol(AksiUi::Buka(LayarUi::Kandang(n.id)), "Lihat naga")
            );
            kartu(&esc(d.nama), &badan)
        })
        .collect();
    format!("<h2>Formasi terbang</h2>{}<h2>Kandang</h2>{}", kisi(slot), kisi(kandang))
}

fn evolusi(s: &Simpanan, n: &NagaPunya, d: &DataNaga) -> String {
    let Some((level, sisik, inti)) = syarat_evolusi(n.tahap, s.bangunan[7]) else { return "<p>Sudah mencapai wujud Purba.</p>".into() };
    let punya = s.inti.get(d.unsur as usize).copied().unwrap_or(0);
    let lanjut = TAHAP.get(n.tahap as usize + 1).copied().unwrap_or("Purba");
    let alasan = if n.level < level {
        Some(format!("Butuh level {level}"))
    } else if punya < inti {
        Some(format!("Kurang {} Inti {}", inti - punya, nama_unsur(d.unsur)))
    } else {
        kurang(s.sisik, sisik)
    };
    format!(
        "<p>Menjadi {lanjut}: level {level} (kini {}), {sisik} Sisik, {inti} Inti {} (punya {punya})</p>{}",
        n.level,
        nama_unsur(d.unsur),
        boleh(AksiUi::Evolusi(n.id), "Evolusikan", alasan)
    )
}

fn pusaka_naga(s: &Simpanan, n: &NagaPunya) -> String {
    (0..3u8)
        .map(|slot| {
            let kini = n.pusaka.get(slot as usize).copied().flatten();
            let nama = kini.and_then(|p| PUSAKA.get(p as usize)).map_or("Kosong".into(), |p| esc(p.nama));
            let mut pilihan: String = s
                .pusaka
                .iter()
                .filter(|p| !n.pusaka.contains(&Some(**p)))
                .filter_map(|p| Some((*p, PUSAKA.get(*p as usize)?)))
                .map(|(i, p)| tombol(AksiUi::PasangPusaka { id: n.id, slot, pusaka: Some(i) }, &format!("Pasang {}<small>{}</small>", esc(p.nama), esc(p.kalimat))))
                .collect();
            if kini.is_some() {
                pilihan += &tombol(AksiUi::PasangPusaka { id: n.id, slot, pusaka: None }, "Lepas pusaka");
            }
            if pilihan.is_empty() {
                pilihan = "<p>Belum punya pusaka lain. Beli di pandai pusaka di Desa.</p>".into();
            }
            format!(r#"<details class="ui-lipat"><summary>Pusaka {}: {nama}</summary>{pilihan}</details>"#, slot + 1)
        })
        .collect()
}

fn kandang(s: &Simpanan, id: u8) -> String {
    let d = sb_isi::naga(id);
    let Some(n) = s.punya(id) else {
        return kartu("Belum ditemukan", &format!("<p>{}</p>{}", cara_dapat(d.dapat), tombol(AksiUi::Buka(LayarUi::Formasi), "Kembali ke kandang")));
    };
    let j = d.sifat;
    let sifat: String = [("Laju", j.laju), ("Belok", j.belok), ("Angkat", j.angkat), ("Tenaga", j.stamina), ("Nyawa", j.nyawa), ("Serang", d.serang)]
        .iter()
        .map(|(n, v)| format!("<li>{n}{}</li>", bilah((v.clamp(0.0, 2.0) * 100.0) as u32, 200)))
        .collect();
    let diri = format!(
        "{}<p>{} {}, {}</p><p>{}</p><p>Level {}, {} XP, {}</p>",
        rupa(id),
        lambang(d.unsur),
        nama_unsur(d.unsur),
        esc(d.peran),
        esc(d.kisah),
        n.level,
        n.xp,
        TAHAP.get(n.tahap as usize).copied().unwrap_or("Purba")
    );
    let ikatan = format!(
        "<p>Ikatan {} dari 10</p>{}{}",
        n.ikatan,
        bilah(n.ikatan as u32, 10),
        boleh(AksiUi::BeriMakan(id), &format!("Beri makan ({HARGA_MAKAN} Sisik)"), if n.ikatan >= 10 { Some("Ikatan sudah penuh".into()) } else { kurang(s.sisik, HARGA_MAKAN) })
    );
    let u = sb_isi::ulti(id);
    let jurus = format!(
        "<p><b>{}</b>: jeda {} detik</p><p><b>{}</b>: {}</p><p>Kebangkitan jurus naik pada ikatan 5 dan 10.</p>",
        esc(d.keahlian.nama),
        d.keahlian.jeda,
        esc(u.nama),
        esc(u.kalimat)
    );
    kisi(
        kartu(&esc(d.nama), &diri)
            + &kartu("Sifat", &format!(r#"<ul class="ui-sifat">{sifat}</ul>"#))
            + &kartu("Ikatan", &ikatan)
            + &kartu("Evolusi", &evolusi(s, n, d))
            + &kartu("Pusaka", &pusaka_naga(s, n))
            + &kartu("Jurus", &jurus),
    )
}

fn desa(s: &Simpanan, detik: f64) -> String {
    let bangunan: String = BANGUNAN
        .iter()
        .zip(s.bangunan)
        .enumerate()
        .map(|(i, (b, t))| {
            let t = t.min(3) as usize;
            let badan = match (b.manfaat.get(t), b.harga.get(t)) {
                (Some(m), Some(h)) => format!("<p>Tingkat {t} dari 3. Berikutnya: {}</p>{}", esc(m), boleh(AksiUi::Bangun(i as u8), &format!("Bangun ({h} Sisik)"), kurang(s.sisik, *h))),
                _ => "<p>Tingkat 3, sudah megah.</p>".into(),
            };
            kartu(&esc(b.nama), &badan)
        })
        .collect();
    let pandai: String = PUSAKA
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let harga = harga_pusaka(p, s.bangunan[1]);
            let alasan = if s.pusaka.contains(&(i as u8)) { Some("Sudah punya".into()) } else { kurang(s.sisik, harga) };
            kartu(&esc(p.nama), &format!("<p>{}</p>{}", esc(p.kalimat), boleh(AksiUi::BeliPusaka(i as u8), &format!("Beli ({harga} Sisik)"), alasan)))
        })
        .collect();
    let telur: String = s.telur.iter().map(|t| format!("<li>Telur {}: {:.1} km terbang lagi</li>", lambang(sb_isi::naga(t.naga).unsur), t.sisa.max(0.0) / 1000.0)).collect();
    let telur = if telur.is_empty() { "<p>Belum ada telur.</p>".into() } else { format!("<ul>{telur}</ul>") };
    let penuh = s.jelajah.len() >= muat_jelajah(s.bangunan[0]);
    let pergi: String = s
        .jelajah
        .iter()
        .map(|j| {
            let sisa = j.mulai + j.jam as f64 * 3600.0 - detik;
            let alasan = (sisa > 0.0).then(|| format!("Pulang dalam {} jam {} menit", sisa as u64 / 3600, (sisa as u64 % 3600).div_ceil(60)));
            kartu(&nama_naga(j.naga), &boleh(AksiUi::AmbilJelajah(j.naga), "Sambut pulang", alasan))
        })
        .collect();
    let cadangan: String = s
        .naga
        .iter()
        .filter(|n| !s.formasi.contains(&Some(n.id)) && !s.jelajah.iter().any(|j| j.naga == n.id))
        .map(|n| {
            let jam: String = PILIHAN_JAM.iter().map(|&jam| boleh(AksiUi::KirimJelajah { id: n.id, jam }, &format!("Kirim {jam} jam"), penuh.then(|| if s.bangunan[0] == 0 { "Bangun Kandang dulu".into() } else { "Kandang penuh".into() }))).collect();
            kartu(&nama_naga(n.id), &format!(r#"<div class="ui-baris">{jam}</div>"#))
        })
        .collect();
    let jelajah = if pergi.is_empty() && cadangan.is_empty() { "<p>Semua naga sedang di formasi. Naga cadangan bisa dikirim menjelajah.</p>".into() } else { kisi(pergi + &cadangan) };
    let pohon = format!("<p>{} lentera menyala. Hiasan berikutnya dalam {} lentera.</p>{}", s.lentera, 7 - s.lentera % 7, bilah(s.lentera % 7, 7));
    let latihan: String = [("Angin", "Terbang lebih lincah"), ("Bara", "Tempur lebih kuat"), ("Lentera", "Sisik yang didapat lebih banyak")]
        .iter()
        .zip(s.penunggang)
        .enumerate()
        .map(|(i, ((n, m), t))| {
            let alasan = if t >= BATAS_LATIH { Some("Sudah mahir".into()) } else { (s.poin == 0).then(|| "Butuh 1 poin latihan".into()) };
            kartu(n, &format!("<p>{m}. Tingkat {t} dari {BATAS_LATIH}</p>{}", boleh(AksiUi::Latih(i as u8), "Latih", alasan)))
        })
        .collect();
    format!(
        "<h2>Bangunan</h2>{}<h2>Pandai pusaka</h2>{}<h2>Telur</h2>{telur}<h2>Jelajah kandang</h2>{jelajah}<h2>Pohon Lentera</h2>{pohon}<h2>Latihan penunggang</h2><p>Poin latihan: {}</p>{}",
        kisi(bangunan),
        kisi(pandai),
        s.poin,
        kisi(latihan)
    )
}

fn harian(s: &Simpanan) -> String {
    let isi: String = s
        .harian
        .maju
        .iter()
        .zip(s.harian.diambil)
        .zip(tugas_harian(s.harian.hari))
        .enumerate()
        .map(|(i, ((&m, diambil), (_, t, nama)))| {
            let alasan = if diambil { Some("Sudah diambil".into()) } else { (m < t).then(|| format!("Kurang {} lagi", t - m)) };
            kartu(
                nama,
                &format!("<p>{} dari {t}</p>{}{}", m.min(t), bilah(m as u32, t as u32), boleh(AksiUi::AmbilHarian(i as u8), "Ambil hadiah", alasan)),
            )
        })
        .collect();
    format!("<p>Tiga tugas kecil, berganti tiap hari.</p>{}", kisi(isi))
}

fn halaman_album(dikenal: bool, nama: &str, isi: String) -> String {
    if dikenal { kartu(&esc(nama), &isi) } else { format!(r#"<section class="ui-kartu ui-siluet"><h3>Belum ditemukan</h3>{isi}</section>"#) }
}

fn album(s: &Simpanan) -> String {
    let naga: String = NAGA
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let punya = s.punya(i as u8).is_some();
            let isi = if punya { rupa(i as u8) + &tombol(AksiUi::Buka(LayarUi::Kandang(i as u8)), "Lihat naga") } else { rupa(i as u8) + &format!("<p>{}</p>", cara_dapat(d.dapat)) };
            halaman_album(punya, d.nama, isi)
        })
        .collect();
    let musuh: String = MUSUH
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let kenal = i < 32 && s.album_musuh & (1 << i) != 0;
            // Perpustakaan Lontar membuka kelemahan semua musuh
            let kenal = kenal || s.bangunan[6] >= 1;
            halaman_album(kenal, m.nama, if kenal { format!("<p>{}</p>", esc(m.petunjuk)) } else { "<p>Kalahkan sekali untuk mencatatnya.</p>".into() })
        })
        .collect();
    let jurus: String = ULTI
        .iter()
        .enumerate()
        .map(|(i, u)| {
            let kenal = i < 64 && s.album_ulti & (1 << i) != 0;
            halaman_album(kenal, u.nama, format!("{}{}", lambang(u.unsur), if kenal { format!("<p>{}</p>", esc(u.kalimat)) } else { "<p>Lepaskan sekali untuk mencatatnya.</p>".into() }))
        })
        .collect();
    let cerita: String = s.kartu.iter().filter_map(|k| KARTU.get(*k as usize)).map(|(j, i)| kartu(&esc(j), &format!("<p>{}</p>", esc(i)))).collect();
    let cerita = if cerita.is_empty() { "<p>Kirim naga menjelajah untuk membawa pulang cerita.</p>".into() } else { kisi(cerita) };
    format!("<h2>Naga</h2>{}<h2>Musuh</h2>{}<h2>Jurus</h2>{}<h2>Kartu cerita</h2>{cerita}", kisi(naga), kisi(musuh), kisi(jurus))
}

fn setelan(s: &Simpanan) -> String {
    let a = s.setelan;
    let ubah = |f: &dyn Fn(&mut Setelan)| {
        let mut b = a;
        f(&mut b);
        AksiUi::Atur(b)
    };
    let geser = |nama: &str, v: f32, f: &dyn Fn(&mut Setelan, f32)| {
        let p = (v.clamp(0.0, 1.0) * 10.0).round();
        let kurangi = boleh(ubah(&|b| f(b, (p - 1.0) / 10.0)), &format!("Kecilkan {nama}"), (p <= 0.0).then(|| "Sudah senyap".into()));
        let tambah = boleh(ubah(&|b| f(b, (p + 1.0) / 10.0)), &format!("Besarkan {nama}"), (p >= 10.0).then(|| "Sudah penuh".into()));
        format!(r#"<p>Volume {nama}: {}%</p><div class="ui-baris">{kurangi}{tambah}</div>"#, p * 10.0)
    };
    let saklar = |nama: &str, v: bool, f: &dyn Fn(&mut Setelan)| {
        format!(r#"<button type="button" class="ui-tombol ui-saklar" aria-pressed="{v}" data-aksi="{}">{nama}: {}</button>"#, esc(&tulis_aksi(&ubah(f))), if v { "nyala" } else { "mati" })
    };
    let pilih = |nama: &[&str], kini: u8, f: &dyn Fn(&mut Setelan, u8)| {
        let t: String = nama
            .iter()
            .enumerate()
            .map(|(i, n)| format!(r#"<button type="button" class="ui-tombol ui-saklar" aria-pressed="{}" data-aksi="{}">{n}</button>"#, i as u8 == kini, esc(&tulis_aksi(&ubah(&|b| f(b, i as u8))))))
            .collect();
        format!(r#"<div class="ui-baris">{t}</div>"#)
    };
    let bunyi = geser("musik", a.musik, &|b, v| b.musik = v) + &geser("bunyi", a.bunyi, &|b, v| b.bunyi = v);
    let lihat = saklar("Kurangi kilat", a.kurangi_kilat, &|b| b.kurangi_kilat ^= true)
        + &saklar("Kurangi guncangan", a.kurangi_guncang, &|b| b.kurangi_guncang ^= true)
        + &saklar("Teks besar", a.teks_besar, &|b| b.teks_besar ^= true)
        + &saklar("Pola unsur", a.pola_unsur, &|b| b.pola_unsur ^= true);
    let main = format!(
        "<p>Kesulitan</p>{}<p>Mutu gambar</p>{}",
        pilih(&["Santai", "Biasa", "Sulit"], a.kesulitan, &|b, v| b.kesulitan = v),
        pilih(&["Otomatis", "Rendah", "Sedang", "Tinggi"], a.mutu, &|b, v| b.mutu = v)
    );
    let simpan = format!(
        r#"{}<textarea id="ui-simpanan" class="ui-teks" rows="4" aria-label="Teks simpanan" placeholder="Tempel teks simpanan di sini"></textarea><details class="ui-lipat"><summary>Impor simpanan</summary><p>Kemajuan sekarang akan diganti.</p>{}</details><details class="ui-lipat"><summary>Hapus simpanan</summary><p>Semua naga dan kemajuan hilang dan tidak bisa dikembalikan.</p>{}</details>"#,
        tombol(AksiUi::Ekspor, "Ekspor simpanan"),
        tombol(AksiUi::Impor(String::new()), "Ya, impor"),
        tombol(AksiUi::Hapus, "Ya, hapus semuanya")
    );
    let mut isi = kartu("Suara", &bunyi) + &kartu("Tampilan", &lihat) + &kartu("Permainan", &main) + &kartu("Simpanan", &simpan);
    if s.tamat {
        let badan = format!(
            "<p>Lantai tertinggi {}. Gerhana {} dari 5.</p>{}{}",
            s.menara_tertinggi,
            s.gerhana,
            tombol(AksiUi::MulaiMenara, "Daki Menara Seribu Sayap"),
            boleh(AksiUi::MulaiGerhana, "Masuki Gerhana", if s.gerhana >= 5 { Some("Kelima Gerhana sudah kamu lalui".into()) } else { (s.misi_selesai.len() < MISI.len()).then(|| "Tamatkan cerita putaran ini dulu".into()) })
        );
        isi += &kartu("Sesudah tamat", &badan);
    }
    kisi(isi)
}

fn hasil(h: &HasilUi) -> String {
    let baris: String = h.baris.iter().map(|(k, v)| format!("<li><span>{}</span> <b>{}</b></li>", esc(k), esc(v))).collect();
    let naga = h.naga_baru.map_or(String::new(), |id| {
        let d = sb_isi::naga(id);
        format!(r#"<div class="ui-baru">{}<p>Naga baru: {}</p></div>"#, rupa(id), esc(d.nama))
    });
    // hanya pendakian Menara Seribu Sayap yang berakhir dengan hasil gagal
    let aksi = if h.gagal { tombol(AksiUi::MulaiMenara, "Coba lagi") + &tombol(AksiUi::Tutup, "Terbang bebas") } else { tombol(AksiUi::Tutup, "Lanjut terbang") };
    format!(
        r#"<div class="ui-bingkai ui-kecil{}" role="dialog" aria-modal="true"><div class="ui-isi"><h2>{}</h2><p>{}</p><ul class="ui-hadiah">{baris}</ul>{naga}<div class="ui-baris">{aksi}</div></div></div>"#,
        if h.gagal { " ui-gagal" } else { "" },
        esc(&h.judul),
        esc(&h.kalimat)
    )
}

/// Seluruh menu untuk satu layar; kosong bila tidak ada menu.
pub fn html(l: &LayarUi, s: &Simpanan, misi_kini: Option<u8>, detik: f64) -> String {
    let (judul, tab, isi) = match l {
        LayarUi::Tidak => return String::new(),
        LayarUi::Hasil(h) => return hasil(h),
        LayarUi::ApiUnggun(v) => {
            let daftar: String = v.iter().map(|t| format!("<li>{}</li>", esc(t))).collect();
            let daftar = if daftar.is_empty() { "<p>Naga tidur dengan tenang.</p>".into() } else { format!("<p>Sedikit lagi:</p><ul>{daftar}</ul>") };
            return format!(
                r#"<div class="ui-bingkai ui-kecil" role="dialog" aria-modal="true"><div class="ui-isi"><h2>Api unggun</h2>{daftar}{}</div></div>"#,
                tombol(AksiUi::Tutup, "Lanjut terbang")
            );
        }
        LayarUi::Peta => ("Peta Arunika", LayarUi::Peta, peta(s)),
        LayarUi::Misi => ("Misi", LayarUi::Misi, misi(s, misi_kini)),
        LayarUi::Formasi => ("Formasi", LayarUi::Formasi, formasi(s)),
        LayarUi::Kandang(id) => ("Kandang", LayarUi::Formasi, kandang(s, *id)),
        LayarUi::Desa => ("Desa", LayarUi::Desa, desa(s, detik)),
        LayarUi::Harian => ("Harian", LayarUi::Harian, harian(s)),
        LayarUi::Album => ("Album Lontar", LayarUi::Album, album(s)),
        LayarUi::Setelan => ("Setelan", LayarUi::Setelan, setelan(s)),
    };
    let tab: String = [
        (LayarUi::Peta, "Peta"),
        (LayarUi::Misi, "Misi"),
        (LayarUi::Formasi, "Formasi"),
        (LayarUi::Desa, "Desa"),
        (LayarUi::Harian, "Harian"),
        (LayarUi::Album, "Album"),
        (LayarUi::Setelan, "Setelan"),
    ]
    .into_iter()
    .map(|(t, n)| {
        let kini = if t == tab { r#" aria-current="page""# } else { "" };
        format!(r#"<button type="button" class="ui-tab"{kini} data-aksi="{}">{n}</button>"#, tulis_aksi(&AksiUi::Buka(t)))
    })
    .collect();
    format!(
        r#"<div class="ui-bingkai" role="dialog" aria-modal="true" aria-label="{judul}"><header class="ui-kepala"><h2>{judul}</h2><p>{} Sisik</p>{}</header><nav class="ui-tabs">{tab}</nav><div class="ui-isi">{isi}{}</div></div>"#,
        s.sisik,
        tombol(AksiUi::Tutup, "Tutup"),
        tombol(AksiUi::Buka(LayarUi::ApiUnggun(vec![])), "Istirahat di api unggun")
    )
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::aksi::baca_aksi;
    use sb_kontrak::simpan::{Jelajah, Telur};

    fn penuh() -> Simpanan {
        Simpanan {
            naga: (0..NAGA.len() as u8 + 1).map(|id| NagaPunya { id, level: 40, ikatan: 5, tahap: id % 3, pusaka: [Some(0), None, Some(200)], ..Default::default() }).collect(),
            formasi: [Some(0), Some(1), None],
            sisik: 99_999,
            inti: [9; 8],
            misi_selesai: (0..MISI.len() as u8).collect(),
            pulau_terbuka: 6,
            titik: vec![100, 201, 60_601],
            bangunan: [3, 1, 0, 2, 0, 0, 0, 0],
            pusaka: vec![0, 250],
            poin: 3,
            telur: vec![Telur { naga: 1, corak: 0, sisa: 2000.0 }],
            jelajah: vec![Jelajah { naga: 2, mulai: 0.0, jam: 2 }],
            kartu: vec![0, 99],
            album_musuh: u32::MAX,
            album_ulti: u64::MAX,
            tamat: true,
            ..Default::default()
        }
    }

    fn seimbang(h: &str) {
        let mut tumpuk = vec![];
        for potong in h.split('<').skip(1) {
            let Some((dalam, _)) = potong.split_once('>') else { panic!("tag terbuka: {potong}") };
            if let Some(n) = dalam.strip_prefix('/') {
                assert_eq!(tumpuk.pop(), Some(n.to_string()), "{h}");
            } else if !dalam.ends_with('/') {
                tumpuk.push(dalam.split_whitespace().next().unwrap().to_string());
            }
        }
        assert!(tumpuk.is_empty(), "{tumpuk:?}");
    }

    fn semua() -> Vec<LayarUi> {
        let hasil = HasilUi { judul: "<b>".into(), kalimat: "a\"b".into(), baris: vec![("Sisik".into(), "+1".into())], naga_baru: Some(0), gagal: true };
        vec![
            LayarUi::Peta, LayarUi::Misi, LayarUi::Formasi, LayarUi::Kandang(0), LayarUi::Kandang(23), LayarUi::Desa, LayarUi::Harian, LayarUi::Album,
            LayarUi::Setelan, LayarUi::ApiUnggun(vec![]), LayarUi::ApiUnggun(vec!["<img>".into()]), LayarUi::Hasil(hasil),
        ]
    }

    #[test]
    fn setiap_layar_seimbang_dan_aksinya_terbaca() {
        for s in [Simpanan::default(), Simpanan { naga: vec![], formasi: [None; 3], ..Default::default() }, penuh()] {
            for l in semua() {
                let h = html(&l, &s, Some(0), 10.0);
                seimbang(&h);
                for a in h.split("data-aksi=\"").skip(1) {
                    let a = a.split('"').next().unwrap().replace("&amp;", "&");
                    assert!(baca_aksi(&a).is_some(), "{a}");
                }
                assert!(!h.contains("<img>") && !h.contains("<b><"), "{h}");
            }
        }
        assert!(html(&LayarUi::Tidak, &penuh(), None, 0.0).is_empty());
    }

    #[test]
    fn tombol_mati_menjelaskan_alasannya() {
        let h = html(&LayarUi::Desa, &Simpanan { sisik: 60, ..Default::default() }, None, 0.0);
        for harga in [BANGUNAN[0].harga[0], PUSAKA[0].harga] {
            assert!(harga <= 60 || h.contains(&format!("Kurang {} Sisik", harga - 60)), "{h}");
        }
        assert!(!html(&LayarUi::Setelan, &Simpanan::default(), None, 0.0).contains("Menara"));
    }

    /// Semua hitungan di Peta harus bisa mencapai penuh, dan tidak pernah lebih dari penuh.
    #[test]
    fn hitungan_peta_bisa_tuntas() {
        let mut s = Simpanan { naga: (0..NAGA.len() as u8).map(|id| NagaPunya { id, ..Default::default() }).collect(), misi_selesai: (0..MISI.len() as u8).collect(), ..Default::default() };
        for p in 0..PULAU.len() as u8 {
            let kosong = rincian(&Simpanan::default(), p);
            assert!(kosong.iter().all(|r| r.1 == 0), "{kosong:?}");
            for (jenis, n) in [(JenisTitik::Menara, 8), (JenisTitik::Peti, 15), (JenisTitik::Teka, 5)] {
                s.titik.extend((0..n).map(|i| sb_kontrak::simpan::kode_titik(p, jenis, i)));
            }
            s.rekor.extend((0..4).map(|i| (sb_kontrak::simpan::kode_titik(p, JenisTitik::Balapan, i), 30.0)));
        }
        for p in 0..PULAU.len() as u8 {
            let r = rincian(&s, p);
            assert!(r.iter().all(|r| r.1 == r.2), "pulau {p}: {r:?}");
        }
    }

    #[test]
    fn coba_lagi_sesudah_menara_mendaki_menara() {
        let h = html(&LayarUi::Hasil(HasilUi { gagal: true, ..Default::default() }), &Simpanan::default(), Some(3), 0.0);
        assert!(h.contains("data-aksi=\"menara\"") && !h.contains("data-aksi=\"ulangi\""), "{h}");
    }

    #[test]
    fn teks_naga_di_escape() {
        assert_eq!(esc("<a href='x'>&\""), "&lt;a href=&#39;x&#39;&gt;&amp;&quot;");
    }
}
