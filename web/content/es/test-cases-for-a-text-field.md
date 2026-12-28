---
title: Casos de prueba para un campo de texto
url: /es/guias/casos-de-prueba-campo-de-texto/
seoTitle: Casos de prueba para un campo de texto - ejemplos reales
description: "Ejemplos de casos de prueba para un campo de texto, valor por valor: entradas vacías e invisibles, límites de longitud, Unicode, números, fechas y exportación."
lead: Un campo de texto se prueba con los valores que va a recibir de verdad, no solo con aquel para el que se diseñó el formulario. Estos son los casos, cada uno con un valor real y lo que suele romper.
source: "aa22de773741"
---

## ¿Con qué hay que probar un campo de texto?

Con lo que los usuarios y los datos meten de verdad en él, más allá del nombre para el que se pensó el formulario: nada en absoluto, espacios que nadie ve, un valor justo en el límite de longitud y otro que lo pasa por uno, letras fuera de ASCII, números y fechas escritos de otra manera, palabras que un analizador lee como otra cosa y caracteres que solo dan problemas al exportar. Las secciones de abajo los recorren de uno en uno. Cada valor viene del [catálogo](/packs/), con lo que suele romper, y lleva a lo que hace en su lugar una aplicación correcta.

## ¿Qué compruebo después de cada valor?

Las mismas cinco cosas cada vez:

1. **¿Se guardó como se escribió?** Abre de nuevo el registro y compara.
2. **¿Están de acuerdo el navegador y el servidor?** Un valor que el formulario acepta y el servidor rechaza, o al revés, es uno de los hallazgos más comunes.
3. **¿El mensaje dice cuál es el problema?** «Entrada no válida» para un valor con un carácter de más es un defecto por sí mismo.
4. **¿Sobrevive al viaje completo?** Búscalo, edítalo, míralo en una lista.
5. **¿Sobrevive a la exportación?** Abre el CSV o la hoja de cálculo que genera la aplicación.

## Vacío, espacios y caracteres invisibles

Prueba la frontera entre vacío y rellenado. Un campo que quita los espacios en un lado y no en el otro acaba con un valor vacío para una capa y lleno para la siguiente.

{{< values "whitespace/space-only" "whitespace/zwsp-only" "whitespace/leading-space" "whitespace/trailing-space" >}}

Para saber si un texto que ya tienes esconde un carácter así, pégalo en el [detector de caracteres invisibles](/tools/hidden-characters/).

## Longitud y límites

Prueba un carácter menos que el límite, el límite exacto y uno más, y después un valor muy por encima. Comprueba si el límite cuenta caracteres o bytes: en UTF-8, una letra fuera de ASCII es un carácter y dos bytes o más. En [texto de longitud exacta](/character-limit-test-text/) hay textos listos para copiar.

{{< values "length-bombs/len-255" "length-bombs/len-256" "length-bombs/bytes-vs-chars" "length-bombs/len-65535" >}}

## Letras fuera de ASCII y Unicode

Prueba las letras que llevan los nombres de tus usuarios y los caracteres que cambian cómo se cuenta, se compara o se dibuja el texto.

{{< values "locale-pl/diacritics-full" "unicode-text/combining-acute" "unicode-text/emoji-in-name" "unicode-text/rtl-override" >}}

## Palabras que un analizador lee como otra cosa

Prueba las palabras que significan «sin valor», «falso» o «no es un número» para algún programa entre el campo y la base de datos.

{{< values "magic-values/word-null" "magic-values/bool-no" "magic-values/word-nan" "magic-values/word-undefined" >}}

## Números

Prueba el valor mínimo y el máximo que acepta el campo y los números justo fuera de ellos, los extremos del tipo numérico, un valor negativo donde no se esperaba y números escritos como en otro país. Para los límites de tu propio campo, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-numbers) genera los valores.

{{< values "numbers-extreme/minus-one" "numbers-extreme/comma-decimal" "numbers-extreme/int32-max-plus-one" "numbers-extreme/js-safe-plus-one" >}}

## Fechas

Prueba el primer y el último día que acepta el campo y los días justo fuera de ellos, fechas que no existen, fechas que se pueden leer de dos maneras y años fuera del rango habitual. Para el rango de tu propio campo, [nkb boundary](/docs/cli/boundary/#how-do-i-test-a-range-of-dates) genera los valores.

{{< values "dates-impossible/feb-30" "dates-impossible/feb-29-non-leap" "dates-impossible/ambiguous-day-month" "dates-impossible/year-10000" >}}

## Valores que solo fallan al exportar

Prueba lo que pasa después del formulario. Un valor que supera la validación todavía puede romper el archivo que exporta la aplicación y la hoja de cálculo de quien lo abra.

{{< values "export-breakers/formula-equals" "export-breakers/csv-comma" "export-breakers/leading-zero-code" "export-breakers/sheet-precision" >}}

## Nombres de archivo

Prueba un campo cuyo valor se convierte en un nombre de archivo con nombres que un sistema de archivos rechaza o lee de otra manera.

{{< values "filenames-paths/reserved-con" "filenames-paths/trailing-dot" "filenames-paths/double-extension" "filenames-paths/dotdot" >}}

## ¿Cómo los recorro todos rápido?

Con la paleta, un atajo por valor: haz clic en el campo, pulsa {{< kbd "Alt+Shift+N" >}}, mira el resultado y vuelve a pulsarlo para el siguiente. Cuando un valor rompe algo, {{< kbd "Alt+Shift+B" >}} copia un bloque de informe para el ticket. La guía de [primeros pasos](/docs/getting-started/) lleva unos dos minutos.

Para una prueba automatizada, `nkb emit` imprime cualquier paquete como JSON, CSV o un valor por línea:

```console
$ nkb emit length-bombs --format json > length-bombs.json
```

El catálogo contiene {{< count "value" >}} valores en {{< count "pack" >}} paquetes, y [las páginas de los paquetes](/packs/) los muestran todos.
