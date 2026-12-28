---
title: Download
seoTitle: Download für Windows, macOS und Linux - ohne Installation
description: Naughty Keyboard für Windows, macOS oder Linux herunterladen. Zwei Programme, Palette und Kommandozeile, unter Windows und macOS signiert, ohne Installation.
lead: "Zwei Programme für drei Systeme. Archiv entpacken und starten: Es wird nichts installiert und nichts weiter gebraucht."
source: "4b6358b9610b"
---

## Gibt es schon eine Version?

Ja. Alle Versionen mit ihren Dateien stehen auf [der Seite mit den Versionen](https://github.com/donislawdev/Naughty-Keyboard/releases), die neueste immer unter [der neuesten Version](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Das Projekt ist noch in einer frühen Phase, und das Format der Pakete steht noch nicht endgültig fest: Eine spätere Version kann es ändern und sagt dann in ihren Hinweisen, wie.

## Welche Datei brauche ich?

`nkb-gui` ist die Palette, also das Fenster, das einen Wert in das aktuelle Feld tippt. `nkb` ist die Kommandozeile. Jede Version hat für jedes Programm und jedes System ein eigenes Archiv. `VERSION` steht unten für die Versionsnummer, zum Beispiel `0.7.0`:

{{< downloads >}}

Das Tippen in andere Fenster funktioniert unter Windows, macOS und Linux, und jedes System hat eigene Bedingungen: macOS braucht die Berechtigung für Bedienungshilfen, Linux eine X11-Sitzung oder eine Wayland-Sitzung mit laufendem IBus. Mehr dazu unter [Grenzen des Programms](/docs/limits/).

## Gibt es ein Installationsprogramm für Windows?

Ja, {{< installer >}}, mit beiden Programmen. Es fragt nach Administratorrechten, weil es für alle Konten des Computers installiert: Die Palette kommt als Naughty Keyboard ins Startmenü und `nkb` in die Systemvariable `PATH`, es läuft also in jedem neuen Terminal. Eine neuere Version installiert sich über die ältere. Wenn du das Programm in den Einstellungen unter Apps deinstallierst, bleiben deine Einstellungen erhalten.

## Gibt es eine Browser-Erweiterung?

Ja, für Chrome {{< oldest-browser "chrome" >}} oder neuer, Microsoft Edge und Firefox {{< oldest-browser "firefox" >}} oder neuer. Sie tippt die Werte derselben Pakete in ein Feld einer Webseite und braucht nichts außerhalb des Browsers. Installiere sie aus dem [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), aus den [Microsoft Edge-Add-Ons](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) oder von [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Jede Version enthält sie außerdem als drei Dateien: `nkb-extension_VERSION_chrome.zip` für Chrome und Edge, `nkb-extension_VERSION_firefox.zip` für Firefox und `nkb-extension_VERSION_source.tar.gz`, den Quellcode, aus dem beide gebaut werden. [Die Seite zur Browser-Erweiterung](/docs/browser-extension/) erklärt, wie man sie aus diesen Dateien installiert und was sie liest.

## Was ist in einem Archiv?

Das Programm, `LICENSE`, `README.md` und `THIRD-PARTY-NOTICES.txt` mit den Lizenzen von allem, was im Programm steckt. Die Dateien liegen nicht in einem Ordner, also entpacke jedes Archiv in einen eigenen.

- **Windows.** Die Programme sind mit Zeitstempel signiert, Windows nennt daher den Herausgeber. Starte `nkb.exe` im Terminal oder öffne `nkb-gui.exe`.
- **macOS.** Jedes Programm ist ein Bundle, `nkb.app` oder `nkb-gui.app`, signiert und von Apple notarisiert, mit dem Ticket im Inneren. Daneben liegt ein Link, damit auch `./nkb` funktioniert. Lass Bundle und Link zusammen. Eine Kopie des Programms außerhalb des Bundles lehnt das System ab, weil die Signatur für das ganze Bundle gilt.
- **Linux.** Die Programme sind nicht signiert. Woher sie stammen, sagen die Nachweise, die zu jeder Version gehören. Die Palette braucht eine Desktop-Sitzung, X11 oder Wayland.

## Wie prüfe ich einen Download?

Zu jeder Version gehören der SHA-256 jedes Archivs und zwei signierte Nachweise: einer darüber, wie gebaut wurde, und einer darüber, was in jedem Archiv steckt. Die Befehle und was sie jeweils beweisen, stehen unter [Einen Download prüfen](/docs/verify-a-download/).

## Wie baue ich es aus dem Quellcode?

Du brauchst [Rust](https://rustup.rs/) {{< rust-version >}} oder neuer.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

Die Kommandozeile liegt danach unter `target/release/nkb`, die Palette unter `target/release/nkb-gui`. `cargo test --workspace` startet alle Tests.
