# Plan

Qué es el proyecto: [SPEC.md](SPEC.md). Por dónde va: [HANDOFF.md](../HANDOFF.md).

## Fases

| | Fase | Listo cuando | Estado |
|---|---|---|---|
| F0 | Base: fork de Smooth Desktop con identidad propia | Compila, pasa los tests y corre al lado de un Smooth instalado sin tocarlo | Hecha |
| F1 | Prototipo del marco con un panel | Se ve como Caelestia y quieto no gasta CPU, tampoco la del compositor | Hecha |
| F2 | Marco en el shell y barra **unida** | El marco reserva sus cuatro lados, se esconde con pantalla completa y se puede apagar. La barra se puede usar unida, con píldoras o con islas | |
| F3 | Paneles que fluyen | Dashboard arriba, notificaciones y ajustes rápidos a la derecha, launcher abajo. Con mouse, arrastre y teclado | |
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

## Decisiones

- **Por qué no el shader de Caelestia.** Necesita un dispositivo en la placa de video, y el autor de Smooth midió 31 → 110 MB
  por eso. La unión de Caelestia es un arco de círculo exacto, así que un camino con arcos da la misma forma
  ([fluid.rs](../crates/compose/src/fluid.rs)).
- **Por qué hay dos dibujos de cada panel.** Un camino le cuesta trabajo al compositor cada vez que cambia algo en la pantalla,
  se mueva o no. Por eso el camino existe solo durante el movimiento y solo del tamaño del panel. Quieto es una imagen chica
  con el centro estirado. La diferencia entre los dos no pasa de 8 sobre 255.
- **El movimiento es una lista de cuadros clave** sacada del resorte, con un error menor a medio píxel (29 cuadros para abrir).
  La reproduce el compositor: el proceso no se despierta hasta el final.
- **El relleno es sólido.** Marco y panel se superponen donde se unen, y con vidrio esa zona se vería doble. El vidrio queda
  para F2: hay que recortar el marco en la boca del panel y medir de nuevo.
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
