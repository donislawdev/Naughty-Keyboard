---
title: Pendeteksi karakter tak terlihat
url: /id/alat/karakter-tak-terlihat/
seoTitle: Karakter tak terlihat dalam teks - temukan dan hapus
description: "Tempel teks dan temukan setiap karakter kosong atau tak terlihat: spasi berlebar nol, spasi tak terpisah, dan lainnya. Lihat letaknya, salin teks bersih."
lead: "Tempel teks untuk melihat setiap karakter yang tidak tampak: di mana letaknya, apa namanya, dan seperti apa teksnya tanpa karakter itu."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## Apa itu karakter tak terlihat?

Karakter yang menempati satu posisi dalam teks tetapi tidak menampilkan apa pun di layar, atau hanya celah. Kebanyakan ada karena suatu alasan: yang satu menandai tempat kata panjang boleh dipotong, yang lain menggabungkan beberapa emoji menjadi satu, yang ketiga menjaga angka dan satuannya tetap di baris yang sama. Karakter ini menjadi masalah saat ikut terbawa teks yang disalin ke tempat yang tidak menduganya. Kata sandi dengan spasi berlebar nol di akhir adalah kata sandi yang berbeda. Nama dengan spasi tak terpisah di dalamnya tidak akan ditemukan oleh pencarian dengan spasi biasa.

Yang paling sering ditemui:

| Karakter | Nama | Biasanya berasal dari |
|---|---|---|
| `U+00A0` | spasi tak terpisah | halaman web, pengolah kata, tanda baca Prancis |
| `U+200B` | spasi berlebar nol | halaman web yang mengizinkan kata panjang atau alamat dipotong |
| `U+FEFF` | penanda urutan bita (BOM) | awal berkas yang disimpan program Windows |
| `U+00AD` | tanda hubung lunak | buku elektronik dan halaman web yang memenggal kata |
| `U+202F` | spasi sempit tak terpisah | angka berspasi, tanda baca Prancis, beberapa chatbot |
| `U+200E`, `U+200F` | penanda arah | teks bercampur Arab atau Ibrani, tanggal yang disalin dari Windows |
| `U+2800` | karakter Braille kosong | nama “kosong” di gim atau aplikasi pesan |

## Apa yang berubah dalam teks bersih?

- Karakter yang hanya bersembunyi **dihapus**: spasi berlebar nol, tanda hubung lunak, penanda arah, karakter kontrol.
- Spasi jenis lain menjadi **spasi biasa**, dan ganti baris jenis lain menjadi ganti baris biasa, supaya kata-kata tidak menempel.
- Karakter yang dibutuhkan teks **dipertahankan**. Emoji keluarga terdiri dari tiga emoji yang disatukan dua karakter tak terlihat, dan tanpanya emoji itu terpecah menjadi tiga orang. Bahasa Persia dan Hindi menulis beberapa kata dengan karakter yang sama.

Spasi, tab, dan ganti baris biasa dibiarkan apa adanya, juga di awal dan di akhir. Jika teks diawali atau diakhiri spasi, alat ini memberi tahu Anda.

## Apakah ChatGPT menyisipkan karakter tersembunyi ke dalam teks?

Kadang ada spasi yang tidak lazim di dalamnya. Pada 2025, spasi sempit tak terpisah, `U+202F`, ditemukan dalam jawaban panjang beberapa model ChatGPT. Tempel teksnya di atas dan Anda akan melihat apakah teks Anda mengandungnya.

Karakter itu tidak membuktikan apa pun tentang siapa yang menulis teks. Spasi yang sama berasal dari pengolah kata dan halaman web, dan teks chatbot sering tidak mengandungnya sama sekali. Menghapusnya tidak mengubah satu kata pun, dan tidak membantu teks lolos dari program yang menilai gaya penulisan.

## Bisakah karakter tersembunyi membawa pesan?

Bisa. Unicode punya satu set karakter tag, satu untuk setiap huruf, yang tidak menampilkan apa pun, dan deretan pemilih variasi setelah satu emoji bisa memuat seluruh teks. Manusia tidak melihat apa-apa. Program yang membaca teks, termasuk chatbot, bisa membaca semuanya, dan karena itulah karakter ini dipakai untuk menyelundupkan perintah ke chatbot atau kata-kata melewati filter email. Saat alat ini menemukannya, isi pesannya ditampilkan.

## Apa yang tidak ditemukannya?

- **Huruf yang mirip huruf lain**, seperti huruf Kiril `U+0430` sebagai ganti `a` Latin. Huruf itu terlihat, jadi tidak ada yang tersembunyi. [Membandingkan dua teks](/tools/compare-two-texts/) akan menemukannya.
- **Teks yang disembunyikan lewat tampilannya**: huruf putih di latar putih atau ukuran huruf nol. Jika ditempel di sini sebagai teks biasa, teks itu langsung terlihat.
- **Ganti baris, di Firefox pada Windows dan macOS.** Browser itu mengubah ganti baris Windows menjadi yang biasa sebelum halaman mana pun melihat teks yang ditempel.

Satu teks boleh berisi sampai 200.000 karakter.

## Bagaimana cara menguji formulir saya dengan karakter ini?

Ketikkan ke dalamnya dan lihat apa yang tersimpan. Paket [whitespace](/packs/whitespace/) berisi karakter ini sebagai nilai siap pakai, masing-masing dengan apa yang dirusaknya, dan [string uji Unicode](/unicode-test-strings/) mencakup teks sulit lainnya. Di terminal, `nkb tool inspect` memberi tahu hal yang sama tentang sebuah berkas: [nkb tool inspect](/docs/cli/tool/inspect/).
