---
title: Servidor MCP con datos de prueba para asistentes de IA
url: /es/servidor-mcp/
linkTitle: Asistentes de IA (MCP)
seoTitle: Servidor MCP con datos de prueba para Claude Code y Codex
description: Haz que Claude Code, VS Code, Codex u otro asistente de IA tome de Naughty Keyboard los valores que rompen formularios cuando escribe tus pruebas.
lead: Deja que el asistente de IA que escribe tus pruebas tome sus valores de Naughty Keyboard, cada uno con lo que rompe y lo que hace una aplicación correcta.
source: "91a3ee53c583"
---

## ¿Qué recibe el asistente?

Pídele pruebas para un campo de un formulario y podrá tomar los valores de los paquetes en lugar de inventarlos. Cada uno viene con lo que suele romper y lo que hace con él una aplicación correcta, así que la prueba puede comprobar algo más que la ausencia de un fallo total. Un carácter que nadie ve llega como secuencia de escape, por ejemplo `\u200b`, y no se pierde de camino a tu código.

La conexión es el Model Context Protocol, MCP, que hablan la mayoría de las aplicaciones de asistentes. La aplicación arranca `nkb mcp` en tu ordenador cuando lo necesita y lo detiene al terminar.

## ¿Cómo lo añado?

Necesitas una versión de Naughty Keyboard posterior a la 0.7.0.

1. [Descarga](/download/) `nkb`, el programa de línea de comandos, y ponlo en un sitio donde pueda quedarse, porque la aplicación recuerda dónde está.
2. Ejecuta `nkb mcp allow`. Hasta entonces los asistentes no reciben nada, y basta con hacerlo una vez para todas las aplicaciones. El interruptor de los asistentes de IA en la configuración de la paleta hace lo mismo.
3. Ejecuta `nkb mcp config` para ver las aplicaciones que conoce, y otra vez con el nombre de la tuya:

```console
$ nkb mcp config claude-code
Run this command in a terminal. It adds Naughty Keyboard to Claude Code for all your projects.

claude mcp add --transport stdio --scope user naughty-keyboard -- /usr/local/bin/nkb mcp
```

4. Haz lo que dice la primera línea. Para la mayoría de las aplicaciones, la respuesta es un fragmento de texto y el nombre del archivo de configuración en el que va. `nkb` no cambia ninguna configuración por su cuenta.

Conoce Claude Desktop, Claude Code, VS Code, Codex, Gemini CLI, Grok Build, Kimi Code y Qwen Code. Para cualquier otra aplicación que arranque servidores MCP en tu ordenador, `nkb mcp config other` da el comando y su argumento.

## ¿Qué puedo pedir?

Escribe como a una persona. Algunos ejemplos:

- «Escribe pruebas para el campo de correo del formulario de registro. Toma los valores de Naughty Keyboard.»
- «El comentario admite hasta 255 caracteres. ¿Qué debería escribir en él?»
- «Estos dos nombres parecen iguales y la comparación falla. ¿Por qué?»
- «¿Hay algo oculto en este texto?»

El asistente elige entonces una de siete herramientas. Ves sus nombres cuando la aplicación pregunta si puede usar una:

| Herramienta | Qué responde |
|---|---|
| `list_packs` | Qué paquetes hay, para qué sirve cada uno y con qué tipos de campo encaja |
| `get_values` | Los valores para un tipo de campo, como `email` o `date`, o los de un paquete |
| `find_values` | Los valores que corresponden a unas palabras en inglés, como «leap year» |
| `boundary_values` | Los valores justo por dentro, en el borde y justo por fuera de un límite: una longitud, un rango de números o un rango de fechas |
| `inspect_text` | Qué hay en un texto, incluidos los caracteres que nadie ve |
| `compare_texts` | Por qué dos textos que parecen iguales no lo son |
| `check_pack` | Si un paquete que estás escribiendo cumple las reglas, como dice [`nkb lint`](/docs/cli/lint/) |

También hay tres conversaciones preparadas, en las aplicaciones que las muestran: `test_a_field`, `write_field_tests` y `why_not_equal`. Cada una te pregunta lo que necesita, como el campo y su límite.

Lee lo que escribió el asistente antes de quedártelo. Un modelo todavía puede cambiar un valor por el camino. El [detector de caracteres invisibles](/tools/hidden-characters/) muestra lo que hay de verdad en una línea de su código.

Lo mismo puede pasarle a un texto que tú le das. Cuando un modelo copia lo que pegaste, convierte con facilidad un espacio raro en uno normal, y luego dice que dos textos son iguales cuando los tuyos no lo son. Para salir de dudas, [compara los textos en esta web](/tools/compare-two-texts/): esa página toma los dos tal como están.

## ¿Qué ve y adónde va?

- **Está desactivado hasta que lo permitas.** `nkb mcp deny` lo vuelve a desactivar, también para una aplicación que ya está abierta.
- **Funciona en tu ordenador** y no abre ninguna conexión de red. No escribe archivos ni abre los que nombre el asistente.
- **Nunca escribe en una ventana ni toca el portapapeles.** El comando que escribe, [`nkb send`](/docs/cli/send/), no está entre las herramientas, así que ningún texto que el asistente lea por ahí puede hacer que escriba por ti.
- **El asistente recibe solo los paquetes incluidos.** Los tuyos y los de tu equipo se quedan contigo.
- **Lo que le dices a un asistente va a su proveedor**, y también un texto que le pidas examinar o comparar aquí. Naughty Keyboard no cambia nada de eso.

La aplicación suele guardar un registro de sus servidores. Ahí `nkb` escribe una línea cada vez que el asistente usa una herramienta: cuál y si respondió. El texto que le hiciste mirar nunca aparece.

## ¿Y los valores que parecen ataques?

Algunos paquetes contienen las comprobaciones clásicas de escapado, marcadas como `offensive` en la paleta. El asistente las recibe con la misma marca y con la indicación de usarlas solo en sistemas que sean tuyos o que tengas permiso para probar. Eso también vale para ti.
