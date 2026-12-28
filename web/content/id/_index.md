+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: data uji yang merusak formulir"
description = "Ketik nilai uji yang sulit ke kolom mana pun dengan satu pintasan: spasi tak terlihat, tanggal mustahil, rumus, teks panjang. Gratis dan tanpa internet."

[hero]
eyebrow = "GUI + CLI"
title = "Formulir Anda berfungsi."
turn = "Sampai ada yang mengetik ini."
lead = "**Naughty Keyboard** mengetik nilai sulit berikutnya ke kolom di depan Anda, dengan satu pintasan. Ada {values} nilai dalam {packs} paket, dan setiap nilai menjelaskan apa yang biasanya dirusaknya dan apa yang seharusnya dilakukan aplikasi yang benar."
facts = [
  "Gratis dan sumber terbuka, GPL-3.0",
  "Tanpa telemetri, tanpa koneksi jaringan",
  "Mengetik di Windows, macOS, dan Linux",
]
chord_says = "mengetik nilai berikutnya"
rows_label = "Empat nilai dan akibatnya pada formulir"
rows = [
  { ref = "magic-values/word-null", says = "kembali dalam keadaan kosong" },
  { ref = "export-breakers/formula-equals", says = "diekspor sebagai rumus" },
  { ref = "dates-impossible/feb-30", says = "bergeser menjadi 2 Maret" },
  { ref = "whitespace/trailing-space", says = "akun tidak ditemukan" },
]

[tools]
eyebrow = "Alat online"
title = "Periksa teks langsung di sini, tanpa memasang apa pun"
text = "Temukan karakter tersembunyi, hitung yang terlihat, bandingkan dua teks yang tampak sama, atau buat teks dengan panjang yang tepat. Semua alat berjalan di browser Anda dan teksnya tidak keluar dari halaman."

[catalogue]
eyebrow = "Katalog"
title = "Nilai yang belum pernah dilihat formulir Anda"
text = "Nilai-nilai ini tidak cerdik dan bukan rahasia. Kebanyakan berasal dari pengguna dan data nyata, beberapa adalah pemeriksaan escape klasik, dan tidak ada yang mengetiknya dengan tangan karena membosankan."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Contoh test case untuk kolom teks, nilai demi nilai" }

[steps]
eyebrow = "Cara kerjanya"
title = "Tiga langkah, dan kursor tetap di dalam kolom"
items = [
  { title = "Klik sebuah kolom", text = "Di aplikasi apa pun: browser, program desktop, terminal." },
  { title = "Tekan", chord = "Alt+Shift+N", text = "Palet mengosongkan baris dan mengetik nilai berikutnya dari paket. Palet tidak pernah mengambil fokus keyboard, jadi kursor tetap di tempat Anda menaruhnya." },
  { title = "Lihat hasilnya", text = "Saat sebuah nilai merusak sesuatu, [[Alt+Shift+B]] menyalin blok laporan untuk tiket: nilai yang mana, bagaimana diketik, seberapa besar, dan apakah semuanya sampai." },
]

[packs]
eyebrow = "{packs} paket, {values} nilai"
title = "Pilih paket sesuai dengan yang Anda uji"
text = "Setiap nilai menjelaskan apa yang biasanya dirusaknya dan apa yang dilakukan aplikasi yang benar. Paket boleh dipakai gratis di bawah lisensi CC BY 4.0."
link = "Semua paket dan nilai"

[cli]
eyebrow = "Baris perintah"
title = "Dibuat juga untuk skrip"
text = "`nkb` mencetak paket apa pun sebagai JSON, CSV, atau satu nilai per baris, dengan escape atau apa adanya. Nilai dikirim ke keluaran standar dan laporannya ke keluaran galat, jadi berkas hasil pengalihan hanya berisi nilai. Setiap perintah punya kode keluar yang bisa dipakai pipeline untuk mengambil keputusan."
link = "Semua perintah dan opsi"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "Yang tidak pernah dilakukannya"
title = "Alat yang mengetik di jendela lain harus layak dipercaya"
text = "Setiap butir adalah janji, dan sebagian besar dijaga oleh tes di repositori yang menggagalkan build jika janji itu dilanggar."
link = "Apa yang dibaca, apa yang ditulis, dan cara memeriksanya"
items = [
  { title = "Tanpa koneksi jaringan", text = "Tanpa telemetri, tanpa pemeriksaan pembaruan, tidak ada yang diunduh selama program berjalan." },
  { title = "Tidak membaca isi jendela", text = "Hanya jenis kontrol yang sedang fokus dan nama berkas programnya. Tidak pernah judul, teks, atau nilai." },
  { title = "Papan klip hanya saat Anda minta", text = "Blok laporan, mode papan klip, dan tombol Copy menulis ke papan klip, dan satu kotak di jendela Tools membacanya saat Anda menempelkan sesuatu, selalu setelah sebuah tombol ditekan atau diklik. Program ini tidak pernah menempelkan apa pun ke program lain untuk Anda." },
  { title = "Tidak menyadap keyboard", text = "Pintasannya didaftarkan ke sistem, dan sistem hanya melaporkan kombinasi itu, bukan tombol lain." },
  { title = "Tanpa hak administrator", text = "Program ini tidak memintanya dan tidak menaikkan haknya sendiri." },
  { title = "Paket berlaku utuh atau tidak sama sekali", text = "Berkas paket diperiksa sebelum dibaca, dan ditolak jika ada kesalahan apa pun." },
]

[cta]
title = "Temukan sebelum pengguna Anda menemukannya"
text = "Gratis, tanpa akun, tanpa telemetri. Palet dan baris perintah, untuk Windows, macOS, dan Linux."
+++
