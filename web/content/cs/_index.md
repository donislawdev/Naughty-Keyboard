+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: testovací data, která rozbijí formulář"
description = "Pište zapeklité testovací hodnoty do jakéhokoli pole jednou zkratkou: neviditelné mezery, nemožná data, vzorce, dlouhé texty. Zdarma, offline, open source."

[hero]
eyebrow = "GUI + CLI"
title = "Váš formulář funguje."
turn = "Dokud někdo nenapíše tohle."
lead = "**Naughty Keyboard** jednou zkratkou napíše další zapeklitou hodnotu do pole před vámi. {values} hodnot ve {packs} balíčcích, a každá říká, co obvykle rozbije a co místo toho udělá správná aplikace."
facts = [
  "Zdarma a open source, GPL-3.0",
  "Žádná telemetrie, žádné síťové připojení",
  "Píše ve Windows, macOS i Linuxu",
]
chord_says = "napíše další hodnotu"
rows_label = "Čtyři hodnoty a co udělají s formulářem"
rows = [
  { ref = "magic-values/word-null", says = "vrátí se prázdné" },
  { ref = "export-breakers/formula-equals", says = "vyexportuje se jako vzorec" },
  { ref = "dates-impossible/feb-30", says = "přeskočí na 2. března" },
  { ref = "whitespace/trailing-space", says = "účet nenalezen" },
]

[tools]
eyebrow = "Online nástroje"
title = "Zkontrolujte text přímo tady, bez instalace"
text = "Najděte skryté znaky, spočítejte ty viditelné, porovnejte dva stejně vypadající texty nebo vytvořte text přesné délky. Nástroje běží ve vašem prohlížeči a text stránku neopustí."

[catalogue]
eyebrow = "Katalog"
title = "Hodnoty, které váš formulář nikdy neviděl"
text = "Nejsou chytré ani tajné. Většina pochází od skutečných uživatelů a ze skutečných dat, několik je klasických kontrol escapování, a nikdo je nepíše ručně, protože je to otrava."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Testovací případy pro textové pole, hodnotu po hodnotě" }

[steps]
eyebrow = "Jak to funguje"
title = "Tři kroky a kurzor zůstane v poli"
items = [
  { title = "Klikněte do pole", text = "V jakékoli aplikaci: v prohlížeči, v programu na ploše, v terminálu." },
  { title = "Stiskněte", chord = "Alt+Shift+N", text = "Paleta vyprázdní řádek a napíše další hodnotu balíčku. Nikdy nepřebírá fokus klávesnice, takže kurzor zůstane tam, kam jste ho dali." },
  { title = "Podívejte se na výsledek", text = "Když hodnota něco rozbije, [[Alt+Shift+B]] zkopíruje blok hlášení do ticketu: která hodnota, jak byla napsaná, jak je velká a jestli dorazila celá." },
]

[packs]
eyebrow = "{packs} balíčků, {values} hodnot"
title = "Vyberte balíček podle toho, co testujete"
text = "Každá hodnota říká, co obvykle rozbije a co udělá správná aplikace. Balíčky lze používat zdarma pod licencí CC BY 4.0."
link = "Všechny balíčky a hodnoty"

[cli]
eyebrow = "Příkazový řádek"
title = "Vytvořeno i pro skripty"
text = "`nkb` vypíše jakýkoli balíček jako JSON, CSV nebo jednu hodnotu na řádek, escapovaně nebo syrově. Hodnoty jdou na standardní výstup a zpráva o nich na chybový výstup, takže přesměrovaný soubor obsahuje jen hodnoty. Každý příkaz má návratové kódy, podle kterých se může rozhodovat pipeline."
link = "Všechny příkazy a volby"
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
eyebrow = "Co nikdy nedělá"
title = "Nástroji, který píše do cizích oken, se musí dát věřit"
text = "Každý bod je slib a většinu z nich hlídá test v repozitáři, který při porušení zastaví sestavení."
link = "Co čte, co zapisuje a jak si to ověřit"
items = [
  { title = "Žádné síťové připojení", text = "Žádná telemetrie, žádné hledání aktualizací, za běhu se nic nestahuje." },
  { title = "Nečte obsah oken", text = "Jen druh prvku, který má fokus, a název souboru jeho programu. Nikdy titulek, text ani hodnotu." },
  { title = "Schránka jen na vaše přání", text = "Zapisují do ní blok hlášení, režim schránky a tlačítka Copy a čte ji jedno pole okna Tools, když do něj něco vložíte, vždy po stisku klávesy nebo kliknutí. Nikdy za vás nic nevloží do jiného programu." },
  { title = "Neodposlouchává klávesnici", text = "Zkratky jsou zaregistrované v systému, který hlásí jen tyto kombinace a žádnou jinou klávesu." },
  { title = "Žádná práva správce", text = "Nežádá o ně a svá vlastní oprávnění nezvyšuje." },
  { title = "Balíček platí celý, nebo vůbec", text = "Soubor balíčku se před čtením zkontroluje a při jakékoli chybě se odmítne." },
]

[cta]
title = "Najděte to dřív než vaši uživatelé"
text = "Zdarma, bez účtu, bez telemetrie. Paleta a příkazový řádek pro Windows, macOS a Linux."
+++
