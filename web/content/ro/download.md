---
title: Descarcă
url: /ro/descarca/
seoTitle: Descarcă pentru Windows, macOS și Linux - fără instalare
description: Descarcă Naughty Keyboard pentru Windows, macOS sau Linux. Două programe, paleta și linia de comandă, semnate pe Windows și macOS, fără instalare.
lead: "Două programe pentru trei sisteme. Dezarhivează și pornește: nu se instalează nimic și nu mai e nevoie de altceva."
source: "4b6358b9610b"
---

## Există deja o versiune publicată?

Da. Toate versiunile, cu fișierele lor, sunt pe [pagina versiunilor](https://github.com/donislawdev/Naughty-Keyboard/releases), iar cea mai recentă este mereu [ultima versiune](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Proiectul este încă la început, iar formatul pachetelor nu este definitiv: o versiune viitoare îl poate schimba, iar notele ei vor spune cum.

## Ce fișier îmi trebuie?

`nkb-gui` este paleta, fereastra care scrie o valoare în câmpul în care te afli. `nkb` este linia de comandă. Fiecare versiune are câte o arhivă pentru fiecare program și sistem, iar `VERSION` de mai jos ține locul numărului versiunii, de exemplu `0.7.0`:

{{< downloads >}}

Scrierea în alte ferestre funcționează pe Windows, macOS și Linux, iar fiecare sistem are condițiile lui: macOS are nevoie de permisiunea Accesibilitate, iar Linux de o sesiune X11 sau de o sesiune Wayland în care rulează IBus. [Limitele programului](/docs/limits/) spun restul.

## Există un program de instalare pentru Windows?

Da, {{< installer >}}, cu ambele programe. Cere drepturi de administrator pentru că instalează pentru toate conturile de pe calculator: paleta apare în meniul Start ca Naughty Keyboard, iar `nkb` intră în `PATH`-ul sistemului, așa că funcționează în orice terminal nou. O versiune mai nouă se instalează peste cea veche, iar dacă o dezinstalezi din Setări, Aplicații, setările tale rămân.

## Există o extensie pentru browser?

Da, pentru Chrome {{< oldest-browser "chrome" >}} sau mai nou, Microsoft Edge și Firefox {{< oldest-browser "firefox" >}} sau mai nou. Scrie valorile din aceleași pachete într-un câmp al unei pagini web și nu are nevoie de nimic în afara browserului. Instaleaz-o din [Magazinul web Chrome](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), din [programele de completare Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) sau din [suplimentele Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Fiecare versiune o conține și ca trei fișiere: `nkb-extension_VERSION_chrome.zip` pentru Chrome și Edge, `nkb-extension_VERSION_firefox.zip` pentru Firefox și `nkb-extension_VERSION_source.tar.gz`, codul sursă din care ies ambele. [Pagina extensiei](/docs/browser-extension/) spune cum o instalezi din aceste fișiere și ce citește.

## Ce conține o arhivă?

Programul, `LICENSE`, `README.md` și `THIRD-PARTY-NOTICES.txt`, cu licența fiecărui lucru din program. Fișierele nu sunt puse într-un dosar, așa că dezarhivează fiecare arhivă în dosarul ei.

- **Windows.** Programele sunt semnate, cu marcaj temporal, așa că Windows arată cine le publică. Pornește `nkb.exe` dintr-un terminal sau deschide `nkb-gui.exe`.
- **macOS.** Fiecare program este un pachet de aplicație, `nkb.app` sau `nkb-gui.app`, semnat și notarizat de Apple, cu tichetul inclus. Alături se află o legătură, ca să funcționeze și `./nkb`. Ține pachetul și legătura împreună. Sistemul refuză o copie a programului scoasă din pachet, pentru că semnătura acoperă pachetul întreg.
- **Linux.** Programele nu sunt semnate, iar atestările de la fiecare versiune spun de unde provin. Paleta are nevoie de o sesiune grafică, X11 sau Wayland.

## Cum verific un fișier descărcat?

Fiecare versiune conține SHA-256 pentru fiecare arhivă și două atestări semnate: una despre cum a fost compilată, alta despre ce conține fiecare arhivă. [Verificarea unui fișier descărcat](/docs/verify-a-download/) are comenzile și ce dovedește fiecare.

## Cum îl compilez din codul sursă?

Ai nevoie de [Rust](https://rustup.rs/) {{< rust-version >}} sau mai nou.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

Linia de comandă se află apoi în `target/release/nkb`, iar paleta în `target/release/nkb-gui`. `cargo test --workspace` rulează toate testele.
