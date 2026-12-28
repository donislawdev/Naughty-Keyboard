---
title: Baixar
url: /pt-br/baixar/
seoTitle: Baixar para Windows, macOS e Linux - sem instalação
description: Baixe o Naughty Keyboard para Windows, macOS ou Linux. Dois programas, a paleta e a linha de comando, assinados no Windows e no macOS, sem instalar nada.
lead: "Dois programas para três sistemas. Descompacte o arquivo e execute: nada é instalado e nada mais é necessário."
source: "4b6358b9610b"
---

## Já existe uma versão publicada?

Sim. Todas as versões, com seus arquivos, estão na [página de versões](https://github.com/donislawdev/Naughty-Keyboard/releases), e a mais recente é sempre [a última versão](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). O projeto ainda está no começo e o formato dos pacotes não é definitivo: uma versão futura pode mudá-lo, e as notas dela vão dizer como.

## De qual arquivo eu preciso?

`nkb-gui` é a paleta, a janela que digita um valor no campo em que você está. `nkb` é a linha de comando. Cada versão tem um arquivo compactado por programa e por sistema, e `VERSION` abaixo representa o número da versão, por exemplo `0.7.0`:

{{< downloads >}}

Digitar em outras janelas funciona no Windows, macOS e Linux, e cada sistema tem suas condições: o macOS precisa da permissão de Acessibilidade, e o Linux, de uma sessão X11 ou de uma sessão Wayland com o IBus em execução. [Os limites do programa](/docs/limits/) explicam o resto.

## Existe um instalador para Windows?

Sim, {{< installer >}}, com os dois programas. Ele pede direitos de administrador porque instala para todas as contas do computador: a paleta aparece no menu Iniciar como Naughty Keyboard e o `nkb` entra no `PATH` do sistema, então funciona em qualquer terminal novo. Uma versão mais recente é instalada por cima da anterior, e ao desinstalar em Configurações, Aplicativos, seus ajustes são mantidos.

## Existe uma extensão para o navegador?

Sim, para Chrome {{< oldest-browser "chrome" >}} ou mais recente, Microsoft Edge e Firefox {{< oldest-browser "firefox" >}} ou mais recente. Ela digita os valores dos mesmos pacotes em um campo de uma página e não precisa de nada fora do navegador. Instale pela [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), pelos [Complementos do Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) ou pelos [complementos do Firefox](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Cada versão também a traz em três arquivos: `nkb-extension_VERSION_chrome.zip` para Chrome e Edge, `nkb-extension_VERSION_firefox.zip` para Firefox e `nkb-extension_VERSION_source.tar.gz`, o código-fonte de onde os dois saem. [A página da extensão](/docs/browser-extension/) explica como instalá-la a partir desses arquivos e o que ela lê.

## O que há em um arquivo compactado?

O programa, `LICENSE`, `README.md` e `THIRD-PARTY-NOTICES.txt`, com a licença de tudo o que o programa contém. Eles não vêm dentro de uma pasta, então descompacte cada arquivo em uma pasta própria.

- **Windows.** Os programas são assinados, com carimbo de data e hora, então o Windows mostra quem os publica. Execute `nkb.exe` em um terminal ou abra `nkb-gui.exe`.
- **macOS.** Cada programa é um pacote de aplicativo, `nkb.app` ou `nkb-gui.app`, assinado e notarizado pela Apple, com o tíquete incluído. Ao lado há um link, para que `./nkb` também funcione. Mantenha o pacote e o link juntos. O sistema recusa uma cópia do programa tirada do pacote, porque a assinatura cobre o pacote inteiro.
- **Linux.** Os programas não são assinados, e as declarações que acompanham cada versão dizem de onde eles vêm. A paleta precisa de uma sessão de desktop, X11 ou Wayland.

## Como verifico um download?

Cada versão traz o SHA-256 de cada arquivo e duas declarações assinadas: uma sobre como ele foi compilado e outra sobre o que cada arquivo contém. [Verificar um download](/docs/verify-a-download/) tem os comandos e o que cada um prova.

## Como compilo a partir do código-fonte?

Você precisa do [Rust](https://rustup.rs/) {{< rust-version >}} ou mais recente.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

A linha de comando fica em `target/release/nkb` e a paleta em `target/release/nkb-gui`. `cargo test --workspace` executa todos os testes.
