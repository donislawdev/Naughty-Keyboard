+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: date de test care strică formularele"
description = "Scrie valori de test dificile în orice câmp cu o singură scurtătură: spații invizibile, date imposibile, formule, texte lungi. Gratuit și fără internet."

[hero]
eyebrow = "GUI + CLI"
title = "Formularul tău funcționează."
turn = "Până când cineva scrie asta."
lead = "**Naughty Keyboard** scrie următoarea valoare dificilă în câmpul din fața ta, cu o singură scurtătură. {values} de valori în {packs} de pachete, și fiecare spune ce strică de obicei și ce face în schimb o aplicație corectă."
facts = [
  "Gratuit și open source, GPL-3.0",
  "Fără telemetrie, fără conexiune la rețea",
  "Scrie pe Windows, macOS și Linux",
]
chord_says = "scrie valoarea următoare"
rows_label = "Patru valori și ce fac ele cu un formular"
rows = [
  { ref = "magic-values/word-null", says = "se întoarce gol" },
  { ref = "export-breakers/formula-equals", says = "se exportă ca formulă" },
  { ref = "dates-impossible/feb-30", says = "devine 2 martie" },
  { ref = "whitespace/trailing-space", says = "contul nu a fost găsit" },
]

[tools]
eyebrow = "Instrumente online"
title = "Verifică un text chiar aici, fără să instalezi nimic"
text = "Găsește caracterele ascunse, numără-le pe cele vizibile, compară două texte care par la fel sau creează un text de lungime exactă. Instrumentele rulează în browserul tău, iar textul nu părăsește pagina."

[catalogue]
eyebrow = "Catalogul"
title = "Valori pe care formularul tău nu le-a văzut niciodată"
text = "Nu sunt nici ingenioase, nici secrete. Cele mai multe vin de la utilizatori reali și din date reale, câteva sunt verificările clasice de escapare, și nimeni nu le scrie de mână, pentru că e plictisitor."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Cazuri de test pentru un câmp de text, valoare cu valoare" }

[steps]
eyebrow = "Cum funcționează"
title = "Trei pași, iar cursorul rămâne în câmp"
items = [
  { title = "Fă clic într-un câmp", text = "În orice aplicație: un browser, un program desktop, un terminal." },
  { title = "Apasă", chord = "Alt+Shift+N", text = "Paleta golește rândul și scrie următoarea valoare din pachet. Nu preia niciodată focusul tastaturii, așa că cursorul rămâne unde l-ai pus." },
  { title = "Privește rezultatul", text = "Când o valoare strică ceva, [[Alt+Shift+B]] copiază un bloc de raport pentru tichet: ce valoare, cum a fost scrisă, cât de mare e și dacă a ajuns în întregime." },
]

[packs]
eyebrow = "{packs} de pachete, {values} de valori"
title = "Alege un pachet după ceea ce testezi"
text = "Fiecare valoare spune ce strică de obicei și ce face o aplicație corectă. Pachetele se pot folosi gratuit sub licența CC BY 4.0."
link = "Toate pachetele și valorile"

[cli]
eyebrow = "Linia de comandă"
title = "Făcut și pentru scripturi"
text = "`nkb` afișează orice pachet ca JSON, CSV sau o valoare pe rând, escapată sau brută. Valorile merg la ieșirea standard, iar raportul la ieșirea de erori, așa că un fișier redirecționat conține doar valori. Fiecare comandă are coduri de ieșire după care un pipeline poate decide."
link = "Toate comenzile și opțiunile"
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
eyebrow = "Ce nu face niciodată"
title = "Un instrument care scrie în alte ferestre trebuie să merite încrederea"
text = "Fiecare punct este o promisiune, iar pe cele mai multe le păzește un test din repository, care oprește compilarea dacă promisiunea e încălcată."
link = "Ce citește, ce scrie și cum verifici"
items = [
  { title = "Nicio conexiune la rețea", text = "Fără telemetrie, fără căutare de actualizări, nimic descărcat în timp ce rulează." },
  { title = "Nu citește conținutul ferestrelor", text = "Doar tipul controlului care are focusul și numele fișierului programului său. Niciodată un titlu, un text sau o valoare." },
  { title = "Clipboardul, doar când ceri", text = "Blocul de raport, modul clipboard și butoanele Copy scriu în el, iar o casetă din fereastra Tools îl citește când lipești ceva, întotdeauna după o tastă sau un clic. Nu lipește niciodată nimic în alt program în locul tău." },
  { title = "Nu interceptează tastatura", text = "Scurtăturile sunt înregistrate în sistem, care anunță doar aceste combinații și nicio altă tastă." },
  { title = "Fără drepturi de administrator", text = "Nu le cere și nu își ridică singur privilegiile." },
  { title = "Un pachet e valabil întreg sau deloc", text = "Un fișier de pachet este verificat înainte de a fi citit și refuzat la orice eroare." },
]

[cta]
title = "Găsește problema înaintea utilizatorilor"
text = "Gratuit, fără cont, fără telemetrie. Paleta și linia de comandă, pentru Windows, macOS și Linux."
+++
