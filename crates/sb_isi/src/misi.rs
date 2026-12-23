//! 42 misi utama, enam per pulau.
use sb_kontrak::Unsur::{self, *};
use sb_kontrak::isi::JenisMusuh::*;
use sb_kontrak::isi::JenisTitik::{Arena, Desa, Menara, Peti, Sarang, SarangNaga, Teka, Warga};
use sb_kontrak::isi::*;

type M = &'static [(JenisMusuh, u8)];
type S = &'static str;

const fn u(siapa: Tokoh, teks: S) -> Ucap {
    Ucap { siapa, teks }
}
const fn n(t: S) -> Ucap {
    u(Tokoh::Pencerita, t)
}
const fn me(t: S) -> Ucap {
    u(Tokoh::Pemain, t)
}
const fn w(t: S) -> Ucap {
    u(Tokoh::Wulan, t)
}
const fn r(t: S) -> Ucap {
    u(Tokoh::Raka, t)
}
const fn tp(t: S) -> Ucap {
    u(Tokoh::Topeng, t)
}
const fn kl(t: S) -> Ucap {
    u(Tokoh::Kala, t)
}
const fn gr(t: S) -> Ucap {
    u(Tokoh::Gerhana, t)
}
const fn x(nama: S, t: S) -> Ucap {
    u(Tokoh::Warga(nama), t)
}

const fn ke(di: Tempat, teks: S) -> Tujuan {
    Tujuan::Ke { di, teks }
}
const fn kalah(di: Tempat, musuh: M, teks: S) -> Tujuan {
    Tujuan::Kalahkan { di, musuh, teks }
}
const fn kumpul(di: Tempat, jumlah: u8, detik: f32, teks: S) -> Tujuan {
    Tujuan::Kumpul { di, jumlah, detik, teks }
}
const fn gerbang(nomor: u8, detik: f32, teks: S) -> Tujuan {
    Tujuan::Gerbang { nomor, detik, teks }
}
const fn kawal(dari: Tempat, ke: Tempat, musuh: M, teks: S) -> Tujuan {
    Tujuan::Kawal { dari, ke, musuh, teks }
}
const fn tahan(di: Tempat, detik: f32, musuh: M, teks: S) -> Tujuan {
    Tujuan::Pertahankan { di, detik, musuh, teks }
}
const fn kejar(dari: Tempat, detik: f32, teks: S) -> Tujuan {
    Tujuan::Kejar { dari, detik, teks }
}
const fn gelap(ke: Tempat, detik: f32, teks: S) -> Tujuan {
    Tujuan::Gelap { ke, detik, teks }
}
const fn jemput(nomor: u8, siapa: S, teks: S) -> Tujuan {
    Tujuan::Jemput { nomor, siapa, teks }
}
const fn bos(bos: u8, teks: S) -> Tujuan {
    Tujuan::Bos { bos, teks }
}

const fn h(xp: u32, sisik: u32) -> Hadiah {
    Hadiah { xp, sisik, inti: None, naga: None, pusaka: None }
}
const fn hi(xp: u32, sisik: u32, inti: Unsur) -> Hadiah {
    Hadiah { inti: Some(inti), ..h(xp, sisik) }
}
const fn hn(mut a: Hadiah, naga: u8) -> Hadiah {
    a.naga = Some(naga);
    a
}
const fn hp(mut a: Hadiah, pusaka: u8) -> Hadiah {
    a.pusaka = Some(pusaka);
    a
}

macro_rules! misi {
    ($($pulau:literal, $nama:literal, $ringkas:literal, $hadiah:expr,
       buka [$($buka:expr),*], langkah [$($tujuan:expr => [$($sela:expr),*]),*], tutup [$($tutup:expr),*];)*) => {
        pub static MISI: &[DataMisi] = &[$(DataMisi {
            pulau: $pulau, nama: $nama, ringkas: $ringkas, buka: &[$($buka),*], tujuan: &[$($tujuan),*],
            sela: &[$(&[$($sela),*]),*], tutup: &[$($tutup),*], hadiah: $hadiah,
        }),*];
    };
}

misi! {
    // Arunika
    0, "Sayap Pertama", "Bara memilihmu pada pagi yang tidak terbit.", h(150, 60),
        buka [n("Pagi ini matahari terlambat. Ayam desa bingung mau berkokok."), w("Bara sudah memilihmu. Jangan tanya kenapa, ia juga suka kaus kaki bau.")],
        langkah [
            ke((Menara, 0), "Terbang ke menara lentera terdekat") => [w("Kepak pelan saja. Sawahnya tidak akan lari.")],
            kumpul((Desa, 0), 5, 0.0, "Kumpulkan 5 lentera di atas desa") => [me("Lentera-lentera ini lepas semua."), w("Bawa pulang. Tiap lentera ada yang menunggu.")],
            jemput(0, "Pak Darmo", "Jemput Pak Darmo di dermaga") => [x("Pak Darmo", "Saya menunggu dari sore. Eh, ini sore atau pagi?")]
        ],
        tutup [x("Pak Darmo", "Dulu ada anak yang menyalakan lentera di sini. Siapa yang menjemputnya, ya?"), w("Ayo makan dulu. Pertanyaan berat tidak enak dipikir lapar.")];
    0, "Bayang di Pematang", "Sesuatu yang dingin merayap di sawah.", h(210, 68),
        buka [w("Ada yang gelap dan dingin di pematang. Bara tidak suka dingin.")],
        langkah [
            kalah((Arena, 0), &[(Bayang, 6)], "Usir Bayang dari pematang") => [me("Mereka dingin sekali!"), w("Semburkan api. Bayang embun paling takut kehangatan.")],
            gerbang(0, 90.0, "Lewati gerbang di sepanjang sungai") => [w("Latihan menikung. Kalau basah, jangan bilang aku yang suruh.")],
            tahan((Desa, 0), 45.0, &[(Bayang, 8)], "Pertahankan lumbung desa") => [x("Bu Sari", "Padinya jangan sampai beku! Itu jatah setahun.")]
        ],
        tutup [x("Bu Sari", "Terima kasih. Ini ubi rebus, satu untukmu, tiga untuk nagamu.")];
    0, "Kristal yang Dirampas", "Kristal cahaya desa diincar.", hi(270, 76, Es),
        buka [w("Kristal di menara itu satu-satunya matahari kecil kita. Jaga baik-baik.")],
        langkah [
            kawal((Menara, 1), (Desa, 0), &[(Bayang, 6), (Kembar, 2)], "Kawal lentera kristal ke desa") => [w("Kembar itu harus jatuh hampir bersamaan. Mereka manja.")],
            kejar((Arena, 1), 30.0, "Kejar penunggang asing bertopeng") => [me("Hei! Kembalikan!"), tp("Kamu lambat. Lampu yang lambat padam duluan.")],
            ke((Teka, 0), "Periksa lentera tua di tepi sungai") => [n("Di lentera itu tergores tulisan kecil: siapa yang menjemputmu?")]
        ],
        tutup [w("Tulisan itu... sudah lama sekali aku tidak membacanya."), me("Nenek kenal?"), w("Nanti. Kalau aku sudah berani.")];
    0, "Kunang di Malam Panjang", "Gelap makin pekat, warga butuh jalan pulang.", h(330, 84),
        buka [x("Bu Sari", "Anak saya belum pulang dari ladang. Gelapnya tidak wajar.")],
        langkah [
            gelap((Warga, 1), 75.0, "Cari jalan ke ladang sebelum cahayamu habis") => [w("Singgahi lentera. Bekal cahaya jangan dihemat sampai habis.")],
            jemput(1, "Danu", "Jemput Danu di ladang") => [x("Danu", "Aku tidak takut. Cuma celanaku yang basah. Kena embun!")],
            kalah((Arena, 2), &[(Bayang, 6), (Pelontar, 2)], "Bereskan penembak di bukit") => [w("Pelontar menembak dari darat. Menukiklah, lalu naik lagi.")],
            kumpul((Warga, 1), 8, 60.0, "Kumpulkan 8 lentera untuk jalan pulang") => [x("Danu", "Kalau lenteranya berderet begini, Ibu pasti lihat.")]
        ],
        tutup [x("Bu Sari", "Danu pulang. Malam ini lampu kami nyalakan dua.")];
    0, "Suara di Beringin", "Ada tangisan dari pohon tua.", h(390, 92),
        buka [n("Beringin tua di ujung desa mengerang. Daunnya jatuh tanpa angin.")],
        langkah [
            ke((Menara, 2), "Intai beringin dari menara timur") => [me("Ada yang menyala hijau di dalam akarnya."), w("Itu naga. Ia terjebak.")],
            kalah((Arena, 3), &[(Bayang, 8), (Kembar, 4)], "Putus kepungan di sekitar akar") => [w("Jatuhkan kembar berpasangan. Sabar sedikit.")],
            tahan((Menara, 2), 60.0, &[(Bayang, 8), (Pelontar, 3)], "Jaga menara sampai menyala") => [x("Pak Darmo", "Saya bantu doa dari bawah. Mendayung sudah tidak kuat.")]
        ],
        tutup [w("Besok kita bebaskan dia. Malam ini tidur. Ya, kamu juga, Bara.")];
    0, "Akar Murka", "Bebaskan naga yang terjebak di beringin.", hn(hi(450, 100, Es), 19),
        buka [w("Pohonnya tidak jahat. Ia cuma kedinginan dan marah.")],
        langkah [
            kumpul((Sarang, 0), 6, 0.0, "Kumpulkan lentera penghangat akar") => [me("Akarnya bergerak sendiri!")],
            bos(0, "Tenangkan Akar Murka") => [w("Bakar gelapnya, bukan pohonnya.")],
            ke((Desa, 0), "Antar naga baru pulang ke desa") => [n("Di tanduk naga itu tumbuh tunas. Namanya Rimba.")]
        ],
        tutup [w("Orang bertopeng itu lari ke gurun. Kejar, tapi sarapan dulu."), me("Nek, siapa anak penyala lentera itu?"), w("Namanya Raka. Tiap senja ia menyalakan semuanya, supaya kami tahu jalan pulang."), w("Kami pulang. Tidak ada yang menengok ke belakang.")];

    // Gurun Kencana
    1, "Pasir yang Panas", "Belajar menunggang arus naik di ngarai.", h(510, 108),
        buka [n("Gurun Kencana. Siang malam sama gelapnya, tapi pasirnya masih hangat.")],
        langkah [
            gerbang(0, 85.0, "Tembus gerbang di celah ngarai") => [w("Cari udara panas. Sayapmu akan diangkat gratis.")],
            ke((Menara, 0), "Nyalakan menara di atas tebing") => [me("Dari sini kelihatan atap candi di bawah pasir.")],
            kalah((Arena, 0), &[(Bayang, 6), (Kawanan, 2)], "Halau kawanan abu berpetir") => [w("Rimba kuat melawan petir. Kalau sudah kamu bawa, pakai.")]
        ],
        tutup [x("Mbah Seno", "Siapa kalian? Saya penjaga candi. Candi yang mana, saya lupa.")];
    1, "Penjaga yang Lupa", "Bantu Mbah Seno mengingat.", h(570, 116),
        buka [x("Mbah Seno", "Saya menjaga sesuatu. Atau seseorang. Pokoknya penting.")],
        langkah [
            jemput(0, "Mbah Seno", "Temui Mbah Seno di mulut candi") => [x("Mbah Seno", "Naik naga? Seumur hidup belum. Seingat saya.")],
            kumpul((Peti, 2), 7, 75.0, "Kumpulkan 7 lentera kenangan") => [x("Mbah Seno", "Lentera biru itu... punya istri saya. Saya ingat baunya.")],
            tahan((Teka, 0), 50.0, &[(Bayang, 6), (Perisai, 2)], "Jaga arca selagi Mbah membaca") => [w("Perisai batu hanya terbuka dari belakang. Putari.")],
            kawal((Teka, 0), (Warga, 0), &[(Kawanan, 2), (Pelontar, 2)], "Antar lentera besar ke candi") => [x("Mbah Seno", "Pelan-pelan. Kenangan tidak boleh tumpah.")]
        ],
        tutup [x("Mbah Seno", "Minyak pelitanya sudah lama habis. Jadi saya bakar ingatan saya. Satu malam, satu nama."), x("Mbah Seno", "Yang ini masih ada. Saya menunggu orang yang berjanji kembali sebelum lampu habis.")];
    1, "Selalu Selangkah di Depan", "Penunggang Topeng mengincar kristal candi.", hp(hi(630, 124, Petir), 0),
        buka [tp("Terlambat lagi. Aku sampai duluan, seperti biasa.")],
        langkah [
            kejar((Menara, 1), 35.0, "Tempel terus Penunggang Topeng") => [tp("Siapa yang mengajarimu terbang? Nenek tua itu?")],
            kalah((Arena, 1), &[(Kembar, 4), (Pelontar, 3)], "Tumbangkan anak buah bayangannya") => [me("Dia kabur lewat celah sempit!")],
            gerbang(1, 80.0, "Susul lewat gerbang badai pasir") => [w("Jangan balas omongannya. Balas dengan sayap.")]
        ],
        tutup [tp("Simpan sisa lampumu. Tidak akan ada yang datang menjemput."), w("Cara bicaranya... tidak. Tidak mungkin.")];
    1, "Badai Bermuatan", "Candi terkubur harus digali sebelum badai.", h(690, 132),
        buka [x("Mbah Seno", "Kalau langit berderik begini, masuk rumah. Sayang rumahnya terkubur.")],
        langkah [
            gelap((Warga, 1), 80.0, "Tembus badai menuju tenda penggali") => [w("Lampu ke lampu. Jangan sok berani di tengah pasir.")],
            jemput(1, "Ratri", "Jemput Ratri si penggali") => [x("Ratri", "Akhirnya! Saya sudah menghitung pasir sampai tujuh ribu.")],
            kalah((Arena, 2), &[(Perisai, 3), (Kawanan, 3)], "Bersihkan reruntuhan dari musuh") => [x("Ratri", "Itu sumur naga! Tolong jangan diinjak perisai batu.")],
            ke((SarangNaga, 0), "Tengok sarang naga di ujung ngarai") => [n("Di dalamnya terdengar gamelan pelan. Ada yang masih setia berlatih.")]
        ],
        tutup [x("Ratri", "Candinya kelihatan! Besok kita bangunkan.")];
    1, "Bangunkan Candi", "Nyalakan pelita candi agar penjaganya bangun.", h(750, 140),
        buka [w("Candi itu rumah naga batu. Ia tidur karena tidak ada yang memanggil.")],
        langkah [
            kumpul((Teka, 1), 9, 70.0, "Nyalakan 9 pelita pelataran candi") => [x("Mbah Seno", "Urutannya... kiri dulu. Eh, pokoknya nyalakan.")],
            tahan((Menara, 2), 65.0, &[(Bayang, 8), (Perisai, 3)], "Lindungi menara candi") => [x("Ratri", "Lantainya bergetar. Semoga itu dengkur, bukan runtuh.")],
            kawal((Menara, 2), (Sarang, 0), &[(Kawanan, 3), (Pelontar, 3)], "Bawa lentera ke gerbang dalam") => [me("Ada suara menggeram di bawah kita.")]
        ],
        tutup [x("Mbah Seno", "Yang bangun duluan bukan penjaganya. Waduh.")];
    1, "Watu Murka", "Raksasa batu harus ditenangkan.", hn(hi(810, 148, Petir), 18),
        buka [n("Pasir terbelah. Sebongkah gunung berdiri dan tidak senang dibangunkan.")],
        langkah [
            kalah((Arena, 3), &[(Perisai, 4), (Kembar, 4)], "Singkirkan pengawal batu") => [w("Putari, pukul punggungnya.")],
            bos(1, "Tenangkan Watu Murka") => [x("Mbah Seno", "Matanya! Itu mata yang saya jaga dulu!")],
            jemput(0, "Mbah Seno", "Antar Mbah Seno kepada naganya") => [x("Mbah Seno", "Watu... maaf, saya lama sekali.")]
        ],
        tutup [x("Mbah Seno", "Tinggal nama istri saya yang belum saya bakar. Untung kalian datang."), x("Mbah Seno", "Dia yang saya jaga. Dia juga yang menjaga saya."), w("Si Topeng ke laut. Bawa jaket.")];

    // Laut Segara
    2, "Isyarat Lampu", "Ada lampu berkedip di tengah laut.", h(870, 156),
        buka [n("Di Laut Segara ada lampu berkedip. Tiga kali pendek, lalu diam.")],
        langkah [
            ke((Menara, 0), "Terbang ke mercusuar karang") => [w("Itu sandi pelaut. Artinya: kami masih di sini.")],
            kalah((Arena, 0), &[(Ubur, 4), (Penyelam, 2)], "Usir ubur petir dari perairan") => [w("Kilat menang lawan air. Cari sarangnya.")],
            jemput(0, "Jurumudi Lasmi", "Jemput Jurumudi Lasmi di karang") => [x("Lasmi", "Saya mengirim isyarat tiap malam. Kapalnya tenggelam, tugasnya belum.")]
        ],
        tutup [x("Lasmi", "Masih ada awak lain. Tolong, jangan berhenti mencari.")];
    2, "Armada Kecil", "Kawal perahu lentera melewati karang.", h(930, 164),
        buka [x("Lasmi", "Perahu-perahu kami mau pulang, tapi langitnya penuh bayang.")],
        langkah [
            kawal((Warga, 0), (Desa, 0), &[(Penyelam, 4), (Bayang, 6)], "Kawal lampu perahu ke pelabuhan") => [w("Penyelam turun dari arah silau. Dengarkan siulnya.")],
            gerbang(0, 80.0, "Pandu jalan lewat gerbang karang") => [me("Ombaknya tinggi sekali."), w("Menyelamlah kalau perlu. Jangan lupa napas.")],
            kalah((Arena, 1), &[(Pengikat, 3), (Kawanan, 3)], "Putus rantai para Pengikat") => [x("Lasmi", "Rantai itu menarik jangkar kami ke dasar!")]
        ],
        tutup [x("Pak Juned", "Saya koki kapal. Sup saya tumpah, tapi saya selamat.")];
    2, "Kapal Karam", "Sesuatu yang hangat ada di perut kapal.", hp(hi(990, 172, Air), 1),
        buka [x("Pak Juned", "Di palka ada yang hangat. Saya kira panci saya.")],
        langkah [
            gelap((Peti, 4), 85.0, "Masuki bangkai kapal yang gelap") => [w("Singgahi lentera. Di sana gelapnya tebal.")],
            kumpul((Peti, 4), 8, 0.0, "Kumpulkan lentera di sekitar telur") => [me("Telur! Hangat sekali. Di sampingnya ada lentera tua."), w("Lentera itu... huruf R di bawahnya.")],
            tahan((Peti, 4), 60.0, &[(Ubur, 4), (Pengikat, 3)], "Lindungi telur dari rampasan") => [tp("Telur itu butuh cahaya. Lampumu bahkan tidak cukup untukmu.")],
            jemput(1, "Pak Juned", "Bawa Pak Juned dan telurnya naik") => [x("Pak Juned", "Saya pegang telurnya. Tenang, saya tidak akan menggorengnya.")]
        ],
        tutup [w("Jaga telur itu. Lentera di sampingnya kusimpan dulu.")];
    2, "Balapan Mercusuar", "Nyalakan mercusuar sebelum badai.", h(1050, 180),
        buka [x("Lasmi", "Badai datang. Kalau mercusuar mati, yang lain tersesat.")],
        langkah [
            gerbang(2, 75.0, "Balap badai lewat gerbang ombak") => [w("Tukik untuk kencang, naik untuk napas.")],
            tahan((Menara, 2), 60.0, &[(Penyelam, 4), (Pelontar, 3)], "Pertahankan mercusuar utara") => [x("Lasmi", "Putar lampunya! Biar yang jauh tahu kita ada.")],
            kalah((Arena, 2), &[(Ubur, 6), (Kawanan, 3)], "Sapu bersih ubur di teluk") => [me("Laut ini tidak habis-habis.")],
            ke((SarangNaga, 1), "Singgah di sarang naga karang") => [n("Seekor naga besar pura-pura jadi pulau. Ikan-ikan percaya.")]
        ],
        tutup [x("Lasmi", "Tiga lampu membalas dari jauh. Mereka masih hidup.")];
    2, "Awak Terakhir", "Jemput awak yang masih mengirim isyarat.", h(1110, 188),
        buka [w("Segara, naga ombak, dulu pengantar pelaut. Ia hilang bersama kapal itu.")],
        langkah [
            kejar((Menara, 3), 40.0, "Ikuti Penunggang Topeng di antara karang") => [tp("Kenapa repot? Tidak semua yang menunggu dijemput.")],
            jemput(2, "Kelasi Bimo", "Jemput Kelasi Bimo di tebing") => [x("Bimo", "Sekocinya kurang satu kursi. Bu Lasmi yang turun. Jangan bilang saya cerita."), x("Bimo", "Oh ya, orang bertopeng tadi melempar roti ke saya. Aneh, kan?")],
            kawal((Warga, 2), (Sarang, 0), &[(Pengikat, 3), (Penyelam, 4)], "Antar lentera ke pusaran besar") => [x("Bimo", "Hati-hati. Pusarannya punya lengan.")]
        ],
        tutup [me("Si Topeng tidak sejahat kelihatannya?"), w("Orang yang kesepian sering galak duluan.")];
    2, "Penelan Kapal", "Gurita sebesar pulau menahan naga ombak.", hn(hi(1170, 196, Air), 21),
        buka [x("Lasmi", "Itu dia. Yang menelan kapal kami, mungkin juga jam tangan saya.")],
        langkah [
            kumpul((Sarang, 0), 8, 75.0, "Terangi permukaan agar ia muncul") => [me("Laut di bawah kita bergerak.")],
            bos(2, "Kalahkan Penelan Kapal") => [w("Lengannya dulu, baru matanya.")],
            ke((Desa, 0), "Antar Segara ke pelabuhan") => [x("Bimo", "Segara! Kamu gemukan. Makan apa di dalam sana?"), x("Lasmi", "Tiga puluh hari ia menahan kapal kami dengan punggungnya, supaya palkanya tetap berisi udara.")]
        ],
        tutup [x("Lasmi", "Semua awak sudah pulang. Lampu boleh dimatikan... besok saja."), w("Utara dingin. Telurnya kita bawa, biar kupeluk.")];

    // Himawan
    3, "Nyanyian di Lereng", "Ada lagu yang bergema tanpa penyanyi.", h(1230, 204),
        buka [n("Himawan. Aurora menari, dan ada lagu yang tidak selesai-selesai.")],
        langkah [
            kumpul((Menara, 0), 7, 0.0, "Kumpulkan lentera yang membawa gema") => [me("Lagunya lagu tidur."), w("Ada yang menyanyi supaya tidak ketiduran di salju.")],
            kalah((Arena, 0), &[(Ranjau, 5), (Bayang, 8)], "Ledakkan ranjau es di jalur") => [w("Tembak ranjaunya dari jauh. Jangan dicium.")],
            jemput(0, "Sekar", "Jemput Sekar sang pendaki") => [x("Sekar", "Saya terus bernyanyi. Kalau diam, takut tidak ada yang tahu saya di sini.")]
        ],
        tutup [x("Sekar", "Teman saya Wira masih di atas. Ia hafal bait kedua.")];
    3, "Telur Retak", "Telur dari laut mulai bergerak.", h(1290, 212),
        buka [w("Telurnya retak! Cepat, ia butuh tempat hangat.")],
        langkah [
            kawal((Desa, 0), (Teka, 0), &[(Penyelam, 4), (Kembar, 4)], "Kawal telur ke gua hangat") => [w("Pelan. Ini bukan barang pecah belah. Eh, ternyata iya.")],
            tahan((Teka, 0), 70.0, &[(Perisai, 4), (Penyanyi, 2)], "Jaga gua sampai telur menetas") => [w("Jatuhkan Penyanyi dulu. Ia menguatkan yang lain.")],
            ke((Menara, 1), "Panggil cahaya dari menara puncak") => [n("Cangkangnya pecah. Seekor anak naga menguap, lalu memilih pangkuanmu.")]
        ],
        tutup [me("Warnanya seperti langit sore."), w("Kalau begitu namanya Senja. Raka juga suka langit sore.")];
    3, "Tamu di Malam Aurora", "Kala Gelap datang, tetapi ada yang aneh.", hp(hi(1350, 220, Es), 2),
        buka [n("Aurora padam separuh. Sayap sebesar awan lewat di atas gua.")],
        langkah [
            kejar((Teka, 0), 40.0, "Bayangi sosok hitam di balik awan") => [kl("...pulang... sudah... malam..."), me("Ia tidak menyerang Senja. Ia cuma melihatnya.")],
            kalah((Arena, 1), &[(Penyanyi, 2), (Pengikat, 4), (Bayang, 6)], "Halau bayang yang mengekorinya") => [tp("Jangan sakiti dia! Maksudku... dia buruanku.")],
            jemput(1, "Wira", "Jemput Wira di celah es") => [x("Wira", "Jaket saya? Dipakai Nala. Saya masih punya api unggun."), x("Wira", "Naga hitam itu yang meniupnya supaya tetap menyala. Tiap ia meniup, satu sisiknya padam.")]
        ],
        tutup [w("Penjahat mana yang menjaga api unggun orang?")];
    3, "Raungan yang Membuka Jalan", "Gema nagamu memecah dinding es.", h(1410, 228),
        buka [x("Wira", "Jalan turun tertutup es. Sekar bilang, coba diteriaki saja.")],
        langkah [
            gerbang(1, 80.0, "Lintasi gerbang sebelum longsor") => [w("Raung sekali, lalu lari. Gunung tidak suka dibentak.")],
            gelap((Peti, 6), 90.0, "Telusuri gua panjang di bawah danau") => [me("Senja menyala sendiri. Kecil, tapi cukup.")],
            kumpul((Peti, 6), 8, 70.0, "Selamatkan 8 lentera dari es") => [x("Sekar", "Itu lentera rombongan kami. Masih ada yang berkedip.")],
            kalah((Arena, 2), &[(Perisai, 4), (Ranjau, 5), (Penyelam, 3)], "Buka jalur dari penghadang") => [w("Api Bara paling ampuh di sini.")]
        ],
        tutup [x("Sekar", "Kami bisa turun. Lagunya boleh berhenti sekarang.")];
    3, "Konser yang Dingin", "Gema lagu dicuri makhluk es.", h(1470, 236),
        buka [x("Sekar", "Lagu kami dipakai sesuatu di danau. Nadanya salah semua.")],
        langkah [
            tahan((Menara, 2), 70.0, &[(Penyanyi, 3), (Kembar, 4)], "Pertahankan menara gema") => [w("Dengarkan iramanya. Bergerak di sela ketukan.")],
            ke((SarangNaga, 0), "Temui naga embun di air terjun beku") => [n("Ia menoleh, mengibas, dan seluruh tebing berkilau.")],
            kalah((Arena, 3), &[(Pengikat, 4), (Penyanyi, 3)], "Bungkam paduan suara bayangan") => [x("Wira", "Fals. Terlalu fals. Tolong hentikan mereka.")],
            kawal((Menara, 2), (Sarang, 0), &[(Penyelam, 5), (Ranjau, 4)], "Bawa lentera lagu ke danau beku") => [me("Esnya retak mengikuti irama.")]
        ],
        tutup [x("Sekar", "Di bawah sana yang bernyanyi. Kedengarannya kesepian.")];
    3, "Kidung Beku", "Nyanyikan jalan pulang bagi makhluk es.", hn(hi(1530, 244, Es), 3),
        buka [w("Ia bernyanyi karena menunggu jawaban. Jawab dengan api dan nyali.")],
        langkah [
            gerbang(3, 75.0, "Susuri gerbang irama di atas danau") => [x("Sekar", "Satu, dua, tiga... sekarang!")],
            bos(3, "Akhiri Kidung Beku") => [w("Serangannya ikut irama. Hitung dalam hati.")],
            jemput(2, "Nala", "Jemput Nala yang tertidur di es") => [x("Nala", "Aku mimpi dijemput. Ternyata bukan mimpi.")]
        ],
        tutup [n("Naga truntum mengulang bait terakhir dengan suara serak. Namanya Beku."), w("Ke kawah. Senja kedinginan terus, itu bagus untuknya.")];

    // Kawah Geni
    4, "Tungku yang Tidak Padam", "Seorang pandai besi menunggu di lereng abu.", h(1590, 252),
        buka [n("Kawah Geni. Hujan abu turun, dan satu tungku menyala terus.")],
        langkah [
            gelap((Warga, 0), 85.0, "Ikuti cahaya tungku menembus abu") => [w("Air yang menang di sini. Jangan lupa Segara.")],
            jemput(0, "Empu Gada", "Temui Empu Gada di bengkelnya") => [x("Empu Gada", "Tungku ini kujaga supaya anakku lihat jalan. Sudah tiga puluh hari."), x("Empu Gada", "Arangnya habis minggu lalu. Semalam kubakar pintu rumah. Biar saja, toh menunggu orang masuk.")],
            kalah((Arena, 0), &[(Pelontar, 5), (Cermin, 2)], "Lindungi bengkel dari penembak") => [w("Cermin memantulkan peluru. Tabrak atau serang dari samping.")]
        ],
        tutup [x("Empu Gada", "Namanya Laras. Kalau ketemu, bilang nasinya masih hangat.")];
    4, "Jejak Laras", "Cari anak pandai besi di antara letusan.", hp(h(1650, 260), 3),
        buka [x("Empu Gada", "Ia pergi mencari batu api. Katanya sebentar.")],
        langkah [
            gerbang(0, 80.0, "Naiki letusan lewat gerbang kawah") => [w("Letusannya berjadwal. Hitung, lalu lompati.")],
            kumpul((Peti, 8), 8, 70.0, "Kumpulkan lentera jejak Laras") => [me("Ada gelang kecil di lentera ini.")],
            jemput(1, "Laras", "Jemput Laras di tepi kawah") => [x("Laras", "Orang bertopeng menarikku dari lahar. Tangannya melepuh, tapi tidak ia lepaskan."), x("Laras", "Lalu ia pergi tanpa pamit.")],
            kawal((Warga, 1), (Warga, 0), &[(Penyelam, 5), (Kawanan, 4)], "Antar Laras pulang ke tungku") => [x("Laras", "Bapak pasti pura-pura tidak menangis. Lihat saja.")]
        ],
        tutup [x("Empu Gada", "Aku tidak menangis. Ini abu.")];
    4, "Sekutu Bertopeng", "Penunggang Topeng menawarkan bantuan.", hi(1710, 268, Api),
        buka [tp("Musuh kita sama. Untuk hari ini saja.")],
        langkah [
            tahan((Menara, 1), 75.0, &[(Penelan, 2), (Perisai, 4)], "Jaga menara bersama si Topeng") => [w("Penelan Cahaya mematikan menara. Dahulukan dia."), tp("Kirimu kosong. Selalu begitu.")],
            kalah((Arena, 1), &[(Cermin, 3), (Penyanyi, 3)], "Jebol barisan di bibir kawah") => [tp("Dulu aku juga punya seseorang yang mengomeliku soal sayap kiri.")],
            kejar((Menara, 1), 45.0, "Kejar si Topeng yang membawa kabur kristal") => [me("Kamu menipuku!"), tp("Aku butuh ini. Ada yang berjanji mau menjemputku kalau kubawa.")]
        ],
        tutup [w("Siapa yang berjanji padanya? Itu yang membuatku takut.")];
    4, "Luka Lama", "Kala Gelap terlihat dari dekat.", h(1770, 276),
        buka [n("Di balik asap, naga hitam menjilati luka panjang di dadanya.")],
        langkah [
            ke((SarangNaga, 0), "Dekati gua tempat ia bersembunyi") => [kl("...dingin... di sini...")],
            kalah((Arena, 2), &[(Penelan, 3), (Ranjau, 6)], "Usir pemangsa cahaya dari lukanya") => [me("Mereka menggigiti cahayanya!")],
            kumpul((Teka, 2), 9, 75.0, "Kumpulkan lentera untuk menghangatkannya") => [kl("...Wu...lan..."), w("Ia menyebut namaku.")]
        ],
        tutup [w("Bukan. Tidak boleh. Nagaku sudah lama pergi. Aku sendiri yang melihatnya terbang ke matahari."), n("Nenek Wulan tidak bicara sampai malam.")];
    4, "Darah Kawah", "Kawah akan meletus besar.", h(1830, 284),
        buka [x("Empu Gada", "Gunungnya batuk-batuk. Itu bukan pertanda bagus.")],
        langkah [
            kawal((Warga, 0), (Desa, 0), &[(Pelontar, 5), (Penyelam, 5)], "Ungsikan lentera warga ke tempat aman") => [x("Laras", "Bawa juga palu Bapak. Ia tidak mau pergi tanpanya.")],
            gerbang(2, 75.0, "Balap aliran lahar lewat gerbang") => [me("Panas! Panas!"), w("Kalau bisa teriak, masih bisa terbang.")],
            tahan((Teka, 3), 75.0, &[(Perisai, 5), (Cermin, 3), (Kawanan, 3)], "Tahan penyerbu di sumbat kawah") => [x("Empu Gada", "Sedikit lagi! Sumbatnya hampir kutempa.")],
            gelap((Sarang, 0), 90.0, "Turun ke perut kawah yang berasap") => [n("Di dasar sana sepasang mata menunggu, merah dan marah.")]
        ],
        tutup [w("Itu Geni Ulo. Makan dulu sebelum melawan ular.")];
    4, "Geni Ulo", "Padamkan amarah ular api.", hn(hi(1890, 292, Api), 2),
        buka [w("Ia menelan api yang bukan miliknya. Makanya perutnya marah.")],
        langkah [
            kumpul((Sarang, 0), 8, 0.0, "Kumpulkan lentera pendingin di kawah") => [x("Laras", "Semangat! Nanti kubuatkan teh.")],
            bos(4, "Kalahkan Geni Ulo") => [w("Air. Banyak air.")],
            ke((Warga, 0), "Pulang ke bengkel Empu Gada") => [x("Empu Gada", "Naga gemuk ini tidur di tungkuku. Ambil saja, namanya Lahar.")]
        ],
        tutup [w("Kristalnya dibawa ke atas awan. Kala pasti di sana."), w("Kali ini aku ikut.")];

    // Langit Mega
    5, "Rel Angin", "Belajar menunggang arus jet.", h(1950, 300),
        buka [n("Langit Mega. Pulau-pulau melayang, dan angin lewat seperti kereta.")],
        langkah [
            gerbang(0, 70.0, "Naiki rel angin menembus gerbang") => [w("Masuk dari belakang arus. Jangan melawannya.")],
            kalah((Arena, 0), &[(PariInduk, 1), (Penyelam, 5)], "Tumbangkan Pari Induk") => [w("Induknya dulu, atau Bayang tidak habis-habis.")],
            ke((Menara, 0), "Nyalakan menara pulau teratas") => [me("Nek, Nenek pucat."), w("Umurku yang pucat, bukan aku.")]
        ],
        tutup [w("Aku turun di sini sebentar. Kalian lanjut. Jangan nakal.")];
    5, "Nenek Hilang", "Wulan pergi sendirian mencari naganya.", hp(h(2010, 308), 4),
        buka [n("Kursi Nenek Wulan kosong. Capingnya tertinggal."), me("Nenek!")],
        langkah [
            kumpul((Peti, 10), 8, 70.0, "Ikuti jejak lentera Nenek Wulan") => [me("Ini lentera dari dapurnya. Masih bau jahe.")],
            kalah((Arena, 1), &[(Ubur, 6), (Pengikat, 4)], "Terobos badai berantai") => [kl("...jangan... dekat... aku lapar...")],
            gelap((Warga, 0), 90.0, "Cari Nenek di dalam awan badai") => [w("Kalau kamu dengar ini, aku baik-baik saja. Cuma tersesat sedikit.")],
            jemput(0, "Nenek Wulan", "Jemput Nenek Wulan") => [w("Lama sekali. Aku sampai merajut satu kaus kaki.")]
        ],
        tutup [w("Kala Gelap itu Kala Fajar. Nagaku."), w("Waktu matahari sekarat, ia minta kutemani memberinya cahaya. Aku takut. Jadi aku pulang duluan."), me("Kita hentikan dia dulu, lalu minta maaf.")];
    5, "Armada Bayang", "Pertempuran besar di atas awan.", hi(2070, 316, Angin),
        buka [w("Es kuat melawan angin. Bawa yang dingin-dingin.")],
        langkah [
            tahan((Menara, 1), 80.0, &[(PariInduk, 1), (Kembar, 6), (Penyanyi, 3)], "Pertahankan menara dari armada") => [x("Empu Gada", "Kiriman zirah! Pas atau tidak, pakai saja.")],
            kejar((Menara, 1), 45.0, "Buntuti si Topeng menuju inti badai") => [tp("Dia tidak akan datang, ya? Yang menjanjikan itu."), me("Aku datang. Ayo pulang."), tp("...Jangan kasihani aku.")],
            kalah((Arena, 2), &[(Cermin, 4), (Penelan, 3)], "Hancurkan penjaga pusaran") => [w("Penelan dulu. Selalu.")]
        ],
        tutup [n("Topeng itu retak sedikit. Pemiliknya pergi sebelum kamu melihat.")];
    5, "Gamelan di Awan", "Kumpulkan suara untuk membangunkan yang lupa.", hp(h(2130, 324), 5),
        buka [w("Dulu Fajar suka lagu pengantar tidur. Coba kita bunyikan.")],
        langkah [
            kawal((Desa, 0), (Teka, 0), &[(Penyelam, 6), (Ubur, 5)], "Kawal gong besar ke pulau gema") => [x("Sekar", "Aku yang menyanyi. Sudah latihan sejak Himawan.")],
            ke((SarangNaga, 3), "Jemput pusaran di sarang Puyuh") => [n("Seekor pari angin sedang menata sandal. Ia sibuk sekali.")],
            kumpul((Teka, 0), 10, 70.0, "Kumpulkan 10 nada lentera") => [kl("...lagu... ini..."), w("Dengar, sayang. Ini aku.")],
            tahan((Teka, 0), 70.0, &[(Penelan, 4), (Kawanan, 4)], "Lindungi gong sampai lagu selesai") => [me("Jangan berhenti menyanyi!")]
        ],
        tutup [w("Ia menangis. Tapi laparnya lebih kuat dari ingatannya.")];
    5, "Ambang Badai", "Persiapan terakhir sebelum menghadapi Kala.", h(2190, 332),
        buka [x("Lasmi", "Seluruh armada menyalakan lampu. Kamu tidak sendirian.")],
        langkah [
            gerbang(3, 70.0, "Tembus cincin badai lewat gerbang") => [x("Bimo", "Lewat kiri! Eh, kiri kamu, bukan kiriku.")],
            kalah((Arena, 4), &[(PariInduk, 2), (Cermin, 4)], "Bersihkan gerbang mata badai") => [w("Pelan saja. Menang itu tidak perlu buru-buru.")],
            gelap((Sarang, 0), 90.0, "Masuki mata badai tanpa padam") => [n("Sunyi. Di tengahnya seekor naga tua menunggu.")]
        ],
        tutup [w("Kalau aku menangis nanti, pura-pura tidak lihat.")];
    5, "Kala Gelap", "Hentikan naga yang kehabisan cahaya.", hn(hi(2250, 340, Angin), 9),
        buka [kl("...lapar... gelap... siapa... kalian..."), w("Maafkan aku, Fajar.")],
        langkah [
            kumpul((Sarang, 0), 9, 75.0, "Kumpulkan lentera penahan badai") => [w("Jangan benci dia. Cukup hentikan.")],
            bos(5, "Kalahkan Kala Gelap") => [kl("...siapa... yang menjaga... kalau aku jatuh...")],
            jemput(0, "Nenek Wulan", "Jemput Nenek di sisi Kala") => [kl("...Wulan... paginya... sudah kuantar... sampai sini..."), w("Matahari... padam. Ya Tuhan. Selama ini dia yang menahannya.")]
        ],
        tutup [w("Tiap pagi yang pernah kamu lihat itu dari badannya. Ia beri semuanya, sampai lupa namanya sendiri."), n("Kita baru saja mengalahkan penjaga matahari."), me("Ke mana cahayanya pergi?"), w("Arcapada. Tempat semua yang tidak dijemput.")];

    // Arcapada
    6, "Malam Abadi", "Terbang di dunia tempat cahaya jadi bekal.", h(2310, 348),
        buka [n("Arcapada. Pulau pecah yang dirantai. Di sini gelap bisa menggigit.")],
        langkah [
            gelap((Menara, 0), 90.0, "Capai menara pertama sebelum padam") => [w("Cahaya itu bekalmu. Hemat, tapi jangan pelit.")],
            tahan((Menara, 0), 75.0, &[(Topeng, 3), (Penelan, 3)], "Rebut dan jaga menara itu") => [me("Mereka meniru gerakan nagaku!"), w("Ganti naga. Biar mereka bingung.")],
            kumpul((Menara, 0), 8, 60.0, "Kumpulkan lentera yang tercecer") => [n("Di tiap lentera ada nama. Semuanya belum dijemput.")]
        ],
        tutup [tp("Kamu datang juga. Untuk apa? Di sini tidak ada yang pulang.")];
    6, "Senja Diculik", "Anak naga direnggut demi sebuah janji.", h(2370, 356),
        buka [tp("Gerhana mau cahaya kecil itu. Lalu ia akan memberiku yang menjemput.")],
        langkah [
            kejar((Menara, 1), 50.0, "Kejar si Topeng yang membawa Senja") => [me("Senja takut! Lihat dia!"), tp("...Diam. Aku juga dulu takut.")],
            kalah((Arena, 0), &[(Topeng, 4), (Pengikat, 4)], "Lewati pasukan bertopeng") => [gr("Anak baik. Bawa kemari. Aku lapar sekali.")],
            gerbang(0, 70.0, "Susul lewat gerbang rantai") => [w("Jangan kehilangan jejaknya.")],
            jemput(1, "Nenek Wulan", "Jemput Nenek di pulau retak") => [w("Aku tahu topeng kayu itu. Aku yang memberinya waktu ia kecil.")]
        ],
        tutup [w("Itu Raka. Anak penyala lentera. Kami semua lupa menjemputnya.")];
    6, "Janji Palsu", "Gerhana mengkhianati Raka.", hp(hi(2430, 364, Bayangan), 6),
        buka [gr("Terima kasih untuk makanannya. Yang akan menjemputmu? Tidak pernah ada.")],
        langkah [
            gelap((Teka, 0), 90.0, "Susuri lorong gelap ke sangkar cahaya") => [r("Ia bohong... ia bohong padaku.")],
            kumpul((Teka, 0), 10, 75.0, "Kumpulkan lentera lama milik Raka") => [n("Setiap lentera dinyalakan satu anak, satu malam, bertahun-tahun."), r("Kalau satu saja padam, nanti yang menjemputku salah jalan.")],
            tahan((Teka, 0), 80.0, &[(Penelan, 4), (Cermin, 4), (PariInduk, 1)], "Lindungi lentera Raka") => [r("Jangan sentuh! Itu... itu punyaku."), me("Makanya kujaga.")]
        ],
        tutup [r("Kenapa kamu menjaganya? Aku yang menculik nagamu."), me("Karena lampunya masih menyala.")];
    6, "Duel Pertama", "Raka tidak percaya lagi pada janji.", hn(h(2490, 372), 13),
        buka [r("Semua bilang akan kembali. Lawan aku, biar kamu juga pergi.")],
        langkah [
            gerbang(1, 70.0, "Hadang Raka lewat gerbang patah") => [r("Kamu masih ikut? Keras kepala.")],
            bos(6, "Kalahkan Raka di atas rantai") => [r("Aku menunggu tiga ribu malam! Kamu tahu rasanya?")],
            ke((Desa, 0), "Bawa Senja pulang ke perkemahan") => [n("Senja bebas. Ia menengok ke belakang, ke arah Raka.")]
        ],
        tutup [w("Ia belum selesai marah. Biarkan. Marah itu juga menunggu dijawab.")];
    6, "Siapa yang Menjemputmu", "Duel terakhir, lalu uluran tangan.", hn(hp(h(2550, 386), 7), 15),
        buka [r("Sekali lagi. Kalau aku kalah... entahlah."), me("Kalau kamu kalah, ikut makan malam.")],
        langkah [
            kumpul((Sarang, 0), 9, 70.0, "Nyalakan lentera di sekeliling Raka") => [r("Berhenti. Jangan nyalakan itu.")],
            bos(6, "Kalahkan Raka sekali lagi") => [r("Siapa yang menjemputmu? Jawab! Ada yang menjemputmu, kan?")],
            jemput(2, "Raka", "Ulurkan tangan, jemput Raka") => [me("Sekarang giliranmu dijemput. Maaf lama."), r("...Lama sekali.")]
        ],
        tutup [n("Nenek Wulan melepas selendangnya, lalu melilitkannya di bahu Raka."), w("Raka. Nasi sudah dingin, tapi masih ada."), r("Arang mau ikut kamu. Aku juga, kalau boleh.")];
    6, "Kenyang Cahaya", "Beri Sang Gerhana makan sampai kenyang.", hn(hi(2600, 400, Bayangan), 12),
        buka [gr("Lapar. Lapar sejak sebelum ada pagi."), w("Jangan bunuh dia. Orang lapar diberi makan.")],
        langkah [
            kawal((Desa, 0), (Sarang, 0), &[(Topeng, 4), (Penyelam, 6)], "Kawal lentera semua warga ke Gerhana") => [x("Pak Darmo", "Lentera dari dermaga. Rumah kami gelap malam ini, tidak apa-apa."), r("Ini lenteraku. Semuanya. Aku tidak perlu menunggu lagi.")],
            tahan((Sarang, 0), 80.0, &[(Penelan, 5), (PariInduk, 2)], "Jaga lentera sampai semua tiba") => [x("Empu Gada", "Tungkunya kubawa juga. Jangan tanya caranya."), w("Ini lentera dari kamarku. Fajar yang menyalakannya dulu.")],
            bos(7, "Kenyangkan Sang Gerhana dengan cahaya") => [r("Aku di kirimu. Jangan biarkan kosong."), n("Bara memberikan nyalanya, seperti Fajar dulu. Bedanya, kali ini tidak ada yang memberi sendirian."), gr("Hangat... apa ini... hangat...")],
            jemput(3, "Semua yang menunggu", "Jemput semua yang menunggu") => [n("Satu per satu mereka pulang. Tidak ada yang tertinggal malam ini.")]
        ],
        tutup [gr("Kenyang. Aku... mau tidur."), n("Matahari terbit pelan, dan seekor naga kecil keemasan lahir dari sinarnya."), w("Fajar. Kali ini aku tidak ke mana-mana."), r("Lenteranya boleh dipadamkan sekarang. Aku sudah di rumah.")];
}
