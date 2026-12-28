---
title: Membandingkan dua teks
url: /id/alat/membandingkan-dua-teks/
seoTitle: Membandingkan dua teks online - temukan bedanya
description: "Dua teks tampak sama padahal tidak? Tempel keduanya dan lihat setiap karakter yang berbeda dengan nama Unicode-nya: huruf mirip, spasi tersembunyi, aksen."
lead: Untuk dua teks yang tampak sama tetapi diperlakukan berbeda. Tempel keduanya untuk melihat apakah keduanya sama, dan setiap karakter yang berbeda beserta namanya.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## Kapan alat ini membantu?

Saat mata Anda berkata “sama” dan program berkata “tidak”: login gagal padahal namanya diketik dengan benar, pencarian tidak menemukan kata yang jelas-jelas ada, dua baris lembar kerja tidak mau cocok, pemeriksaan meloloskan nama yang sama dua kali. Perbandingan biasa menandai barisnya. Alat ini menyebut karakternya, bahkan saat karakter itu tidak terlihat.

## Mengapa dua teks yang tampak sama ternyata berbeda?

Ada lima alasan umum, dan alat ini menyebut yang mana:

- **Aksen yang ditulis dengan dua cara.** `é` bisa berupa satu karakter, atau `e` yang diikuti aksen terpisah. macOS menyimpan nama berkas dengan cara kedua, sedangkan kebanyakan keyboard mengetik cara pertama.
- **Karakter tersembunyi**, seperti spasi berlebar nol atau spasi tak terpisah yang terbawa teks salinan. [Pendeteksi karakter tak terlihat](/tools/hidden-characters/) menemukannya dalam satu teks dan menghapusnya.
- **Spasi atau ganti baris di awal atau di akhir**, yang sering terbawa dari sel atau baris yang disalin.
- **Huruf dari alfabet lain yang tampak sama.** Huruf Kiril `U+0430` tampak seperti `a` Latin. Begitulah alamat bank palsu dibuat.
- **Bentuk lain dari karakter yang sama**: `Ａ` lebar dari keyboard Jepang, atau `ﬁ` sebagai satu tanda yang disalin dari PDF.

## Apakah huruf besar dan kecil dibedakan?

Ya. Setiap karakter dihitung, jadi `Anna` dan `anna` berbeda, dan alat ini menunjukkan kedua hurufnya.

## Seberapa panjang teksnya?

Masing-masing sampai 200.000 karakter. Jika keduanya hanya sedikit mirip, daftar perbedaan yang berguna memang tidak ada, dan alat ini mengatakannya alih-alih menggambar daftar.

## Bisakah dilakukan dari baris perintah?

Bisa. `nkb tool compare` memberi jawaban yang sama tentang dua berkas, dan kode keluarnya menunjukkan apakah ada perbedaan, jadi skrip bisa memakainya. Lihat [nkb tool compare](/docs/cli/tool/compare/). Untuk menguji bagaimana sistem Anda sendiri memperlakukan pasangan seperti ini, pakai paket [look-alike-pairs](/packs/look-alike-pairs/).
