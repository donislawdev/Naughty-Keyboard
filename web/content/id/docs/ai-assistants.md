---
title: Server MCP dengan data uji untuk asisten AI
url: /id/server-mcp/
linkTitle: Asisten AI (MCP)
seoTitle: Server MCP dengan data uji untuk Claude Code dan Codex
description: Biarkan Claude Code, VS Code, Codex, atau asisten AI lain mengambil nilai yang merusak formulir dari Naughty Keyboard saat menulis tes untuk Anda.
lead: Biarkan asisten AI yang menulis tes Anda mengambil nilainya dari Naughty Keyboard, masing-masing dengan apa yang dirusaknya dan apa yang dilakukan aplikasi yang benar.
source: "91a3ee53c583"
---

## Apa yang diterima asisten?

Minta tes untuk sebuah kolom formulir, dan asisten bisa mengambil nilai dari paket alih-alih mengarangnya. Setiap nilai datang dengan apa yang biasanya dirusaknya dan apa yang dilakukan aplikasi yang benar terhadapnya, jadi tesnya bisa memeriksa lebih dari sekadar tidak ada yang crash. Karakter yang tidak terlihat datang sebagai urutan escape, misalnya `\u200b`, dan tidak hilang di jalan menuju kode Anda.

Penghubungnya adalah Model Context Protocol, MCP, yang dipahami sebagian besar aplikasi asisten. Aplikasi menjalankan `nkb mcp` di komputer Anda saat membutuhkannya dan menghentikannya setelah selesai.

## Bagaimana cara menambahkannya?

Anda memerlukan versi Naughty Keyboard yang lebih baru dari 0.7.0.

1. [Unduh](/download/) `nkb`, program baris perintahnya, dan simpan di tempat yang tetap, karena aplikasi mengingat letaknya.
2. Jalankan `nkb mcp allow`. Sebelum itu asisten tidak mendapat apa pun, dan sekali saja cukup untuk semua aplikasi. Sakelar untuk asisten AI di pengaturan palet melakukan hal yang sama.
3. Jalankan `nkb mcp config` untuk melihat aplikasi yang dikenalnya, lalu sekali lagi dengan nama aplikasi Anda:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Lakukan apa yang tertulis di baris pertama. Untuk sebagian besar aplikasi, jawabannya adalah sepotong teks dan nama berkas pengaturan tempatnya. `nkb` tidak mengubah pengaturan apa pun sendiri.

Program ini mengenal Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code, dan Qwen Code. Untuk aplikasi lain yang menjalankan server MCP di komputer Anda, `nkb mcp config other` memberikan perintah dan argumennya.

## Apa yang bisa saya minta?

Tulis seperti kepada orang. Beberapa contoh:

- “Tulis tes untuk kolom email di formulir pendaftaran. Ambil nilainya dari Naughty Keyboard.”
- “Komentar boleh sampai 255 karakter. Apa yang sebaiknya saya ketik?”
- “Dua nama ini tampak sama tetapi perbandingannya gagal. Mengapa?”
- “Apakah ada yang tersembunyi dalam teks ini?”

Asisten lalu memilih salah satu dari tujuh alat. Anda melihat namanya saat aplikasi bertanya apakah alat itu boleh dipakai:

| Alat | Yang dijawabnya |
|---|---|
| `list_packs` | Paket apa saja yang ada, kegunaannya, dan jenis kolom yang cocok |
| `get_values` | Nilai untuk satu jenis kolom, seperti `email` atau `date`, atau nilai dari satu paket |
| `find_values` | Nilai yang ditemukan lewat kata bahasa Inggris, seperti “leap year” |
| `boundary_values` | Nilai tepat di dalam, persis di, dan tepat di luar suatu batas: panjang, rentang angka, atau rentang tanggal |
| `inspect_text` | Apa isi sebuah teks, termasuk karakter yang tidak terlihat |
| `compare_texts` | Mengapa dua teks yang tampak sama ternyata berbeda |
| `check_pack` | Apakah paket yang Anda tulis mematuhi aturan, seperti yang dikatakan [`nkb lint`](/docs/cli/lint/) |

Ada juga tiga percakapan siap pakai, di aplikasi yang menampilkannya: `test_a_field`, `write_field_tests`, dan `why_not_equal`. Masing-masing menanyakan apa yang perlu diketahuinya, seperti kolom dan batasnya.

Baca apa yang ditulis asisten sebelum menyimpannya. Model tetap bisa mengubah nilai di tengah jalan. [Pendeteksi karakter tak terlihat](/tools/hidden-characters/) menunjukkan apa yang sebenarnya ada dalam satu baris kodenya.

Hal yang sama bisa terjadi pada teks yang Anda berikan. Saat model menyalin apa yang Anda tempel, spasi yang tidak lazim mudah berubah menjadi spasi biasa, lalu model berkata bahwa dua teks sama padahal teks Anda berbeda. Untuk memastikannya, [bandingkan di situs ini](/tools/compare-two-texts/): halaman itu menerima kedua teks persis apa adanya.

## Apa yang dilihatnya, dan ke mana perginya?

- **Program ini nonaktif sampai Anda mengizinkannya.** `nkb mcp deny` menonaktifkannya lagi, juga untuk aplikasi yang sedang berjalan.
- **Program ini berjalan di komputer Anda** dan tidak membuka koneksi jaringan. Program ini tidak menulis berkas dan tidak membuka berkas yang disebut asisten.
- **Program ini tidak pernah mengetik ke jendela dan tidak pernah menyentuh papan klip.** Perintah yang mengetik, [`nkb send`](/docs/cli/send/), tidak termasuk dalam alat, jadi tidak ada teks yang dibaca asisten di mana pun yang bisa membuatnya mengetik untuk Anda.
- **Asisten hanya menerima paket bawaan.** Paket Anda dan paket tim Anda tetap di tangan Anda.
- **Apa yang Anda katakan kepada asisten sampai ke penyedianya**, termasuk teks yang Anda minta untuk diperiksa atau dibandingkan di sini. Naughty Keyboard tidak mengubah hal itu.

Aplikasi biasanya menyimpan log servernya. `nkb` menulis satu baris di sana setiap kali asisten memakai alat: alat yang mana, dan apakah alat itu menjawab. Teks yang Anda minta diperiksa tidak pernah ada di dalamnya.

## Bagaimana dengan nilai yang tampak seperti serangan?

Beberapa paket memuat pemeriksaan escape klasik, yang ditandai `offensive` di palet. Asisten menerimanya dengan tanda yang sama dan dengan pesan untuk memakainya hanya pada sistem milik Anda atau yang boleh Anda uji. Itu berlaku juga untuk Anda.
