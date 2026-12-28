---
title: Contoh test case untuk kolom teks
url: /id/panduan/test-case-kolom-teks/
seoTitle: Contoh test case untuk kolom teks - dengan nilai nyata
description: "Contoh test case untuk kolom teks, nilai demi nilai: kosong dan tak terlihat, batas panjang, Unicode, angka, tanggal, dan nilai yang rusak saat ekspor."
lead: Kolom teks diuji dengan nilai yang benar-benar akan diterimanya, bukan hanya dengan nilai yang dibayangkan saat formulir dirancang. Inilah kasusnya, masing-masing dengan nilai nyata dan apa yang biasanya dirusaknya.
source: "aa22de773741"
---

## Dengan apa kolom teks sebaiknya diuji?

Dengan apa yang benar-benar dimasukkan pengguna dan data, selain nama yang dibayangkan saat formulir dirancang: tidak ada isi sama sekali, spasi yang tidak dilihat siapa pun, nilai tepat di batas panjang dan satu di atasnya, huruf di luar ASCII, angka dan tanggal yang ditulis dengan cara lain, kata yang dibaca parser sebagai hal lain, dan karakter yang baru bermasalah saat ekspor. Bagian di bawah membahasnya satu per satu. Setiap nilai berasal dari [katalog](/packs/), lengkap dengan apa yang biasanya dirusaknya, dan menuju ke apa yang seharusnya dilakukan aplikasi yang benar.

## Apa yang saya periksa setelah setiap nilai?

Lima hal yang sama setiap kali:

1. **Apakah tersimpan persis seperti yang diketik?** Buka kembali datanya dan bandingkan.
2. **Apakah browser dan server sepakat?** Nilai yang diterima formulir tetapi ditolak server, atau sebaliknya, termasuk temuan yang paling sering.
3. **Apakah pesannya menyebutkan masalahnya?** “Masukan tidak valid” untuk nilai yang kelebihan satu karakter sudah merupakan cacat.
4. **Apakah bertahan sepanjang perjalanan?** Cari, ubah, lihat dalam daftar.
5. **Apakah bertahan saat diekspor?** Buka CSV atau lembar kerja yang dihasilkan aplikasi.

## Kosong, spasi, dan karakter tak terlihat

Uji batas antara kosong dan terisi. Kolom yang membuang spasi di satu sisi dan tidak di sisi lain berakhir dengan nilai yang kosong bagi satu lapisan dan terisi bagi lapisan berikutnya.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Untuk mengetahui apakah teks yang sudah Anda punya menyembunyikan karakter seperti ini, tempelkan di [pendeteksi karakter tak terlihat](/tools/hidden-characters/).

## Panjang dan batas

Uji satu karakter di bawah batas, tepat di batas, dan satu di atasnya, lalu nilai yang jauh melewatinya. Periksa apakah batas itu menghitung karakter atau bita: dalam UTF-8, huruf di luar ASCII adalah satu karakter dan dua bita atau lebih. Halaman [teks dengan panjang tepat](/character-limit-test-text/) menyediakan teks yang siap disalin.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Huruf di luar ASCII dan Unicode

Uji huruf yang ada dalam nama pengguna Anda, dan karakter yang mengubah cara teks dihitung, dibandingkan, atau digambar.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Kata yang dibaca parser sebagai hal lain

Uji kata yang berarti “tidak ada nilai”, “salah”, atau “bukan angka” bagi suatu program di antara kolom dan basis data.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Angka

Uji nilai terkecil dan terbesar yang diterima kolom dan angka tepat di luarnya, ujung-ujung tipe angkanya, nilai negatif di tempat yang tidak diduga siapa pun, dan angka yang ditulis seperti di negara lain. Untuk batas kolom Anda sendiri, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) membuatkan nilainya.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Tanggal

Uji hari pertama dan terakhir yang diterima kolom dan hari tepat di luarnya, tanggal yang tidak ada, tanggal yang bisa dibaca dengan dua cara, dan tahun di luar rentang biasa. Untuk rentang kolom Anda sendiri, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) membuatkan nilainya.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Nilai yang baru rusak saat ekspor

Uji apa yang terjadi setelah formulir. Nilai yang lolos validasi masih bisa merusak berkas yang diekspor aplikasi dan lembar kerja orang yang membukanya.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Nama berkas

Kolom yang nilainya menjadi nama berkas diuji dengan nama yang ditolak sistem berkas atau dibacanya dengan cara lain.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## Bagaimana cara mencoba semuanya dengan cepat?

Dengan palet, satu pintasan untuk setiap nilai: klik kolomnya, tekan {{< kbd "Alt+Shift+N" >}}, lihat hasilnya, lalu tekan lagi untuk nilai berikutnya. Saat sebuah nilai merusak sesuatu, {{< kbd "Alt+Shift+B" >}} menyalin blok laporan untuk tiket. [Langkah pertama](/docs/getting-started/) memakan waktu sekitar dua menit.

Untuk tes otomatis, `nkb emit` mencetak paket apa pun sebagai JSON, CSV, atau satu nilai per baris:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

Katalog ini berisi {{< count "value" >}} nilai dalam {{< count "pack" >}} paket, dan [halaman paket](/packs/) menampilkan semuanya.
