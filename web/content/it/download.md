---
title: Download
seoTitle: Download per Windows, macOS e Linux - senza installazione
description: Scarica Naughty Keyboard per Windows, macOS o Linux. Due programmi, la palette e la riga di comando, firmati su Windows e macOS, senza installare niente.
lead: "Due programmi per tre sistemi. Decomprimi l'archivio e avvialo: non si installa niente e non serve altro."
source: "4b6358b9610b"
---

## C'è già una versione pubblicata?

Sì. Tutte le versioni, con i loro file, sono nella [pagina delle versioni](https://github.com/donislawdev/Naughty-Keyboard/releases), e la più recente è sempre [l'ultima versione](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Il progetto è ancora agli inizi e il formato dei pacchetti non è definitivo: una versione successiva può cambiarlo, e le sue note diranno come.

## Quale file mi serve?

`nkb-gui` è la palette, la finestra che digita un valore nel campo in cui ti trovi. `nkb` è la riga di comando. Ogni versione ha un archivio per programma e per sistema, e `VERSION` qui sotto sta per il numero di versione, per esempio `0.7.0`:

{{< downloads >}}

Digitare nelle altre finestre funziona su Windows, macOS e Linux, e ogni sistema ha le sue condizioni: macOS richiede il permesso Accessibilità, Linux una sessione X11 o una sessione Wayland con IBus attivo. [I limiti del programma](/docs/limits/) spiegano il resto.

## C'è un programma di installazione per Windows?

Sì, {{< installer >}}, con entrambi i programmi. Chiede i diritti di amministratore perché installa per tutti gli account del computer: la palette compare nel menu Start come Naughty Keyboard e `nkb` entra nel `PATH` di sistema, quindi funziona in ogni nuovo terminale. Una versione più recente si installa sopra la precedente, e se la disinstalli da Impostazioni, App, le tue impostazioni restano.

## C'è un'estensione per il browser?

Sì, per Chrome {{< oldest-browser "chrome" >}} o successivo, Microsoft Edge e Firefox {{< oldest-browser "firefox" >}} o successivo. Digita i valori degli stessi pacchetti in un campo di una pagina web e non ha bisogno di niente fuori dal browser. Installala dal [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), dai [componenti aggiuntivi di Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) o dai [componenti aggiuntivi di Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Ogni versione la contiene anche in tre file: `nkb-extension_VERSION_chrome.zip` per Chrome ed Edge, `nkb-extension_VERSION_firefox.zip` per Firefox e `nkb-extension_VERSION_source.tar.gz`, il codice sorgente da cui nascono entrambi. [La pagina dell'estensione](/docs/browser-extension/) spiega come installarla da questi file e che cosa legge.

## Che cosa contiene un archivio?

Il programma, `LICENSE`, `README.md` e `THIRD-PARTY-NOTICES.txt`, con la licenza di tutto ciò che il programma contiene. I file non sono dentro una cartella, quindi decomprimi ogni archivio in una cartella a parte.

- **Windows.** I programmi sono firmati, con marca temporale, quindi Windows mostra chi li pubblica. Avvia `nkb.exe` da un terminale o apri `nkb-gui.exe`.
- **macOS.** Ogni programma è un bundle, `nkb.app` o `nkb-gui.app`, firmato e autenticato da Apple, con il ticket incluso. Accanto c'è un collegamento, così funziona anche `./nkb`. Tieni insieme il bundle e il collegamento. Il sistema rifiuta una copia del programma tolta dal suo bundle, perché la firma copre l'intero bundle.
- **Linux.** I programmi non sono firmati, e le attestazioni che accompagnano ogni versione dicono da dove vengono. La palette ha bisogno di una sessione desktop, X11 o Wayland.

## Come verifico un download?

Ogni versione riporta lo SHA-256 di ogni archivio e due attestazioni firmate: una su come è stato compilato, l'altra su che cosa contiene ogni archivio. [Verificare un download](/docs/verify-a-download/) ha i comandi e spiega che cosa dimostra ciascuno.

## Come lo compilo dal codice sorgente?

Serve [Rust](https://rustup.rs/) {{< rust-version >}} o successivo.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

La riga di comando si trova poi in `target/release/nkb` e la palette in `target/release/nkb-gui`. `cargo test --workspace` esegue tutti i test.
