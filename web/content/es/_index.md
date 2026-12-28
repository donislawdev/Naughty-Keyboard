+++
source = "e20a421c1dc0"
title = "Naughty Keyboard: datos de prueba que rompen formularios"
description = "Escribe valores de prueba difíciles en cualquier campo con un atajo: espacios invisibles, fechas imposibles, fórmulas, textos largos. Gratis y sin conexión."

[hero]
eyebrow = "GUI + CLI"
title = "Tu formulario funciona."
turn = "Hasta que alguien escribe esto."
lead = "**Naughty Keyboard** escribe el siguiente valor difícil en el campo que tienes delante, con un solo atajo. {values} valores en {packs} paquetes, y cada uno dice qué suele romper y qué hace en su lugar una aplicación correcta."
facts = [
  "Gratis y de código abierto, GPL-3.0",
  "Sin telemetría ni conexión de red",
  "Escribe en Windows, macOS y Linux",
]
chord_says = "escribe el siguiente valor"
rows_label = "Cuatro valores y lo que le hacen a un formulario"
rows = [
  { ref = "magic-values/word-null", says = "vuelve vacío" },
  { ref = "export-breakers/formula-equals", says = "se exporta como fórmula" },
  { ref = "dates-impossible/feb-30", says = "pasa a ser el 2 de marzo" },
  { ref = "whitespace/trailing-space", says = "cuenta no encontrada" },
]

[tools]
eyebrow = "Herramientas online"
title = "Revisa un texto aquí mismo, sin instalar nada"
text = "Encuentra caracteres ocultos, cuenta los que se ven, compara dos textos que parecen iguales o crea un texto de longitud exacta. Las herramientas funcionan en tu navegador y el texto no sale de la página."

[catalogue]
eyebrow = "El catálogo"
title = "Valores que tu formulario nunca ha visto"
text = "No son ingeniosos ni secretos. La mayoría los producen usuarios y datos reales, unos pocos son comprobaciones clásicas de escapado, y nadie los escribe a mano porque es tedioso."
examples = [
  "whitespace/trailing-space",
  "export-breakers/formula-equals",
  "magic-values/bool-no",
  "dates-impossible/feb-30",
  "whitespace/zwsp-only",
  "length-bombs/len-65535",
]
link = { page = "/test-cases-for-a-text-field", text = "Casos de prueba para un campo de texto, valor por valor" }

[steps]
eyebrow = "Cómo funciona"
title = "Tres pasos, y el cursor no sale del campo"
items = [
  { title = "Haz clic en un campo", text = "En cualquier aplicación: un navegador, un programa de escritorio, una terminal." },
  { title = "Pulsa", chord = "Alt+Shift+N", text = "La paleta vacía la línea y escribe el siguiente valor del paquete. Nunca se queda con el foco del teclado, así que el cursor sigue donde lo pusiste." },
  { title = "Mira el resultado", text = "Cuando un valor rompe algo, [[Alt+Shift+B]] copia un bloque de informe para el ticket: qué valor, cómo se escribió, qué tamaño tiene y si llegó entero." },
]

[packs]
eyebrow = "{packs} paquetes, {values} valores"
title = "Elige un paquete según lo que estés probando"
text = "Cada valor dice qué suele romper y qué hace una aplicación correcta. Los paquetes se pueden usar gratis con licencia CC BY 4.0."
link = "Todos los paquetes y valores"

[cli]
eyebrow = "Línea de comandos"
title = "Pensado también para scripts"
text = "`nkb` imprime cualquier paquete como JSON, CSV o un valor por línea, escapado o tal cual. Los valores van a la salida estándar y el resumen de lo que salió, a la salida de error, así que un archivo redirigido contiene solo valores. Cada comando tiene códigos de salida que un pipeline puede consultar."
link = "Todos los comandos y opciones"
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
eyebrow = "Lo que nunca hace"
title = "Una herramienta que escribe en otras ventanas tiene que ser de confianza"
text = "Cada punto es una promesa, y la mayoría la vigila una prueba del repositorio que detiene la compilación si se rompe."
link = "Qué lee, qué escribe y cómo comprobarlo"
items = [
  { title = "Sin conexión de red", text = "Sin telemetría, sin búsqueda de actualizaciones, sin descargas mientras funciona." },
  { title = "No lee el contenido de las ventanas", text = "Solo el tipo de control que tiene el foco y el nombre de archivo de su programa. Nunca un título, un texto ni un valor." },
  { title = "El portapapeles, solo cuando lo pides", text = "El bloque de informe, el modo portapapeles y los botones Copy escriben en él, y un cuadro de la ventana Tools lo lee cuando pegas algo, siempre después de una tecla o un clic. Nunca pega nada en otro programa por ti." },
  { title = "Sin interceptar el teclado", text = "Sus atajos se registran en el sistema, que solo le avisa de sus propias combinaciones y de ninguna otra tecla." },
  { title = "Sin permisos de administrador", text = "No los pide y no eleva sus propios privilegios." },
  { title = "Un paquete vale entero o no vale", text = "Un archivo de paquete se comprueba antes de leerlo y se rechaza ante cualquier error." },
]

[cta]
title = "Encuéntralo antes que tus usuarios"
text = "Gratis, sin cuenta y sin telemetría. La paleta y la línea de comandos, para Windows, macOS y Linux."
+++
