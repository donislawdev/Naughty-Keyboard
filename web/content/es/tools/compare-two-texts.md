---
title: Comparar dos textos
url: /es/herramientas/comparar-dos-textos/
seoTitle: Comparar dos textos online - encuentra la diferencia oculta
description: "¿Dos textos parecen iguales y no lo son? Pega los dos y mira cada carácter que cambia, con su nombre Unicode: letras parecidas, espacios ocultos, acentos."
lead: Para dos textos que parecen iguales y se tratan como distintos. Pega los dos para ver si son iguales y cada carácter que cambia, con su nombre.
webTool: two-texts
source: "dd972eb98cfa"
---

{{< web-tool >}}

## ¿Cuándo ayuda esto?

Cuando tus ojos dicen «iguales» y un programa dice «no»: un inicio de sesión que falla con un nombre bien escrito, una búsqueda que no encuentra una palabra que está ahí mismo, dos filas de una hoja que no coinciden, un control que deja pasar dos veces el mismo nombre. Una comparación normal marca la línea. Esta dice qué carácter es, aunque no se vea.

## ¿Por qué dos textos que parecen iguales no lo son?

Hay cinco motivos habituales, y la herramienta dice cuál es:

- **Un acento escrito de dos maneras.** `é` puede ser un solo carácter o una `e` seguida de un acento separado. macOS guarda los nombres de archivo de la segunda manera, y la mayoría de los teclados escriben la primera.
- **Un carácter oculto**, como un espacio de ancho cero o un espacio de no separación que llegó con un texto copiado. El [detector de caracteres invisibles](/tools/hidden-characters/) los encuentra en un solo texto y los quita.
- **Un espacio o un salto de línea al principio o al final**, que suele venir con una celda o una línea copiada.
- **Una letra de otro alfabeto que se ve igual.** La letra cirílica `U+0430` parece la `a` latina. Así se fabrica la dirección falsa de un banco.
- **Otra forma del mismo carácter**: una `Ａ` ancha escrita con un teclado japonés, o `ﬁ` como un solo signo, copiado de un PDF.

## ¿Distingue mayúsculas de minúsculas?

Sí. Cada carácter cuenta, así que `Anna` y `anna` son distintos, y la herramienta muestra las dos letras.

## ¿Cómo de largos pueden ser los textos?

Hasta 200.000 caracteres cada uno. Cuando los dos tienen poco en común no hay una lista de diferencias útil, y la herramienta lo dice en lugar de dibujar una.

## ¿Puedo hacerlo desde la línea de comandos?

Sí. `nkb tool compare` da la misma respuesta sobre dos archivos, y su código de salida dice si hay alguna diferencia, así que un script puede consultarlo. Mira [nkb tool compare](/docs/cli/tool/compare/). Para probar cómo trata tu propio sistema estas parejas, usa el paquete [look-alike-pairs](/packs/look-alike-pairs/).
