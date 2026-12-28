---
title: Detector de caracteres invisibles
url: /es/herramientas/detector-de-caracteres-invisibles/
seoTitle: Detector de caracteres invisibles - encontrar y eliminar
description: Pega un texto y encuentra espacios de ancho cero, espacios de no separación y otros caracteres ocultos. Mira dónde están y copia el texto limpio, sin ellos.
lead: "Pega un texto y verás cada carácter que normalmente no se ve: dónde está, cómo se llama y cómo queda el texto sin él."
webTool: hidden-characters
source: "adbe95080659"
---

{{< web-tool >}}

## ¿Qué es un carácter invisible?

Un carácter que ocupa un lugar en el texto y no muestra nada en pantalla, o solo un hueco. La mayoría existe por un motivo: uno indica dónde se puede partir una palabra larga, otro une varios emojis en uno solo, otro mantiene un número y su unidad en la misma línea. Se vuelven un problema cuando viajan con un texto copiado a un lugar que no los espera. Una contraseña con un espacio de ancho cero al final es otra contraseña. Un nombre con un espacio de no separación no aparece al buscarlo con un espacio normal.

Los más frecuentes:

| Carácter | Nombre | De dónde suele venir |
|---|---|---|
| `U+00A0` | espacio de no separación | páginas web, procesadores de texto, puntuación francesa |
| `U+200B` | espacio de ancho cero | páginas web que permiten partir una palabra larga o una dirección |
| `U+FEFF` | marca de orden de bytes (BOM) | el principio de un archivo guardado por un programa de Windows |
| `U+00AD` | guion opcional | libros electrónicos y páginas web que dividen palabras |
| `U+202F` | espacio estrecho de no separación | números con espacios, puntuación francesa, algunos chatbots |
| `U+200E`, `U+200F` | marcas de dirección | texto mezclado con árabe o hebreo, fechas copiadas de Windows |
| `U+2800` | braille en blanco | un nombre «vacío» en un juego o en una app de mensajería |

## ¿Qué cambia en el texto limpio?

- Un carácter que solo se esconde **se quita**: un espacio de ancho cero, un guion opcional, una marca de dirección, un carácter de control.
- Un espacio de otro tipo pasa a ser un **espacio normal**, y un salto de línea de otro tipo, un salto normal, para que las palabras no se junten.
- Un carácter que el texto necesita **se queda**. Un emoji de familia son tres emojis unidos por dos caracteres invisibles, y sin ellos se separa en tres personas. El persa y el hindi escriben algunas palabras con los mismos caracteres.

Los espacios, tabulaciones y saltos de línea normales se quedan como están, también al principio y al final. Si el texto empieza o termina con un espacio, la herramienta lo dice.

## ¿ChatGPT pone caracteres ocultos en sus textos?

A veces hay en ellos espacios poco habituales. En 2025 se encontró el espacio estrecho de no separación, `U+202F`, en respuestas largas de algunos modelos de ChatGPT. Pega el texto arriba y verás si el tuyo tiene alguno.

No demuestran nada sobre quién escribió el texto. Los mismos espacios vienen de procesadores de texto y páginas web, y el texto de un chatbot a menudo no tiene ninguno. Quitarlos no cambia ni una palabra y no hace que el texto pase un programa que juzga la forma de escribir.

## ¿Pueden los caracteres ocultos llevar un mensaje?

Sí. Unicode tiene un conjunto de caracteres de etiqueta, uno por cada letra, que no muestran nada, y una serie de selectores de variación después de un solo emoji puede contener un texto entero. Una persona no ve nada. Un programa que lee el texto, incluido un chatbot, puede leerlo todo, y por eso se usan para colar instrucciones a un chatbot o palabras a través de un filtro de correo. Cuando la herramienta encuentra uno, muestra lo que dice.

## ¿Qué no encuentra?

- **Letras que se parecen a otras**, como la letra cirílica `U+0430` en lugar de la `a` latina. Se ven, así que no hay nada oculto. [Comparar dos textos](/tools/compare-two-texts/) las encuentra.
- **Texto escondido por su aspecto**: letras blancas sobre fondo blanco o un tamaño de letra cero. Pegado aquí como texto sin formato, simplemente se ve.
- **Saltos de línea, en Firefox para Windows y macOS.** Ese navegador convierte los saltos de línea de Windows en normales antes de que ninguna página vea lo pegado.

Un texto puede tener hasta 200.000 caracteres.

## ¿Cómo pruebo mi propio formulario con ellos?

Escríbelos en él y mira qué guarda. El paquete [whitespace](/packs/whitespace/) tiene estos caracteres como valores listos, cada uno con lo que rompe, y las [cadenas de prueba Unicode](/unicode-test-strings/) cubren el resto del texto difícil. En una terminal, `nkb tool inspect` dice lo mismo de un archivo: [nkb tool inspect](/docs/cli/tool/inspect/).
