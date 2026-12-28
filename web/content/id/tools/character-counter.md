---
title: Penghitung karakter
url: /id/alat/penghitung-karakter/
seoTitle: Hitung jumlah karakter online - dengan dan tanpa spasi
description: Hitung jumlah karakter teks dengan dan tanpa spasi, kata, baris, dan bita, lalu lihat apakah teks muat dalam batas. Di browser Anda, tidak ada yang dikirim.
lead: Ketik atau tempel teks untuk melihat berapa karakter, kata, dan baris yang ada di dalamnya. Isi batasnya, dan Anda juga melihat apakah teks itu muat menurut hitungan browser, basis data, atau manusia.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## Apa yang dihitung setiap angka?

- **Karakter** adalah apa yang Anda lihat sebagai satu: huruf, angka, spasi, akhir baris. Emoji yang tersusun dari beberapa bagian dihitung satu, begitu juga huruf dengan aksennya.
- **Tanpa spasi** tidak menghitung spasi, tab, dan akhir baris.
- **Kata** adalah potongan di antara spasi, jadi “anak-anak” adalah satu kata, dan tanda hubung yang berdiri sendiri juga satu.
- **Baris** adalah baris yang Anda buat dengan tombol Enter. Baris panjang yang terlipat agar muat di kotak tetap satu.

Angkanya berubah saat Anda mengetik. Teks bisa berisi hingga sekitar satu juta karakter.

## Mengapa penghitung lain memberi angka yang berbeda?

Karena program menghitung apa yang disimpannya, bukan apa yang Anda lihat. Satu karakter di layar bisa terdiri dari beberapa bagian di dalamnya:

| Terlihat seperti satu karakter | Titik kode | Unit UTF-16 | Bita |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, huruf dan aksen yang terpisah | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Dan setiap program memilih salah satu cara:

| Dihitung dalam | Siapa yang menghitung begitu |
|---|---|
| karakter seperti yang dilihat manusia | orang yang menulis “maksimal 50 karakter” di spesifikasi |
| titik kode | `varchar(n)` di PostgreSQL, `len()` di Python |
| unit UTF-16 | `maxlength` di browser, `length` di JavaScript dan Java, `nvarchar(n)` di SQL Server |
| bita | `varchar(n)` di SQL Server, `strlen()` di PHP, `len()` di Go |

Itulah sebabnya formulir bisa menerima teks yang kemudian dipotong oleh basis data di belakangnya. Akhir baris punya jebakan sendiri: bagi `maxlength` itu satu karakter, dan dua saat formulir dikirim.

## Bagaimana cara menghitung karakter di Excel dan Word?

- **Di Excel**, ketik **=LEN(A1)** di sel kosong untuk mendapatkan panjang teks di sel A1, termasuk spasinya. Banyak emoji dihitung dua, atau satu di buku kerja dengan [versi kompatibilitas 2](https://support.microsoft.com/excel/compatibility-versions).
- **Di Word**, klik jumlah kata di bilah bagian bawah jendela. Jendela kecil terbuka dan menampilkan jumlah karakter, dengan dan tanpa spasi, serta jumlah baris.

## Bagaimana cara menguji batas di formulir?

Halaman ini memberi tahu seberapa panjang teks Anda. Untuk melihat di mana kolom isian memotongnya, Anda memerlukan kebalikannya, teks dengan panjang yang tepat: satu di bawah batas, satu persis di batas, dan satu di atasnya. [Buat di sini](/character-limit-test-text/), dengan empat cara menghitung yang sama. Jika teks Anda berasal dari halaman web atau chatbot dan angkanya tampak terlalu besar, cari [karakter tak terlihat](/tools/hidden-characters/) di dalamnya.
