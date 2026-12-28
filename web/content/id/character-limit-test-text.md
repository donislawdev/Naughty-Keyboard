---
title: Teks 1000 karakter atau panjang lain yang tepat
url: /id/panduan/teks-1000-karakter/
linkTitle: Teks dengan panjang tepat
seoTitle: Generator teks 1000 karakter untuk menguji batas kolom
description: Salin teks tepat 10, 50, 100, 255, 500, atau 1000 karakter, atau buat teks sampai 100.000 karakter, untuk menguji batas kolom dan melihat letak potongannya.
lead: "Untuk menguji batas karakter, Anda memerlukan teks dengan panjang yang tepat: satu di bawah batas, satu persis di batas, dan satu yang melewatinya satu karakter. Buat teks dengan panjang berapa pun di sini, atau salin yang sudah jadi untuk batas yang paling umum."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## Bagaimana cara menguji batas karakter?

Dengan tiga panjang: satu di bawah batas, tepat di batas, dan satu di atasnya. Inilah boundary value analysis yang diterapkan pada panjang, dan cacatnya bersembunyi di tepi: kolom yang menyimpan 49 dan 50 karakter lalu memotong 51 tanpa pemberitahuan tampak benar dengan teks apa pun yang lebih pendek. Dua yang pertama harus disimpan utuh. Yang ketiga boleh ditolak dengan pesan, atau kolom boleh berhenti menerima teks di batasnya secara terlihat, tetapi tidak boleh menyimpan nilai yang terpotong tanpa memberi tahu.

## Apa itu counterstring?

Teks dari angka dan tanda bintang, seperti `*3*5*7*10*`, di mana setiap angka adalah posisi tanda bintang setelahnya. Saat kolom memotong teks, angka terakhir menunjukkan tempatnya: nilai tersimpan yang berakhir dengan `*48*` berarti kolom itu menyimpan 48 karakter. Setiap teks di bawah ini adalah counterstring dengan panjang yang persis seperti tertulis.

## 10 karakter

{{< limit-text 10 >}}

## 50 karakter

{{< limit-text 50 >}}

## 100 karakter

{{< limit-text 100 >}}

## 255 karakter

{{< limit-text 255 >}}

## 500 karakter

{{< limit-text 500 >}}

## 1000 karakter

{{< limit-text 1000 >}}

## Apakah 50 karakter selalu 50?

Tidak. “50 karakter” adalah angka yang berbeda bagi setiap bagian aplikasi. `maxlength` di browser menghitung unit UTF-16, jadi satu emoji dihitung dua. Kolom basis data bisa menghitung karakter atau bita, dan huruf di luar ASCII, seperti é, memakan dua bita atau lebih. Manusia menghitung apa yang dilihatnya. 50 karakter yang sama, dari huruf yang berbeda:

{{< limit-fills >}}

Kolom yang menyimpan lima puluh huruf `a` dan memotong salah satu teks lainnya sudah memberi tahu Anda apa yang sebenarnya dihitungnya. [nkb boundary](/docs/cli/boundary/) menjelaskan bagian aplikasi mana yang menghitung apa.

## Bagaimana cara mendapatkan teks untuk batas lain?

Di palet, **Length limit** di jendela nilai menerima batas apa pun, dihitung dalam karakter, titik kode, unit UTF-16, atau bita. Setelah itu pintasan mengetik nilainya satu per satu: huruf, karakter beberapa bita, emoji, dan counterstring. Dari baris perintah:

```console
$ nkb boundary --max-length 72 --format lines
```

Teks di halaman ini berasal dari fungsi yang sama, jadi persis sama dengan yang diketik palet. Untuk nilai lain yang layak dicoba di kolom teks, lihat [contoh test case untuk kolom teks](/test-cases-for-a-text-field/).
