# HANDOFF

Leer esto primero. Se actualiza al cerrar cada tarea.

## Estado (2026-12-30)
F0 a F5 hechas y confirmadas por el usuario. **F6 en curso**: falta la semana de uso diario. F7 (barra vertical) no empezó: esperar a que el usuario la pida.

F6, primera versión estable (el usuario decidió: instalarlo con arranque, apagar el arranque de Smooth, repo público, ícono propio y **no** importar ajustes de otros programas):
- **Instalar desde la interfaz.** La última pantalla de la bienvenida y Configuración > Acerca de lo ofrecen si la copia no es la instalada (`State::install`, `Act::{WillInstall,Install}`,
  `install::{here,begin}`). La copia se escribe con otro nombre y recién entonces reemplaza a la anterior.
- **`runs.txt`** en la carpeta de datos: cuándo abrió, por qué cerró y cuánto gastó (`core/src/diary.rs`, `shell/src/diary.rs`; `App::quit` recibe el motivo). El vigilante (`guard.rs`)
  agrega el código con que terminó, también si algo lo mató. Es lo que hay que mirar durante la semana.
- **Ícono propio:** una esfera con marea y luna (`res/zerolestia.ico`, y `views/welcome.rs`, `mark`, con el color de acento). Se eligió entre otros; una Z quedó descartada.
- Traducidos al español 29 textos heredados que estaban en inglés. En los otros 13 idiomas (salvo polaco) unos 24 siguen en inglés.
- **Instalado en la PC del usuario** (2026-12-30, 23:22): corre desde `%LOCALAPPDATA%\Programs\Zerolestia`, arranca con Windows (tarea "Zerolestia") y la tarea de Smooth quedó desactivada, sin borrar nada.
  Con la release: 36 MB y 0,06 %, recién abierto y con la PC en uso. Para actualizarlo: `cargo build -p smooth-shell --release` y `target\install-real.ps1` desde su terminal.
- **Publicado** en https://github.com/6402770-sys/Zerolestia, rama `main`. Los commits van con el correo `noreply` de GitHub (configurado en este repo). Todavía sin release para descargar.
- Prueba: `target\install-test.ps1` instala, actualiza encima y desinstala en una carpeta aparte. **No probado:** desinstalar la copia de verdad (cuadros de pregunta, quitar el arranque).

F5, las cinco cosas que eligió el usuario:
- **Snippets.** `;correo` en cualquier programa se reemplaza por su texto (`{date}`, `{time}`, `{clipboard}`, `{enter}`); en Inicio, `!` los lista y Enter lo escribe
  en la ventana de antes. Se editan en Configuración > Snippets. `core/src/snippets.rs` (qué se escribió, con tests) y `platform/src/typing.rs` (el que mira y escribe).
  Un navegador, la primera vez que se le pregunta, contesta por toda la ventana y dice que no es contraseña: solo vale la respuesta de un campo donde se escribe; se insiste
  hasta un segundo y, sin respuesta, no se escribe nada (`hidden`, `secret`, `meant`). Prueba aparte: `a_browser_says_what_its_fields_are` (`ZL_BROWSER` es la ruta del navegador).
- **Ordenar ventanas.** `>` en Inicio (mitad, tercio, centrar, otra pantalla, siempre encima) y Win+Alt con flechas, 1 a 5, C, Enter, Retroceso, N y P. Los atajos vienen
  **apagados**: Configuración > Atajos. `wins::arrange`, `keys::arranging`, `search::spots`.
- **Unidades y bases** en la búsqueda: `10 km en millas`, `255 en hex`. `core/src/units.rs`.
- **Ctrl+K** abre todas las acciones del resultado elegido (`input.rs`, `all_actions`; `Menu::File` y `Menu::Found` en `views/menu.rs`).
- **Recorrer carpetas:** con una ruta escrita (`C:\`, `~\`, `%TEMP%\`), Tab o → entra y Retroceso sube (`input.rs`, `go_into`, `go_out`).

F4d, pedida por el usuario con capturas:
- Falta que el usuario confirme en el shell real los íconos de segundo plano: la copia de prueba no los recibe. Lo demás se probó en la copia.
- **Paneles que se cerraban solos.** Al hacer clic o al cambiar lo que hay bajo el puntero, el panel creía que el puntero se había ido. Arreglado en
  `app.rs` (`clicked`, `Tick::Unhover`) e `input.rs` (`just_used`, `rehover`). Pasaba también en la papelera y en los íconos de segundo plano.
- **Letra al estilo de Spicy Lyrics** (es AGPL: ideas, no código). Avanza palabra por palabra, lo lejano se ve borroso, la palabra sostenida brilla, puntos
  en los silencios y fondo con los colores de la tapa. Con la rueda se queda quieta 4 s y vuelve en el verso siguiente. Sigue **apagada** de entrada (`feeds.lyrics`).
- **Inicio con el diseño del portapapeles.** Ocho categorías (Ctrl+Tab), lista por grupos con vista previa, cuadrícula para imágenes y videos.
- **Colores propios** en Apariencia, debajo de Acento: tono, saturación y luminosidad, código escrito (`#1ac`) o tomado de la pantalla. Hasta 10; clic derecho quita uno.
  Un color elegido se usa tal cual, también con "Colorear todo".

F4c, pedida por el usuario con un video y el repo https://github.com/AshbornXS/yasbelestia ("Los tres grupos"):
- **Wallpaper Engine.** Los colores salen del fondo que se ve. La tira de Inicio (`>fondo `) muestra sus fondos, con favoritos (`search.liked`) y "Al azar"; `>otro fondo` pone uno cualquiera.
- **Panel de arriba.** Pestaña Clima; letra sincronizada en Música (`feeds.lyrics`, **apagada**: se activa en Configuración > Clima y cuentas > Música, o con el botón de
  la pestaña); Rendimiento con nombres, frecuencia, memoria de la placa, discos y red; General con "Próximamente", donde se agregan eventos ("cena 21:30").
- **Borde derecho.** No dormir, Micrófono, Papelera (pregunta antes) y Actualizaciones de winget y Scoop (`feeds.programs`). Concentración por sesiones con descansos
  (`home.focus_rounds`, `home.focus_break`). Pestaña Notas al lado de Pendientes (`home.jots`, `notes.json`).
- Visto en vivo en la copia de prueba, incluido cambiar de fondo (escena, video y web). No se probó vaciar la papelera ni instalar una actualización, a propósito.
  Falta: varios monitores, otra escala.

F4b, pedida por el usuario con un video ("Sí, con barra abajo"):
- **Colores.** Todo el shell toma los tonos del fondo (`look.whole`, "Colorear todo").
- **Panel de arriba con pestañas** General, Música y Rendimiento, que cambia de tamaño. En Música, 48 rayos siguen el sonido alrededor de la tapa y hay
  lugar para una imagen o un GIF del usuario (`look.mascot`). Rendimiento muestra la placa de video con su temperatura, sin permisos.
- **Inicio en lista** (`search.list`), angosto y al centro; crece y se achica. `>` da los comandos y `>fondo ` la tira de fondos, que prueba los colores
  mientras se recorre; Esc vuelve a los de antes. `look.pictures` es la carpeta de fondos.
- **Paneles chicos en el borde derecho** (`frame.small`): apagado (oscurece la pantalla), volumen y avisos.
- Para volver al estilo de antes: apagar `look.whole`, `search.list` y `frame.small`. El panel con pestañas reemplazó al anterior y no tiene opción.
- Visto en una copia de prueba, con capturas y películas. Falta: varios monitores, otra escala, brillo en el borde, un GIF bajado de internet (se probó
  uno propio, transparente) y uso diario. El vidrio sigue como estaba; en el video los paneles son sólidos (`>cristal` lo cambia).

F4: el Inicio y la búsqueda rápida encuentran cualquier archivo o carpeta, también ocultos; "AppData" da primero la del usuario. Primero lo
del usuario, después lo de programas, después Windows; el nombre exacto va antes que todo. Opciones: "En todo el equipo" y, en cada carpeta
encontrada, "No buscar aquí". Mediciones en PLAN. Falta: PC con varios discos y discos sin NTFS.

F3: arriba, el panel general (hora, clima, calendario, música, rendimiento); a la derecha, notificaciones y ajustes rápidos; Inicio y los demás
salen de la barra unida. Se abren apuntando al borde, con clic, tirando o con Win+W y Win+N, y se cierran empujándolos. Todo se puede apagar
en Configuración > Barra y > Atajos. Probado en películas de una copia de prueba: las tres formas, barra arriba, sin marco, barra oculta, tema
claro, vidrio sólido, paneles flotantes. En modo real, con teclas y puntero simulados: Win+W, Win+N, Esc y apuntar al borde de arriba. El shell
real del usuario llegó a correr con F4d (`target\swap.ps1`, desde su terminal, lo cierra, pone `target\lab\fast` y lo abre). Falta: varios monitores, otra escala y
animaciones de Windows apagadas.

El modo real (sin `--try`) ya se probó en la PC del usuario: oculta la barra de Windows y reserva los cuatro lados. Con el puntero abajo
la barra de Windows no sale, y la tecla Windows y Alt+Tab abren los nuestros (visto en capturas, con teclas simuladas).
Falta: varios monitores, otra escala, ocultar "cuando estorbe" y el modo permanente. Este último se activó y se desactivó el 2026-12-30 a las
17:54 (no lo hizo Claude): el registro quedó bien, y quedan inactivos `C:\Program Files\Zerolestia` y la tarea "Zerolestia rollback".

- Qué es y decisiones del usuario: `docs/SPEC.md`. Fases, mediciones y decisiones técnicas: `docs/PLAN.md`.
- Motor: `docs/DESIGN.md` (de Smooth, sigue valiendo).

## Lo que cambió respecto de Smooth
- `tools/rebrand.sh`: renombra todo lo que Windows ve (exe, datos, mutex, clases, registro). Los crates siguen siendo `smooth-*`.
- `crates/compose/src/fluid.rs`: el contorno del marco (`Border`, `Skin`, `Side`). Ahí mismo, `Fluid` y `crates/compose/examples/frame.rs` son el prototipo de F1: el shell ya no los usa.
- `crates/compose/src/frame.rs`: el marco en reposo, sólido o de vidrio, con el lado de la barra que se hunde. `glass.rs`: `bare` (isla sin vidrio propio).
- `crates/compose/src/seam.rs`: la unión de un panel con el marco (`Seam`, `Joint`). `glass.rs`: `join`, `flow_in`, `flow_out`. `thumbs.rs`: `within` (corte) y `slide`.
- `crates/shell/src/layout.rs`: medidas de cada forma (`united`, `rim`, `margin`, `border`, `depths`). `overlay.rs`: `Stand`, `border`, `frame_anew`.
- `crates/shell/src/overlay.rs`: `dock` (de qué lado sale cada panel), `brims` y `brim` (partes del marco que abren), `pull`. `Panel.aside`: página del panel derecho. `input.rs`: `on_brim`, `Grab::Brim`, `Grab::Push`. `app.rs`: `open_at`, `open_brim`.
- `crates/shell/src/views/dash.rs`: el panel general. `views/quick.rs`: `aside`. `platform/src/keys.rs`: `Key::Dash` (Win+W). `[frame]`: `hover`, `drag`, `key`.
- `crates/core/src/config.rs`: `bar.shape` (`united`, `pills`, `islands`) y `[frame]` (`on`, `width`, `radius`). `platform/taskbar.rs`: `Strip` reserva los cuatro lados.
- `crates/core/src/config.rs`: `Zone`, `bar.left`, `bar.right`, `put`, `shift`, `zone`. `bar.order` sigue siendo el orden de todas. `core/src/layout.rs`: `zones` (tres filas) y `zone_at` (a cuál va lo que se arrastra).
- `crates/compose/src/painter.rs`: `shape`, `within`. `crates/files/build.rs` y `crates/tasks/build.rs`: manifiesto para que sus tests arranquen.
- `crates/platform/src/names.rs`: la lista de nombres de todos los discos (`files.idx`), lo que cambió (`files.new`), el diario de NTFS sin permisos y la búsqueda. `files.rs` quedó con rutas escritas y el índice de Windows (solo si nuestra lista no está o se eligió el modo de antes). `[search]`: `everywhere`, `skip`. `app.rs`: `Tick::Names`, `names`.
- F4b: `shapes/src/color.rs` (`Palette::whole`), `platform/src/{audio,gpu,image}.rs` (`fine`, `Watch`, `moving`), `compose/src/parts.rs` (`Halo`, `Flip`), `shell/src/views/{dash,start,edge}.rs`,
  `shell/src/search.rs` (`commands`, `walls`), `overlay.rs` (ranuras `note` y `gauge`, `scrim`). La numeración de `uia.rs` cambió: la barra empieza en 5.
- F4c: `core/src/{engine,lyrics,updates}.rs` (leen texto, con tests), `platform/src/{engine,hard,updates}.rs` (Wallpaper Engine; frecuencia, placa y discos; winget y Scoop),
  `power::stay_awake`, `files::empty_bin`. En el shell: `views/{dash,quick,home,menu}.rs`, `state.rs` (`Timer`, `Programs`, `coming`, `singing`), `surface.rs` (`Body::follow`, la letra la desliza el compositor).
- F4d: `core/src/lyrics.rs` (palabras con su momento), `core/src/class.rs` (categorías), `core/src/config.rs` (`Look::colours`, `take`), `compose/src/verses.rs` y `shell/src/sheet.rs`
  (la letra: dibujo y renglones), `platform/src/{names,files}.rs` (`find` por categoría, `facts`), `shell/src/views/{start,find,settings}.rs` y `state.rs` (`paint`, `worn`, `written`).
- F5: `core/src/{snippets,units}.rs`, `platform/src/typing.rs`; `Config::snippets` y `General::arrange_keys`; página `Page::Snippets`.
- Quitado: `install::renamed*` y `WAS` (se llevaban los datos del Smooth viejo). `updates` viene en `false`. Versión 0.1.0.

## Comandos
- `cargo build -p smooth-shell --profile fast` y `target\fast\zerolestia.exe --try` (no oculta la barra ni toma teclas).
- Modo real: el mismo exe sin `--try`, lanzado por el usuario o desde su terminal (lo que esta app escribe en HKCU puede quedar en una copia privada). `--quit` lo cierra y devuelve todo; `--restore` recupera la barra si algo quedó mal.
- `cargo run --release -p smooth-compose --example frame` (tocar el centro del borde de arriba; `--auto`, `--hold`, `--rest`, `--seconds N`).
- `tools\frame-cost.ps1`: mide el prototipo, incluido `dwm.exe`.
- `tools\shell-cost.ps1`: mide el shell y `dwm.exe` con y sin marco. `zerolestia.exe --quit` lo cierra.
- Si el shell real está abierto, `target\fast` está bloqueado: compilar las pruebas con `CARGO_TARGET_DIR=target/lab`.
- `zerolestia.exe --render dash salida.png es`: dibuja una vista con datos inventados y avisa qué texto no entra.
- Tests: `cargo test --workspace`. Con F5: shell 102, core 145 y 5, platform 111 (más 10 que se piden aparte, tres de F5: `a_real_window…`, `asking_about…` y `a_browser_says…`); con F4d, sin cambios desde entonces: compose 18, shapes 6, motion 7, files 719, picker 6, common 395, bien. En tasks, 225 bien y falla uno por los contadores de disco apagados en esta PC (PLAN, Problemas conocidos).

- Pruebas de F5 en la copia: `target\f5.ps1` (carpetas, Ctrl+K, `!`, `>`, unidades) y `target\snip.ps1` (agregar y quitar un snippet).

## Cuidado
- El usuario usa Smooth Desktop instalado. No cerrarlo ni tocar `%LOCALAPPDATA%\Smooth Desktop`. Para probar datos aparte: `ZEROLESTIA_HOME`.
- No correr Zerolestia sin `--try` mientras Smooth esté abierto: los dos reemplazan la misma barra.
- Una copia `--try` maneja el sonido, el brillo y las notificaciones de verdad: en las pruebas, no hacer clic en esos botones.
- Medir siempre también `dwm.exe`: el proceso propio puede dar 0 % y el costo estar ahí.
- Una copia de prueba (`ZEROLESTIA_TEST=1`) nunca pregunta letras por internet: lee `lyrics.json` de su carpeta.
- No hay Python en la máquina. `~/Downloads/Compressed` tiene el código de Caelestia 2.7.0, Smooth 1.0.5 y WinRust 0.9.1.

## Próximo paso
1. Semana de uso diario (hasta el 2027-01-06): mirar `runs.txt` de la carpeta de datos. Un cierre que no diga por qué, o una memoria que no vuelva a menos de 60 MB, es lo que hay que buscar
   (con F4c llegó a 83 MB; PLAN, Problemas conocidos).
2. Si anda bien: publicar la 0.1.0 para descargar (`CONTRIBUTING.md`, Making a release) y prender la actualización automática.
3. F7, barra vertical, solo cuando el usuario la pida.
