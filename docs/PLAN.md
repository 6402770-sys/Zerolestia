# Plan

Qué es el proyecto: [SPEC.md](SPEC.md). Por dónde va: [HANDOFF.md](../HANDOFF.md).

## Fases

| | Fase | Listo cuando | Estado |
|---|---|---|---|
| F0 | Base: fork de Smooth Desktop con identidad propia | Compila, pasa los tests y corre al lado de un Smooth instalado sin tocarlo | Hecha |
| F1 | Prototipo del marco con un panel | Se ve como Caelestia y quieto no gasta CPU, tampoco la del compositor | Hecha |
| F2 | Marco en el shell y barra **unida** | El marco reserva sus cuatro lados, se esconde con pantalla completa y se puede apagar. La barra se puede usar unida, con píldoras o con islas | Hecha, también reemplazando la barra de Windows |
| F3 | Paneles que fluyen | Dashboard arriba, notificaciones y ajustes rápidos a la derecha, launcher abajo. Con mouse, arrastre y teclado | Hecha en la PC del usuario. Falta probarla con varios monitores y con otra escala |
| F4 | Búsqueda en toda la PC | `AppData` y cualquier otra carpeta aparecen, dentro del presupuesto. No depende de F2 ni de F3 | |
| F5 | Lo que valga la pena de ZeroBar y ZeroStart | Lista cerrada con el usuario y hecha | |
| F6 | Primera versión estable | Instalador, importar ajustes, uso diario de una semana sin problemas | |
| F7 | Barra vertical | Al final, después de F6 | |

Candidatas para F5: snippets con autoexpansión, quicklinks con `{query}`, panel de acciones (Ctrl+K), ordenar ventanas,
prefijos de búsqueda, letras de canciones, comandos propios, monitor de servidores, actualizaciones de winget y Scoop.
Las que toquen el launcher conviene hacerlas junto con F3 o F4.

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

## Decisiones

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
  nunca toque los datos de otro programa. Importar (copiando) queda para F6.
- **F4 sin administrador.** WinRust trae un índice por el diario de NTFS (`plugins/rust-search`), rápido, pero corre como servicio
  con todos los permisos. Primero se prueba recorrer los discos y guardar los nombres en un archivo, como hoy. Si no entra en el
  presupuesto, se ofrece el otro como opción.

## Traer cambios de upstream

`upstream` es Smooth Desktop, con el push desactivado. Para que el renombrado no dé conflictos:

1. `git fetch upstream`
2. En una rama aparte sobre `upstream/main`: copiar `tools/rebrand.sh`, correrlo y commitear.
3. Mezclar esa rama en `main`.

## Problemas conocidos

- **`perf::tests::pdh_counters_work_and_system_info_is_sane` falla en la PC del usuario.** Windows tiene ahí apagados los contadores
  de disco (`PhysicalDisk` y `LogicalDisk`); PowerShell da el mismo error. El administrador de tareas no va a mostrar la actividad de
  los discos en esa PC. El código es el de upstream, sin cambios.
- `CONTRIBUTING.md`, `CHANGELOG.md` y `docs/DESIGN.md` siguen siendo los de Smooth Desktop.
- El ícono sigue siendo el de Smooth Desktop.
