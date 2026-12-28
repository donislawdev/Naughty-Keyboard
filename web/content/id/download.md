---
title: Unduh
url: /id/unduh/
seoTitle: Unduh untuk Windows, macOS, dan Linux - tanpa instalasi
description: Unduh Naughty Keyboard untuk Windows, macOS, atau Linux. Dua program, palet dan baris perintah, ditandatangani di Windows dan macOS, tanpa instalasi.
lead: "Dua program untuk tiga sistem. Ekstrak arsipnya lalu jalankan: tidak ada yang dipasang dan tidak perlu apa-apa lagi."
source: "4b6358b9610b"
---

## Apakah sudah ada rilis?

Ya. Semua rilis beserta berkasnya ada di [halaman rilis](https://github.com/donislawdev/Naughty-Keyboard/releases), dan yang terbaru selalu ada di [rilis terakhir](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Proyek ini masih muda dan format paketnya belum final: rilis berikutnya bisa mengubahnya, dan catatan rilisnya akan menjelaskan caranya.

## Berkas mana yang saya perlukan?

`nkb-gui` adalah palet, yaitu jendela yang mengetik nilai ke kolom tempat Anda berada. `nkb` adalah baris perintah. Setiap rilis punya satu arsip untuk setiap program dan sistem, dan `VERSION` di bawah ini mewakili nomor versi, misalnya `0.7.0`:

{{< downloads >}}

Mengetik di jendela lain berfungsi di Windows, macOS, dan Linux, dan setiap sistem punya syaratnya: macOS memerlukan izin Aksesibilitas, dan Linux memerlukan sesi X11 atau sesi Wayland dengan IBus yang berjalan. [Batasan program](/docs/limits/) menjelaskan selebihnya.

## Apakah ada penginstal untuk Windows?

Ya, {{< installer >}}, berisi kedua program. Penginstal meminta hak administrator karena memasang untuk semua akun di komputer: palet muncul di menu Mulai sebagai Naughty Keyboard dan `nkb` ditambahkan ke `PATH` sistem, jadi bisa dipakai di setiap terminal baru. Versi yang lebih baru dipasang menimpa yang lama, dan jika Anda mencopotnya lewat Pengaturan, Aplikasi, pengaturan Anda tetap tersimpan.

## Apakah ada ekstensi browser?

Ya, untuk Chrome {{< oldest-browser "chrome" >}} atau lebih baru, Microsoft Edge, dan Firefox {{< oldest-browser "firefox" >}} atau lebih baru. Ekstensi ini mengetik nilai dari paket yang sama ke kolom di halaman web dan tidak memerlukan apa pun di luar browser. Pasang dari [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [Add-on Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb), atau [Pengaya Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Setiap rilis juga memuatnya dalam tiga berkas: `nkb-extension_VERSION_chrome.zip` untuk Chrome dan Edge, `nkb-extension_VERSION_firefox.zip` untuk Firefox, dan `nkb-extension_VERSION_source.tar.gz`, kode sumber asal keduanya. [Halaman ekstensi](/docs/browser-extension/) menjelaskan cara memasangnya dari berkas tersebut dan apa yang dibacanya.

## Apa isi sebuah arsip?

Program, `LICENSE`, `README.md`, dan `THIRD-PARTY-NOTICES.txt`, dengan lisensi semua hal yang ada di dalam program. Berkasnya tidak berada di dalam folder, jadi ekstrak setiap arsip ke foldernya sendiri.

- **Windows.** Programnya ditandatangani, dengan cap waktu, sehingga Windows menampilkan penerbitnya. Jalankan `nkb.exe` dari terminal atau buka `nkb-gui.exe`.
- **macOS.** Setiap program adalah bundel aplikasi, `nkb.app` atau `nkb-gui.app`, yang ditandatangani dan dinotarisasi oleh Apple, dengan tiketnya di dalam. Di sebelahnya ada tautan supaya `./nkb` juga berfungsi. Simpan bundel dan tautannya bersama-sama. Sistem menolak salinan program yang dikeluarkan dari bundelnya, karena tanda tangan mencakup seluruh bundel.
- **Linux.** Programnya tidak ditandatangani, dan pernyataan yang menyertai setiap rilis menjelaskan asalnya. Palet memerlukan sesi desktop, X11 atau Wayland.

## Bagaimana cara memeriksa hasil unduhan?

Setiap rilis mencantumkan SHA-256 setiap arsip dan dua pernyataan bertanda tangan: satu tentang cara arsip dibuat, satu lagi tentang isi setiap arsip. [Memeriksa hasil unduhan](/docs/verify-a-download/) memuat perintahnya dan apa yang dibuktikan masing-masing.

## Bagaimana cara membangunnya dari kode sumber?

Anda memerlukan [Rust](https://rustup.rs/) {{< rust-version >}} atau lebih baru.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

Setelah itu baris perintah ada di `target/release/nkb` dan palet di `target/release/nkb-gui`. `cargo test --workspace` menjalankan semua tes.
