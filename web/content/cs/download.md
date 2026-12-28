---
title: Stáhnout
url: /cs/stahnout/
seoTitle: Stáhnout pro Windows, macOS a Linux - bez instalace
description: Stáhněte si Naughty Keyboard pro Windows, macOS nebo Linux. Dva programy, paleta a příkazový řádek, podepsané ve Windows a macOS, bez instalace.
lead: "Dva programy pro tři systémy. Rozbalte archiv a spusťte: nic se neinstaluje a nic dalšího není potřeba."
source: "4b6358b9610b"
---

## Vyšla už nějaká verze?

Ano. Všechny verze i s jejich soubory jsou na [stránce verzí](https://github.com/donislawdev/Naughty-Keyboard/releases) a nejnovější je vždy [poslední verze](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Projekt je zatím na začátku a formát balíčků není konečný: pozdější verze ho může změnit a v jejích poznámkách bude napsáno jak.

## Který soubor potřebuji?

`nkb-gui` je paleta, okno, které píše hodnotu do pole, ve kterém právě jste. `nkb` je příkazový řádek. Každá verze má jeden archiv pro každý program a systém a `VERSION` níže zastupuje číslo verze, například `0.7.0`:

{{< downloads >}}

Psaní do cizích oken funguje ve Windows, macOS i Linuxu a každý systém má své podmínky: macOS potřebuje oprávnění Zpřístupnění a Linux relaci X11 nebo relaci Wayland s běžícím IBusem. Víc říkají [omezení programu](/docs/limits/).

## Je k dispozici instalátor pro Windows?

Ano, {{< installer >}}, s oběma programy. Žádá o práva správce, protože instaluje pro všechny účty v počítači: paleta je pak v nabídce Start pod názvem Naughty Keyboard a `nkb` se přidá do systémové proměnné `PATH`, takže funguje v každém novém terminálu. Novější verze se nainstaluje přes starší, a když program odinstalujete v Nastavení, Aplikace, vaše nastavení zůstane.

## Existuje rozšíření pro prohlížeč?

Ano, pro Chrome {{< oldest-browser "chrome" >}} nebo novější, Microsoft Edge a Firefox {{< oldest-browser "firefox" >}} nebo novější. Píše hodnoty ze stejných balíčků do pole na webové stránce a mimo prohlížeč nic nepotřebuje. Nainstalujte ho z [Internetového obchodu Chrome](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), z [doplňků Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) nebo z [doplňků Firefoxu](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Každá verze ho obsahuje i jako tři soubory: `nkb-extension_VERSION_chrome.zip` pro Chrome a Edge, `nkb-extension_VERSION_firefox.zip` pro Firefox a `nkb-extension_VERSION_source.tar.gz`, zdrojový kód, ze kterého oba vznikají. [Stránka o rozšíření](/docs/browser-extension/) říká, jak ho z těchto souborů nainstalovat a co čte.

## Co je v archivu?

Program, `LICENSE`, `README.md` a `THIRD-PARTY-NOTICES.txt` s licencí všeho, co je v programu. Soubory nejsou ve složce, takže každý archiv rozbalte do samostatné složky.

- **Windows.** Programy jsou podepsané, s časovým razítkem, takže Windows ukáže vydavatele. Spusťte `nkb.exe` z terminálu nebo otevřete `nkb-gui.exe`.
- **macOS.** Každý program je balík aplikace, `nkb.app` nebo `nkb-gui.app`, podepsaný a notářsky ověřený společností Apple, s lístkem uvnitř. Vedle je odkaz, aby fungovalo i `./nkb`. Balík a odkaz nechte pohromadě. Kopii programu vyjmutou z balíku systém odmítne, protože podpis platí pro celý balík.
- **Linux.** Programy nejsou podepsané a prohlášení u každé verze říkají, odkud pocházejí. Paleta potřebuje relaci s plochou, X11 nebo Wayland.

## Jak si stažený soubor ověřím?

Každá verze uvádí SHA-256 každého archivu a dvě podepsaná prohlášení: jedno o tom, jak byl sestaven, a druhé o tom, co který archiv obsahuje. [Ověření staženého souboru](/docs/verify-a-download/) uvádí příkazy a co který z nich dokazuje.

## Jak ho sestavím ze zdrojového kódu?

Potřebujete [Rust](https://rustup.rs/) {{< rust-version >}} nebo novější.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

Příkazový řádek je pak v `target/release/nkb` a paleta v `target/release/nkb-gui`. `cargo test --workspace` spustí všechny testy.
