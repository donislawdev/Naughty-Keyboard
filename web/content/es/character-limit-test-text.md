---
title: Texto de 1000 caracteres o de cualquier longitud exacta
url: /es/guias/texto-de-1000-caracteres/
linkTitle: Texto de longitud exacta
seoTitle: Texto de 1000 caracteres para probar límites y campos
description: Copia un texto de 10, 50, 100, 255, 500 o 1000 caracteres exactos, o crea uno de hasta 100.000 para probar el límite de un campo y ver dónde lo corta.
lead: "Para probar un límite de caracteres necesitas textos de longitud exacta: uno por debajo del límite, uno justo en el límite y uno que lo supere por un carácter. Crea aquí uno de cualquier longitud o copia uno para los límites más habituales."
webTool: text-of-length
source: "e03aa62b7bad"
---

{{< web-tool >}}

## ¿Cómo pruebo un límite de caracteres?

Con tres longitudes: una menos que el límite, justo el límite y una más. Es el análisis de valores límite aplicado a la longitud, y el defecto se esconde en el borde: un campo que guarda 49 y 50 caracteres y corta 51 sin avisar parece correcto con cualquier texto más corto. El campo tiene que guardar enteros los dos primeros. El tercero puede rechazarlo con un mensaje, o dejar de aceptar texto en el límite de forma visible, pero nunca guardar un valor cortado sin decirlo.

## ¿Qué es un counterstring?

Un texto de números y asteriscos, como `*3*5*7*10*`, en el que cada número es la posición del asterisco que le sigue. Cuando un campo corta el texto, el último número dice dónde: si el valor guardado termina en `*48*`, el campo se quedó con 48 caracteres. Cada texto de abajo es un counterstring con la longitud exacta que indica su etiqueta.

## 10 caracteres

{{< limit-text 10 >}}

## 50 caracteres

{{< limit-text 50 >}}

## 100 caracteres

{{< limit-text 100 >}}

## 255 caracteres

{{< limit-text 255 >}}

## 500 caracteres

{{< limit-text 500 >}}

## 1000 caracteres

{{< limit-text 1000 >}}

## ¿50 caracteres son siempre 50?

No. «50 caracteres» es un número distinto para cada parte de una aplicación. El `maxlength` de un navegador cuenta unidades UTF-16, así que un emoji son dos. Una columna de una base de datos puede contar caracteres o bytes, y una letra fuera de ASCII, como la ñ, ocupa dos bytes o más. Una persona cuenta lo que ve. Los mismos 50 caracteres, hechos de letras distintas:

{{< limit-fills >}}

Un campo que guarda cincuenta letras `a` y corta alguno de los otros textos te ha dicho qué cuenta en realidad. [nkb boundary](/docs/cli/boundary/) explica qué parte de una aplicación cuenta qué.

## ¿Cómo consigo texto para otro límite?

En la paleta, **Length limit**, en la ventana de valores, acepta cualquier límite contado en caracteres, puntos de código, unidades UTF-16 o bytes. Después los atajos escriben sus valores uno a uno: con letras, caracteres de varios bytes, emojis y counterstrings. En la línea de comandos:

```console
$ nkb boundary --max-length 72 --format lines
```

Los textos de esta página salen de la misma función, así que son exactamente los que escribe la paleta. Para otros valores que conviene probar en un campo de texto, mira los [casos de prueba para un campo de texto](/test-cases-for-a-text-field/).
