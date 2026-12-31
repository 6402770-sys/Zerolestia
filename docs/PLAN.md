# Plan

Qué es el proyecto: [SPEC.md](SPEC.md). Por dónde va: [HANDOFF.md](../HANDOFF.md).

## Fases

| | Fase | Listo cuando | Estado |
|---|---|---|---|
| F0 | Base: fork de Smooth Desktop con identidad propia | Compila, pasa los tests y corre al lado de un Smooth instalado sin tocarlo | Hecha |
| F1 | Prototipo del marco con un panel | Se ve como Caelestia y quieto no gasta CPU, tampoco la del compositor | Hecha |
| F2 | Marco en el shell y barra **unida** | El marco reserva sus cuatro lados, se esconde con pantalla completa y se puede apagar. La barra se puede usar unida, con píldoras o con islas | Hecha, también reemplazando la barra de Windows |
| F3 | Paneles que fluyen | Dashboard arriba, notificaciones y ajustes rápidos a la derecha, launcher abajo. Con mouse, arrastre y teclado | Hecha en la PC del usuario. Falta probarla con varios monitores y con otra escala |
| F4 | Búsqueda en toda la PC | `AppData` y cualquier otra carpeta aparecen, dentro del presupuesto. No depende de F2 ni de F3 | Hecha 2026-12-30 |
| F4b | Estilo del video de Caelestia, con la barra abajo | Colores del fondo, panel con pestañas, Inicio en lista, paneles chicos en el borde | Hecha 2026-12-30. Falta probarla con varios monitores y con otra escala |
| F4c | Ideas de yasbelestia, los tres grupos que eligió el usuario | Wallpaper Engine, panel de arriba más completo, borde derecho con más herramientas | Hecha 2026-12-30. Falta probarla con varios monitores y con otra escala |
| F4d | Arreglos y pedidos del usuario con el shell en uso | Los paneles no se cierran solos, letra al estilo de Spicy Lyrics, Inicio con categorías, colores propios | Hecha 2026-12-30. Falta probarla con varios monitores y con otra escala |
| F5 | Lo que valga la pena de ZeroBar y ZeroStart | Lista cerrada con el usuario y hecha | Hecha 2026-12-30: snippets, ordenar ventanas, unidades, Ctrl+K y recorrer carpetas. Probada por el usuario con su teclado |
| F6 | Primera versión estable | Instalador y uso diario de una semana sin problemas. Importar ajustes quedó afuera por decisión del usuario | En curso desde el 2026-12-30: instalador, ícono y registro de cierres hechos. Falta la semana |
| F7 | Barra vertical | Al final, después de F6 | |

Quedaron afuera de F5, porque el usuario no las eligió: quicklinks con `{query}`, comandos propios, monitor de servidores y la barra dinámica de ZeroBar.

## Mediciones de F1

`tools/frame-cost.ps1`, build release, 7 s por modo, Ryzen 7 9800X3D (16 hilos), 2560×1440 a 180 Hz, con el escritorio
en uso. CPU en porcentaje de toda la PC. En todos los modos el proceso propio usó 0 ms.

| | `dwm.exe`, primera versión | `dwm.exe`, versión final | GPU, final |
|---|---|---|---|
| Solo el escritorio | 1,10 % | 0,86 % | 5 % |
| Ventana vacía | 0,94 % | 0,99 % | 6 % |
| Marco quieto | **3,39 %** | 0,98 % | 6 % |
| Panel abierto, quieto | 3,30 % | 1,03 % | 6 % |
| Abriendo y cerrando sin parar | 3,40 % | 1,22 % | 6 % |

La RAM del prototipo (13-16 MB, contra 7 MB de la ventana vacía) incluye cargar el texto y Direct2D, que el shell ya tiene
cargados. Lo que el marco agrega al shell se mide recién en F2.

## Mediciones de F2

`tools/shell-cost.ps1`, build release con `--try`, 8 s en reposo por modo, misma PC, con Smooth Desktop abierto a la vez.

| | `dwm.exe` | CPU propia | RAM privada |
|---|---|---|---|
| Sin Zerolestia | 0,52 % | | |
| Píldoras, sin marco | 0,87 % | menos de lo medible | 29,7 MB |
| Píldoras, con marco | 1,04 % | menos de lo medible | 31,2 MB |
| Unida, con marco | 0,81-0,85 % | menos de lo medible | 32,5-34,0 MB |
| Unida, con marco, sólida | 0,57 % | menos de lo medible | 30,8 MB |

Entre dos corridas iguales la RAM varía unos 2 MB y `dwm.exe` 0,1 puntos, así que el costo del marco queda cerca del ruido.

## Mediciones de F3

Build release con `--try`, barra unida con marco, 8 s por fila, misma PC, con el shell real abierto a la vez y música sonando. CPU propia
en porcentaje de toda la PC. El contador de Windows avanza de a 16 ms, o sea 0,012 puntos por fila.

| | CPU propia | RAM privada |
|---|---|---|
| En reposo | 0,04-0,05 % | 32,1 MB |
| Abrir y cerrar cuatro veces en 6 s | 0,13 % | 46,6 MB |
| Panel de arriba abierto, con números cada segundo | 0,12 % | 48,6 MB |
| Panel de la derecha abierto | 0,04 % | 43,8 MB |
| En reposo, después de cerrar todo | 0,04 % | 28,7 MB |

El reposo pasa el objetivo de 0,03 % en esta corrida. Puede ser la música, porque la onda de la barra escucha el sonido, pero falta medirlo en
silencio. Tampoco se midió `dwm.exe`. Después de medir, los números del panel de arriba pasaron a cada dos segundos.

## Mediciones de F4b

Build `fast` con `--try`, 8 a 12 s por fila, misma PC, con el shell real abierto a la vez. CPU propia en porcentaje de toda la PC. No se midió `dwm.exe`.

| | CPU propia | RAM privada |
|---|---|---|
| En reposo | 0,024-0,027 % | 31,4 MB |
| Pestaña General | 0,17 % | 39,6 MB |
| Pestaña Rendimiento | 0,15 % | 38,8 MB |
| Pestaña Música, con sonido y los rayos en marcha | 0,13 % | 36,7 MB |
| Los primeros segundos después de cerrar el panel por primera vez | 0,06-0,08 % | 28,9-42,5 MB |
| Después de abrirlo y cerrarlo otras dos veces | 0,009 % | |
| El shell real, con el usuario usando la PC y la música en pausa | 0,047-0,051 % | 31-34 MB |

Al recorrer la tira de fondos la RAM llegó un instante a 65,6 MB. El GIF no entra en la tabla: se guardan hasta 64 cuadros, solo con la pestaña
Música abierta, y los pasa el compositor.

## Mediciones de F4c

Build `fast` con `--try`, 5 a 8 s por fila, misma PC, con el shell real abierto a la vez. Acá la CPU se cuenta en **ciclos del procesador**
(`QueryProcessCycleTime`). El contador que se usó antes avanza de a 15 ms, se pierde los trabajos cortos y da números más bajos: llegó a dar
0,000 % con la letra avanzando. Por eso esta tabla no se compara con las de arriba. No se midió `dwm.exe`.

| | CPU propia | RAM privada |
|---|---|---|
| En reposo, F4b y F4c a la vez, primera vuelta de 20 s | F4b 0,045 %, F4c 0,044 % | 21,6 y 22,0 MB |
| En reposo, F4b y F4c a la vez, segunda vuelta | F4b 0,057 %, F4c 0,055 % | 27,8 y 28,2 MB |
| Pestaña General | 0,14 % | 41,9 MB |
| Pestaña Rendimiento | 0,16 % | 43,8 MB |
| Pestaña Música, con sonido y letra | 0,11 % | 44,1 MB |
| Borde derecho abierto | 0,05 % | 45,4 MB |
| Antes de abrir nada, y después de abrir y cerrar todo | 0,038 % y 0,045-0,053 % | 31,6 y 32,4 MB |

F4c no agrega gasto en reposo. Con la cuenta exacta el reposo pasa el objetivo de 0,03 %, igual que F4b; con el contador de antes da
0,018-0,024 %. Queda por ver qué es ese resto (la barra mira procesador y memoria cada 2 s).

## Mediciones de F4d

Igual que en F4c: build `fast` con `--try`, contando ciclos, con el shell real abierto y la PC en uso.

| | CPU propia | RAM privada |
|---|---|---|
| En reposo, F4c y F4d a la vez, primera vuelta de 20 s | F4c 0,053 %, F4d 0,049 % | 27,2 y 27,4 MB |
| En reposo, F4c y F4d a la vez, segunda vuelta | F4c 0,046 %, F4d 0,052 % | 26,5 y 26,6 MB |
| Letra palabra por palabra | 0,107-0,118 % | 41-47 MB |
| Inicio abierto, con resultados y vista previa | | 58-66 MB |

Abrir y cerrar 35 veces seguidas Inicio (con una búsqueda), el panel de arriba y el derecho: 36,0 MB al empezar y, tras 20 s de descanso cada
siete vueltas, 44,0, 42,3, 43,4, 48,8 y 44,5 MB. No se acumula. Mientras se abre sin parar hay picos de hasta 95 MB, que se devuelven al cerrar.

La búsqueda por categoría tarda de 13 a 49 ms; el peor caso (una sola letra en Documentos, 60 resultados), 235 ms.

La primera vez, armar la lista de nombres de toda la PC lleva cerca de un minuto y 8,6 s de procesador. Si se compara una copia nueva con
una vieja, las dos tienen que tenerla hecha.

## Mediciones de F5

Igual que en F4d. La copia de prueba no mira el teclado, así que esto no incluye a los snippets trabajando.

| | CPU propia | RAM privada |
|---|---|---|
| En reposo, F4d y F5 a la vez, primera vuelta de 20 s | F4d 0,012 %, F5 0,020 % | 25,1 y 24,2 MB |
| En reposo, F4d y F5 a la vez, segunda vuelta | F4d 0,094 %, F5 0,014 % | 24,3 y 23,4 MB |

El shell real, dos minutos después de abrirlo y sin tocar la PC: 0-0,02 % y 52,4 MB, sin snippets cargados. Mientras el usuario lo usaba llegó a 0,66 % y 98,6 MB, y los devolvió.

Preguntarle a Windows si el campo es de contraseña tarda 1,1-1,6 ms (la primera vez, 8-17 ms).

## Decisiones

- **F5: el gancho del teclado solo avisa.** Cada tecla va a un hilo aparte que duerme hasta que llega una; sin snippets no hay hilo ni aviso. Lo escrito vive en la memoria de ese hilo,
  nunca más largo que la palabra más larga, y se borra con un clic, un cambio de ventana, un atajo, Enter, Tab, flechas o cinco segundos de pausa ([typing.rs](../crates/platform/src/typing.rs)).
- **F5: nada de contraseñas.** Al completarse una palabra se pregunta si el campo es de contraseña, también en navegadores; si nadie contesta, o contesta la ventana y no el campo, no se escribe nada. Chromium hace eso la primera vez que se le pregunta, y así se coló un snippet en una contraseña.
  La contra: en un programa que no dice nada de sus campos, los snippets solo andan desde Inicio, con `!`. Los administradores de
  contraseñas conocidos y los programas de administrador quedan afuera siempre.
- **F5: el texto se escribe letra por letra**, no con el portapapeles: lo copiado queda como estaba y nada pasa por su historial. El renglón nuevo es Mayús+Enter, para no mandar un mensaje a medias en un chat.
- **F5: Win+Alt y no Ctrl+Alt**, que en el teclado español es AltGr. Vienen apagados porque Windows ya usa algunos (Win+Alt+número abre la lista del programa de la barra).
- **F5: KB, MB y GB van de a 1000** y KiB, MiB y GiB de a 1024, como en ZeroStart.
- **F4d: de Spicy Lyrics se tomaron ideas, no código** (es AGPL-3.0). La hoja de la letra se dibuja una vez y el compositor hace el barrido,
  el desenfoque y el desplazamiento ([verses.rs](../crates/compose/src/verses.rs)).
- **El momento de cada palabra** sale del `lyricsfile` de lrclib o de un `.lrc` con marcas por palabra. Si no hay, se reparte el verso según el largo de cada palabra.
- **Un color elegido a mano se usa tal cual**, solo aclarado sobre vidrio oscuro si no se leería. El del fondo sigue adaptándose.
- **F4c: de yasbelestia se tomaron ideas, no código.** Es MIT y está en QML sobre YASB; acá está escrito en Rust.
- **Wallpaper Engine** ([engine.rs](../crates/platform/src/engine.rs)) tapa el fondo de Windows con una ventana propia. Se reconoce por el título, que cambia con el
  tipo de fondo (`WPELiveWallpaper`, `WPEVideoWallpaper`). El fondo puesto se lee de su `config.json`, los colores salen de la vista previa y
  para cambiarlo se usa su propia línea de comandos. Nunca se escribe en sus archivos.
- **Las letras vienen apagadas.** Salen de lrclib.net, que recibe título, artista y duración de lo que suena, también si es un video. Solo se piden con la
  pestaña Música abierta.
- **Las actualizaciones no se instalan solas.** Se buscan al abrir el panel derecho, como mucho cada 6 horas; winget corre oculto y con prioridad baja. El
  botón abre una terminal con el comando a la vista.
- **Lo que no se trajo:** mosaico de ventanas (es komorebi), temperatura del procesador (pide un controlador y una tarea como SYSTEM), consumo de Claude (lee
  su clave y usa una dirección sin documentar) y apagado a pantalla completa.
- **Por qué no el shader de Caelestia.** Necesita un dispositivo en la placa de video, y el autor de Smooth midió 31 → 110 MB
  por eso. La unión de Caelestia es un arco de círculo exacto, así que un camino con arcos da la misma forma
  ([fluid.rs](../crates/compose/src/fluid.rs)).
- **Un panel no es un camino que cambia: es un vidrio común cortado en el borde del marco.** El panel sigue 320 px detrás del borde y se
  corta justo ahí, así que abrirlo es deslizarlo. Tiene el mismo fondo y el mismo color que el marco, y por eso no se ve la costura ni hay zona
  doble. Los arcos de la unión son dos imágenes chicas a los costados ([seam.rs](../crates/compose/src/seam.rs)). Reemplaza al prototipo de F1
  (`Fluid` en [fluid.rs](../crates/compose/src/fluid.rs), el ejemplo `frame` y `tools/frame-cost.ps1`), que dibujaba dos veces cada panel. Ese
  código ya no lo usa el shell y se puede borrar.
- **Las miniaturas de ventanas se cortan aparte.** Las dibuja el administrador de ventanas por encima de todo lo nuestro. Se deslizan con el
  panel y tienen su propio corte en el borde ([thumbs.rs](../crates/compose/src/thumbs.rs)). Van hasta 8 px adelantadas en lo más rápido.
- **El vidrio del marco es el fondo de pantalla desenfocado, no lo que hay detrás.** Las ventanas no entran en el marco, así que
  detrás solo está el fondo. Es lo mismo que ya hacían las islas en reposo, y con los mismos colores
  ([frame.rs](../crates/compose/src/frame.rs)).
- **Qué sale de dónde.** El panel general sale del lado opuesto a la barra, y las notificaciones con los ajustes rápidos, de la derecha: los dos en
  las tres formas de barra, siempre que haya marco. Los paneles de la barra salen de ella solo si es unida; con píldoras e islas siguen como en
  Smooth. "Paneles flotantes" los separa también con la barra unida.
- **Apuntar abre después de 170 ms**, y el panel se va con el puntero. Un clic, un tirón o el teclado lo dejan abierto. Empujarlo contra su borde
  lo cierra.
- **Tres zonas en la barra, no posiciones libres.** Cada isla está a la izquierda, al centro o a la derecha, y dentro de la zona se ordena.
  Una posición en píxeles se rompería al cambiar de monitor o de escala, y cuando una isla cambia de ancho. Si no hay lugar para tres filas,
  se juntan en una sola. Lo de siempre (todo al centro) sigue siendo lo que viene.
- **Cuatro reservas, cuatro ventanas.** Windows deja reservar un solo lado por ventana. La barra usa la suya, y los otros tres lados
  usan ventanas invisibles que solo existen para eso.
- **Si la barra se oculta sola, el marco queda** fino en los cuatro lados y ese borde sigue reservado. En pantalla completa se va todo.
- **La actualización automática viene apagada** y apunta a `6402770-sys/Zerolestia`. Prenderla recién con la primera release.
- **No se importan los ajustes de Smooth.** Smooth movía la carpeta de su versión anterior; acá eso se quitó, para que Zerolestia
  nunca toque los datos de otro programa. En F6 el usuario decidió no importar nada.
- **F4 sin administrador.** Los nombres se leen una sola vez y se guardan en un archivo ([names.rs](../crates/platform/src/names.rs)). Después, el
  diario de NTFS dice qué carpetas cambiaron y solo esas se vuelven a leer. Windows deja leer el diario sin permisos con
  `FSCTL_READ_UNPRIVILEGED_USN_JOURNAL`: da números de carpeta, sin nombres, y alcanza. No hizo falta el servicio de WinRust.
  - El diario de esta PC guarda alrededor de 1,5 h, por eso se mira cada 20 minutos (no durante un juego) y al abrir Inicio o la búsqueda. Si
    ya no llega tan atrás, se lee todo de nuevo, con prioridad baja.
  - El archivo no se carga en memoria: se mapea, y se suelta al terminar cada búsqueda. Lo que ya no existe se descarta al mostrarlo.
  - Un disco sin diario (exFAT, FAT32) se vuelve a leer entero una vez por día. No probado: esta PC tiene un solo disco, NTFS.

- **F4b: lo que no se pudo copiar.** El mosaico de ventanas es de Hyprland. La temperatura del procesador pide administrador; la de la placa de video no
  ([gpu.rs](../crates/platform/src/gpu.rs)). Los dibujos de Caelestia no se usan: la imagen junto a la música la pone el usuario.
- **La tira de fondos no lista la carpeta de Capturas.** Ahí suele haber cosas privadas. Muestra el actual y los de
  Windows, o la carpeta que elija.

Medido en la PC del usuario (un disco, 1,73 M de archivos y 170 mil carpetas):

| | |
|---|---|
| Primera lectura de todo | 7,5 a 9 s, en segundo plano (hasta 32 s si nada está en la memoria de Windows) |
| Ponerse al día después de 20 min de uso, con compilaciones | 44 ms; sin cambios, 1 a 3 ms |
| Una búsqueda | 8 a 41 ms |
| Archivo de nombres | 62 MB en el disco |
| El shell real, un minuto después de leer todo | 30 MB de RAM privada y 0,000 % de CPU en 25 s |
| RAM privada en una copia de prueba | leyendo todo, con Inicio abierto, 62 MB; después de buscar, 36 a 39 MB |

Comparado con una lectura desde cero después de crear, mover y borrar carpetas: 170.062 carpetas en los dos, 4 distintas, todas con archivos
que cambiaron en esos segundos. Se repite con `cargo test --release -p smooth-platform --lib names -- --ignored --nocapture`.

## Traer cambios de upstream

`upstream` es Smooth Desktop, con el push desactivado. Para que el renombrado no dé conflictos:

1. `git fetch upstream`
2. En una rama aparte sobre `upstream/main`: copiar `tools/rebrand.sh`, correrlo y commitear.
3. Mezclar esa rama en `main`.

## Problemas conocidos

- **`perf::tests::pdh_counters_work_and_system_info_is_sane` falla en la PC del usuario.** Windows tiene ahí apagados los contadores
  de disco (`PhysicalDisk` y `LogicalDisk`); PowerShell da el mismo error. El administrador de tareas no va a mostrar la actividad de
  los discos en esa PC. El código es el de upstream, sin cambios.
- **El shell real llegó a 83 MB** con F4c, después de una hora y media de uso (el límite es 60; no se miró si había un panel abierto). Una copia de prueba queda en 30-45 MB.
  La diferencia son cinco bloques grandes (17, 10, 10, 8 y 6 MB), como los que deja un pico que no se pudo devolver. No se sabe qué lo causó. Con F4d hay
  que volver a mirarlo después de un rato de uso real.
- Las pruebas de `rust-explorer` fallaron una vez al correr junto a otros tres paquetes, sin que quedara anotado cuál. No volvió a pasar en 17
  corridas seguidas. F4d no toca ese paquete.
- Unos 24 textos heredados siguen en inglés en 13 idiomas (español y polaco están completos).
- El shell real se cerró una vez, el 2026-12-30, guardando todo y sin informe de caída. No se sabe si fue «Salir». Desde F6, `runs.txt` anota el motivo.
