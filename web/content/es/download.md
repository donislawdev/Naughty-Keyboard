---
title: Descargar
url: /es/descargar/
seoTitle: Descargar para Windows, macOS y Linux - sin instalación
description: Descarga Naughty Keyboard para Windows, macOS o Linux. Dos programas, la paleta y la línea de comandos, firmados en Windows y macOS, sin nada que instalar.
lead: "Dos programas para tres sistemas. Descomprime el archivo y ejecútalo: no se instala nada ni hace falta nada más."
source: "4b6358b9610b"
---

## ¿Ya hay una versión publicada?

Sí. Todas las versiones, con sus archivos, están en [la página de versiones](https://github.com/donislawdev/Naughty-Keyboard/releases), y la más reciente es siempre [la última versión](https://github.com/donislawdev/Naughty-Keyboard/releases/latest). El proyecto está todavía en una fase temprana y el formato de los paquetes aún no es definitivo: una versión posterior puede cambiarlo, y sus notas dirán cómo.

## ¿Qué archivo necesito?

`nkb-gui` es la paleta, la ventana que escribe un valor en el campo en el que estás. `nkb` es la línea de comandos. Cada versión tiene un archivo comprimido por programa y sistema, y `VERSION` representa abajo el número de versión, por ejemplo `0.7.0`:

{{< downloads >}}

Escribir en otras ventanas funciona en Windows, macOS y Linux, y cada sistema tiene sus condiciones: macOS necesita el permiso de Accesibilidad, y Linux, una sesión X11 o una sesión Wayland con IBus en marcha. Hay más detalles en [los límites del programa](/docs/limits/).

## ¿Hay un instalador para Windows?

Sí, {{< installer >}}, con los dos programas. Pide permisos de administrador porque instala para todas las cuentas del equipo: la paleta aparece en el menú Inicio como Naughty Keyboard y `nkb` se añade al `PATH` del sistema, así que funciona en cualquier terminal nueva. Una versión más reciente se instala sobre la anterior, y al desinstalarlo desde Configuración, Aplicaciones, tus ajustes se conservan.

## ¿Hay una extensión para el navegador?

Sí, para Chrome {{< oldest-browser "chrome" >}} o posterior, Microsoft Edge y Firefox {{< oldest-browser "firefox" >}} o posterior. Escribe los valores de los mismos paquetes en un campo de una página web y no necesita nada fuera del navegador. Instálala desde [Chrome Web Store](https://chromewebstore.google.com/detail/naughty-keyboard/lihjaoiogegjhhggmajhfoflcbhldaoc), [Complementos de Microsoft Edge](https://microsoftedge.microsoft.com/addons/detail/naughty-keyboard/idjifmlbchekbflmabdljhbambdfeokb) o [Firefox Add-ons](https://addons.mozilla.org/firefox/addon/naughty-keyboard/). Cada versión la incluye además en tres archivos: `nkb-extension_VERSION_chrome.zip` para Chrome y Edge, `nkb-extension_VERSION_firefox.zip` para Firefox y `nkb-extension_VERSION_source.tar.gz`, el código fuente del que salen los dos. [La página de la extensión](/docs/browser-extension/) explica cómo instalarla desde esos archivos y qué lee.

## ¿Qué contiene un archivo comprimido?

El programa, `LICENSE`, `README.md` y `THIRD-PARTY-NOTICES.txt`, con la licencia de todo lo que lleva dentro el programa. No vienen dentro de una carpeta, así que descomprime cada archivo en una carpeta propia.

- **Windows.** Los programas están firmados, con marca de tiempo, así que Windows muestra quién los publica. Ejecuta `nkb.exe` desde una terminal o abre `nkb-gui.exe`.
- **macOS.** Cada programa es un paquete de aplicación, `nkb.app` o `nkb-gui.app`, firmado y notarizado por Apple, con el tíquet incluido. Al lado hay un enlace, para que `./nkb` también funcione. Mantén juntos el paquete y el enlace. El sistema rechaza una copia del programa sacada de su paquete, porque la firma cubre el paquete entero.
- **Linux.** Los programas no están firmados, y las declaraciones que acompañan a cada versión dicen de dónde vienen. La paleta necesita una sesión de escritorio, X11 o Wayland.

## ¿Cómo compruebo una descarga?

Cada versión incluye el SHA-256 de cada archivo y dos declaraciones firmadas: una sobre cómo se compiló y otra sobre lo que contiene cada archivo. En [Comprobar una descarga](/docs/verify-a-download/) están los comandos y lo que demuestra cada uno.

## ¿Cómo lo compilo desde el código fuente?

Necesitas [Rust](https://rustup.rs/) {{< rust-version >}} o posterior.

```console
$ git clone https://github.com/donislawdev/Naughty-Keyboard
$ cd Naughty-Keyboard
$ cargo build --release -p nkb-cli
$ cargo build --release -p nkb-gui
```

La línea de comandos queda en `target/release/nkb` y la paleta en `target/release/nkb-gui`. `cargo test --workspace` ejecuta todas las pruebas.
