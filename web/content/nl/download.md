---
title: Downloaden
url: /nl/downloaden/
seoTitle: Downloaden voor Windows, macOS en Linux - geen installatie
description: Download Naughty Keyboard voor Windows, macOS of Linux. Twee programma's, het palet en de opdrachtregel, ondertekend op Windows en macOS, zonder installatie.
lead: "Twee programma's voor drie systemen. Pak het archief uit en start het: er wordt niets geïnstalleerd en er is verder niets nodig."
source: "4b6358b9610b"
---

## Is er al een versie uitgebracht?

Ja. Alle versies, met hun bestanden, staan op [de pagina met versies](https://github.com/donislawdev/Naughty-Keyboard/releases), en de nieuwste is altijd [de laatste versie](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Het project staat nog aan het begin en het formaat van de pakketten ligt niet vast: een latere versie kan het veranderen, en in de notities staat dan hoe.

## Welk bestand heb ik nodig?

`nkb-gui` is het palet, het venster dat een waarde typt in het veld waarin je staat. `nkb` is de opdrachtregel. Elke versie heeft één archief per programma en per systeem, en `VERSION` staat hieronder voor het versienummer, bijvoorbeeld `0.7.0`:

{{< downloads >}}

Typen in andere vensters werkt op Windows, macOS en Linux, en elk systeem heeft zijn voorwaarden: macOS vraagt om de toestemming Toegankelijkheid, en Linux om een X11-sessie of een Wayland-sessie waarin IBus draait. [De grenzen van het programma](/docs/limits/) vertelt de rest.

## Is er een installatieprogramma voor Windows?

Ja, {{< installer >}}, met beide programma's. Het vraagt om beheerdersrechten omdat het voor alle accounts op de computer installeert: het palet staat dan als Naughty Keyboard in het menu Start en `nkb` komt in het `PATH` van het systeem, dus het werkt in elke nieuwe terminal. Een nieuwere versie installeer je over de oude heen, en als je het via Instellingen, Apps verwijdert, blijven je instellingen bewaard.

## Is er een browserextensie?

Ja, voor Chrome {{< oldest-browser "chrome" >}} of nieuwer, Microsoft Edge en Firefox {{< oldest-browser "firefox" >}} of nieuwer. Die typt de waarden uit dezelfde pakketten in een veld van een webpagina en heeft buiten de browser niets nodig. Installeer de extensie uit de [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), de [Microsoft Edge-invoegtoepassingen](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) of de [Firefox-add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Elke versie bevat de extensie ook als drie bestanden: `nkb-extension_VERSION_chrome.zip` voor Chrome en Edge, `nkb-extension_VERSION_firefox.zip` voor Firefox en `nkb-extension_VERSION_source.tar.gz`, de broncode waaruit beide komen. [De pagina over de extensie](/docs/browser-extension/) legt uit hoe je die bestanden installeert en wat de extensie leest.

## Wat zit er in een archief?

Het programma, `LICENSE`, `README.md` en `THIRD-PARTY-NOTICES.txt`, met de licentie van alles wat in het programma zit. De bestanden zitten niet in een map, dus pak elk archief uit in een eigen map.

- **Windows.** De programma's zijn ondertekend, met tijdstempel, dus Windows noemt de uitgever. Start `nkb.exe` vanuit een terminal of open `nkb-gui.exe`.
- **macOS.** Elk programma is een appbundel, `nkb.app` of `nkb-gui.app`, ondertekend en door Apple genotariseerd, met het ticket erin. Ernaast staat een koppeling, zodat `./nkb` ook werkt. Houd de bundel en de koppeling bij elkaar. Het systeem weigert een kopie van het programma die uit de bundel is gehaald, omdat de handtekening over de hele bundel gaat.
- **Linux.** De programma's zijn niet ondertekend, en de verklaringen bij elke versie zeggen waar ze vandaan komen. Het palet heeft een bureaubladsessie nodig, X11 of Wayland.

## Hoe controleer ik een download?

Bij elke versie staan de SHA-256 van elk archief en twee ondertekende verklaringen: een over hoe het is gebouwd en een over wat elk archief bevat. [Een download controleren](/docs/verify-a-download/) heeft de opdrachten en wat elk ervan bewijst.

## Hoe bouw ik het uit de broncode?

Je hebt [Rust](https://rustup.rs/) {{< rust-version >}} of nieuwer nodig.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

De opdrachtregel staat daarna in `target/release/nkb` en het palet in `target/release/nkb-gui`. `cargo test --workspace` draait alle tests.
