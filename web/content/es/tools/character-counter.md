---
title: Contador de caracteres
url: /es/herramientas/contador-de-caracteres/
seoTitle: Contador de caracteres online - con y sin espacios, bytes
description: Cuenta los caracteres de un texto con y sin espacios, sus palabras, líneas y bytes, y mira si cabe en un límite. En tu navegador, no se envía nada.
lead: Escribe o pega un texto para ver cuántos caracteres, palabras y líneas tiene. Indica un límite y verás también si el texto cabe según cuente un navegador, una base de datos o una persona.
webTool: character-counter
source: "b44465917fdb"
---

{{< web-tool >}}

## ¿Qué cuenta cada número?

- **Caracteres** son lo que ves como uno solo: una letra, una cifra, un espacio, un salto de línea. Un emoji hecho de varias partes es uno, y una letra con su tilde también.
- **Sin espacios** deja fuera los espacios, las tabulaciones y los saltos de línea.
- **Palabras** son los trozos entre espacios, así que «teórico-práctico» es una palabra, y un guion suelto también.
- **Líneas** son las que haces con la tecla Intro. Una línea larga que se parte para caber en el cuadro sigue siendo una.

Los números cambian mientras escribes. Un texto puede tener hasta un millón de caracteres, más o menos.

## ¿Por qué otro contador da un número distinto?

Porque los programas cuentan lo que guardan, no lo que ves. Un carácter en la pantalla puede ser varios por dentro:

| Parece un carácter | Puntos de código | Unidades UTF-16 | Bytes |
|---|---|---|---|
| a | 1 | 1 | 1 |
| &#xE9; | 1 | 1 | 2 |
| e&#x301;, una letra y una tilde aparte | 2 | 2 | 3 |
| &#x1F600; | 1 | 2 | 4 |
| &#x1F468;&#x200D;&#x1F469;&#x200D;&#x1F467; | 5 | 8 | 18 |

Y cada programa elige una de las formas:

| Contado en | Quién cuenta así |
|---|---|
| caracteres como los ve una persona | quien escribió «50 caracteres como máximo» en una especificación |
| puntos de código | `varchar(n)` en PostgreSQL, `len()` en Python |
| unidades UTF-16 | `maxlength` en un navegador, `length` en JavaScript y Java, `nvarchar(n)` en SQL Server |
| bytes | `varchar(n)` en SQL Server, `strlen()` en PHP, `len()` en Go |

Por eso un formulario puede aceptar un texto que luego la base de datos corta. El salto de línea tiene su propia trampa: es un carácter para `maxlength` y dos cuando se envía el formulario.

## ¿Cómo cuento caracteres en Excel y Word?

- **En Excel**, escribe **=LARGO(A1)** en una celda vacía, o **=LEN(A1)** si tu Excel está en inglés, y tendrás la longitud del texto de la celda A1, con sus espacios. Muchos emojis cuentan como dos, o como uno en un libro con la [versión de compatibilidad 2](https://support.microsoft.com/excel/compatibility-versions).
- **En Word**, haz clic en el número de palabras de la barra inferior de la ventana. Se abre una ventana pequeña con los caracteres, con y sin espacios, y las líneas.

## ¿Cómo pruebo un límite en un formulario?

Esta página te dice cuánto mide un texto. Para ver dónde corta un campo necesitas lo contrario, un texto de longitud exacta: uno por debajo del límite, uno justo en el límite y uno por encima. [Créalo aquí](/character-limit-test-text/), con las mismas cuatro formas de contar. Si tu texto viene de una página web o de un chatbot y el número parece demasiado alto, busca en él [caracteres invisibles](/tools/hidden-characters/).
