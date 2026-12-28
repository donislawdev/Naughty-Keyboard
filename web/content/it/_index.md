+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: dati di test che rompono i moduli"
description = "Digita valori di test difficili in qualsiasi campo con una scorciatoia: spazi invisibili, date impossibili, formule, testi lunghi. Gratis e offline."

[hero]
eyebrow = "GUI + CLI"
title = "Il tuo modulo funziona."
turn = "Finché qualcuno non digita questo."
lead = "**Naughty Keyboard** digita il prossimo valore difficile nel campo che hai davanti, con una sola scorciatoia. {values} valori in {packs} pacchetti, e ognuno dice che cosa rompe di solito e che cosa fa invece un'applicazione corretta."
facts = [
  "Gratis e open source, GPL-3.0",
  "Nessuna telemetria, nessuna connessione di rete",
  "Digita su Windows, macOS e Linux",
]
chord_says = "digita il valore successivo"
rows_label = "Quattro valori e che cosa fanno a un modulo"
rows = [
  { ref = "magic-values/word-null", says = "torna vuoto" },
  { ref = "export-breakers/formula-equals", says = "si esporta come formula" },
  { ref = "dates-impossible/feb-30", says = "diventa il 2 marzo" },
  { ref = "whitespace/trailing-space", says = "account non trovato" },
]

[tools]
eyebrow = "Strumenti online"
title = "Controlla un testo qui, senza installare niente"
text = "Trova i caratteri nascosti, conta quelli che vedi, confronta due testi che sembrano uguali o crea un testo di lunghezza esatta. Gli strumenti funzionano nel browser e il testo non lascia la pagina."

[catalogue]
eyebrow = "Il catalogo"
title = "Valori che il tuo modulo non ha mai visto"
text = "Non sono né ingegnosi né segreti. La maggior parte viene da utenti e dati reali, alcuni sono i controlli classici dell'escaping, e nessuno li digita a mano perché è noioso."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Casi di test per un campo di testo, valore per valore" }

[steps]
eyebrow = "Come funziona"
title = "Tre passi, e il cursore non esce dal campo"
items = [
  { title = "Fai clic in un campo", text = "In qualsiasi applicazione: un browser, un programma desktop, un terminale." },
  { title = "Premi", chord = "Alt+Shift+N", text = "La palette svuota la riga e digita il valore successivo del pacchetto. Non prende mai il focus della tastiera, quindi il cursore resta dove lo hai messo." },
  { title = "Guarda il risultato", text = "Quando un valore rompe qualcosa, [[Alt+Shift+B]] copia un blocco di segnalazione per il ticket: quale valore, come è stato digitato, quanto è grande e se è arrivato tutto." },
]

[packs]
eyebrow = "{packs} pacchetti, {values} valori"
title = "Scegli un pacchetto in base a quello che stai testando"
text = "Ogni valore dice che cosa rompe di solito e che cosa fa un'applicazione corretta. I pacchetti si possono usare gratis con licenza CC BY 4.0."
link = "Tutti i pacchetti e i valori"

[cli]
eyebrow = "Riga di comando"
title = "Pensato anche per gli script"
text = "`nkb` stampa qualsiasi pacchetto come JSON, CSV o un valore per riga, con escape o così com'è. I valori vanno sullo standard output e il resoconto sullo standard error, quindi un file reindirizzato contiene solo valori. Ogni comando ha codici di uscita su cui una pipeline può decidere."
link = "Tutti i comandi e le opzioni"
terminal_title = "nkb emit"
terminal = """
$ nkb emit magic-values --format lines > magic-values.txt
nkb emit: 12 values, 47 code points, 47 bytes
$ head -4 magic-values.txt
no
null
true
NaN"""

[promises]
eyebrow = "Che cosa non fa mai"
title = "Uno strumento che scrive nelle altre finestre deve meritare fiducia"
text = "Ognuno di questi punti è una promessa, e quasi tutti sono sorvegliati da un test nel repository che blocca la build se vengono infranti."
link = "Che cosa legge, che cosa scrive e come verificarlo"
items = [
  { title = "Nessuna connessione di rete", text = "Nessuna telemetria, nessuna ricerca di aggiornamenti, niente scaricato mentre è in funzione." },
  { title = "Non legge il contenuto delle finestre", text = "Solo il tipo di controllo che ha il focus e il nome del file del suo programma. Mai un titolo, un testo o un valore." },
  { title = "Gli appunti solo quando lo chiedi", text = "Il blocco di segnalazione, la modalità appunti e i pulsanti Copy ci scrivono, e una casella della finestra Tools li legge quando incolli qualcosa, sempre dopo un tasto o un clic. Non incolla mai niente in un altro programma al posto tuo." },
  { title = "Nessuna intercettazione della tastiera", text = "Le sue scorciatoie sono registrate nel sistema, che gli segnala solo quelle combinazioni e nessun altro tasto." },
  { title = "Nessun diritto di amministratore", text = "Non li chiede e non aumenta i propri privilegi." },
  { title = "Un pacchetto vale intero o non vale", text = "Un file di pacchetto viene controllato prima di essere letto e rifiutato al primo errore." },
]

[cta]
title = "Trovalo prima dei tuoi utenti"
text = "Gratis, senza account e senza telemetria. La palette e la riga di comando, per Windows, macOS e Linux."
+++
