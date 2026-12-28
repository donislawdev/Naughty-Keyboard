---
title: Télécharger
url: /fr/telecharger/
seoTitle: Télécharger pour Windows, macOS et Linux - sans installation
description: Téléchargez Naughty Keyboard pour Windows, macOS ou Linux. Deux programmes, la palette et la ligne de commande, signés sous Windows et macOS, sans installation.
lead: "Deux programmes pour trois systèmes. Décompressez l'archive et lancez\u00A0: rien ne s'installe et il ne faut rien d'autre."
source: "4b6358b9610b"
---

## Une version est-elle déjà publiée&nbsp;?

Oui. Toutes les versions, avec leurs fichiers, sont sur [la page des versions](https://github.com/donislawdev/Naughty-Keyboard/releases), et la plus récente est toujours [la dernière version](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). Le projet est encore jeune et le format des paquets n'est pas figé&nbsp;: une version ultérieure peut le changer, et ses notes diront comment.

## Quel fichier me faut-il&nbsp;?

`nkb-gui` est la palette, la fenêtre qui tape une valeur dans le champ où vous êtes. `nkb` est la ligne de commande. Chaque version a une archive par programme et par système, et `VERSION` remplace ci-dessous le numéro de version, par exemple `0.7.0`&nbsp;:

{{< downloads >}}

La frappe dans d'autres fenêtres fonctionne sous Windows, macOS et Linux, et chaque système a ses conditions&nbsp;: macOS demande l'autorisation Accessibilité, et Linux une session X11 ou une session Wayland avec IBus en marche. [Les limites du programme](/docs/limits/) en disent plus.

## Existe-t-il un installateur pour Windows&nbsp;?

Oui, {{< installer >}}, avec les deux programmes. Il demande les droits d'administrateur parce qu'il installe pour tous les comptes de l'ordinateur&nbsp;: la palette apparaît dans le menu Démarrer sous le nom Naughty Keyboard et `nkb` rejoint le `PATH` du système, il fonctionne donc dans tout nouveau terminal. Une version plus récente s'installe par-dessus l'ancienne, et si vous désinstallez depuis Paramètres, Applications, vos réglages sont conservés.

## Existe-t-il une extension de navigateur&nbsp;?

Oui, pour Chrome {{< oldest-browser "chrome" >}} ou plus récent, Microsoft Edge et Firefox {{< oldest-browser "firefox" >}} ou plus récent. Elle tape les valeurs des mêmes paquets dans un champ d'une page web et n'a besoin de rien en dehors du navigateur. Installez-la depuis le [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), les [modules complémentaires Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) ou les [modules Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Chaque version la contient aussi en trois fichiers&nbsp;: `nkb-extension_VERSION_chrome.zip` pour Chrome et Edge, `nkb-extension_VERSION_firefox.zip` pour Firefox et `nkb-extension_VERSION_source.tar.gz`, le code source dont les deux sont tirés. [La page de l'extension](/docs/browser-extension/) explique comment l'installer depuis ces fichiers et ce qu'elle lit.

## Que contient une archive&nbsp;?

Le programme, `LICENSE`, `README.md` et `THIRD-PARTY-NOTICES.txt`, qui donne la licence de tout ce que contient le programme. Les fichiers ne sont pas rangés dans un dossier, décompressez donc chaque archive dans un dossier à part.

- **Windows.** Les programmes sont signés et horodatés, Windows nomme donc l'éditeur. Lancez `nkb.exe` depuis un terminal ou ouvrez `nkb-gui.exe`.
- **macOS.** Chaque programme est un bundle, `nkb.app` ou `nkb-gui.app`, signé et notarisé par Apple, avec le ticket à l'intérieur. À côté se trouve un lien, pour que `./nkb` fonctionne aussi. Gardez le bundle et le lien ensemble. Le système refuse une copie du programme sortie de son bundle, car la signature couvre le bundle entier.
- **Linux.** Les programmes ne sont pas signés, et les attestations qui accompagnent chaque version disent d'où ils viennent. La palette a besoin d'une session de bureau, X11 ou Wayland.

## Comment vérifier un téléchargement&nbsp;?

Chaque version donne le SHA-256 de chaque archive et deux attestations signées&nbsp;: l'une sur la façon dont elle a été compilée, l'autre sur le contenu de chaque archive. [Vérifier un téléchargement](/docs/verify-a-download/) donne les commandes et ce que chacune prouve.

## Comment le compiler depuis les sources&nbsp;?

Il vous faut [Rust](https://rustup.rs/) {{< rust-version >}} ou plus récent.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

La ligne de commande se trouve ensuite dans `target/release/nkb` et la palette dans `target/release/nkb-gui`. `cargo test --workspace` lance tous les tests.
