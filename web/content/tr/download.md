---
title: İndir
url: /tr/indir/
seoTitle: Windows, macOS ve Linux için indir - kurulum gerekmez
description: Naughty Keyboard'u Windows, macOS veya Linux için indirin. İki program, palet ve komut satırı, Windows ve macOS'ta imzalı, kurulum gerekmez.
lead: "Üç sistem için iki program. Arşivi açın ve çalıştırın: hiçbir şey kurulmaz ve başka bir şey gerekmez."
source: "4b6358b9610b"
---

## Yayımlanmış bir sürüm var mı?

Evet. Tüm sürümler dosyalarıyla birlikte [sürümler sayfasında](https://github.com/donislawdev/Naughty-Keyboard/releases), en yenisi ise her zaman [son sürümde](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Proje henüz yolun başında ve paket biçimi kesinleşmedi: sonraki bir sürüm onu değiştirebilir ve nasıl değiştiği sürüm notlarında yazar.

## Hangi dosya gerekiyor?

`nkb-gui` palettir, yani bulunduğunuz alana değer yazan pencere. `nkb` komut satırıdır. Her sürümde her program ve her sistem için bir arşiv vardır. Aşağıdaki `VERSION` sürüm numarasının yerini tutar, örneğin `0.7.0`:

{{< downloads >}}

Başka pencerelere yazma Windows, macOS ve Linux'ta çalışır ve her sistemin kendi koşulu vardır: macOS Erişilebilirlik izni ister, Linux ise bir X11 oturumu ya da IBus'ın çalıştığı bir Wayland oturumu ister. Gerisini [programın sınırları](/docs/limits/) anlatır.

## Windows için kurulum programı var mı?

Evet, {{< installer >}}, iki programı da içerir. Bilgisayardaki tüm hesaplar için kurduğundan yönetici hakkı ister: palet Başlat menüsünde Naughty Keyboard adıyla görünür ve `nkb` sistemin `PATH` değişkenine eklenir, yani her yeni terminalde çalışır. Daha yeni bir sürüm eskisinin üzerine kurulur. Ayarlar, Uygulamalar bölümünden kaldırdığınızda ayarlarınız korunur.

## Tarayıcı uzantısı var mı?

Evet, Chrome {{< oldest-browser "chrome" >}} veya üstü, Microsoft Edge ve Firefox {{< oldest-browser "firefox" >}} veya üstü için. Aynı paketlerin değerlerini bir web sayfasındaki alana yazar ve tarayıcı dışında hiçbir şey gerektirmez. [Chrome Web Mağazası](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [Microsoft Edge Eklentileri](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) veya [Firefox Eklentileri](https://addons.mozilla.org/firefox/addon/naughty-keyboard/) sayfasından kurun. Her sürüm uzantıyı üç dosya olarak da içerir: Chrome ve Edge için `nkb-extension_VERSION_chrome.zip`, Firefox için `nkb-extension_VERSION_firefox.zip` ve ikisinin de üretildiği kaynak kodu `nkb-extension_VERSION_source.tar.gz`. [Uzantının sayfası](/docs/browser-extension/) bu dosyalardan nasıl kurulacağını ve uzantının ne okuduğunu anlatır.

## Bir arşivde ne var?

Program, `LICENSE`, `README.md` ve programın içindeki her şeyin lisansını taşıyan `THIRD-PARTY-NOTICES.txt`. Dosyalar bir klasörün içinde değildir, bu yüzden her arşivi kendi klasörüne açın.

- **Windows.** Programlar zaman damgasıyla imzalıdır, bu yüzden Windows yayımcıyı gösterir. `nkb.exe` dosyasını terminalden çalıştırın ya da `nkb-gui.exe` dosyasını açın.
- **macOS.** Her program bir uygulama paketidir, `nkb.app` ya da `nkb-gui.app`. İmzalıdır, Apple tarafından noter onayından geçmiştir ve onay bileti içindedir. `./nkb` de çalışsın diye yanında bir bağlantı bulunur. Paketi ve bağlantıyı bir arada tutun. Sistem, paketinden çıkarılmış bir program kopyasını reddeder, çünkü imza paketin tamamını kapsar.
- **Linux.** Programlar imzalı değildir. Nereden geldiklerini her sürümün yanındaki onay belgeleri söyler. Palet bir masaüstü oturumu ister, X11 ya da Wayland.

## İndirdiğim dosyayı nasıl doğrularım?

Her sürümde her arşivin SHA-256 değeri ve iki imzalı onay belgesi bulunur: biri nasıl derlendiğini, diğeri her arşivin ne içerdiğini söyler. [İndirilen dosyayı doğrulama](/docs/verify-a-download/) sayfasında komutlar ve her birinin neyi kanıtladığı yazar.

## Kaynak koddan nasıl derlerim?

[Rust](https://rustup.rs/) {{< rust-version >}} veya üstü gerekir.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

Ardından komut satırı `target/release/nkb`, palet ise `target/release/nkb-gui` konumundadır. `cargo test --workspace` tüm testleri çalıştırır.
