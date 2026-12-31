<img src="docs/images/icono.png" width="96" alt="">

# Zerolestia

Un shell de escritorio para Windows 11, escrito en Rust: un marco alrededor de la pantalla del que salen la barra, el
Inicio y los paneles como si fueran líquidos. Reemplaza a [ZeroBar](https://github.com/6402770-sys/ZeroBar) y
[ZeroStart](https://github.com/6402770-sys/ZeroStart) en un solo programa, con menos memoria y menos procesador.

[English below](#english)

![El panel de arriba: clima, calendario, próximos eventos y música](docs/images/panel.webp)

![El Inicio, buscando](docs/images/inicio.webp)

![La configuración de los colores](docs/images/ajustes.webp)

**Está en prueba.** Funciona y se usa todos los días en una PC, pero todavía no hay una versión para descargar: por ahora
hay que [compilarlo](#compilar).

## Qué hace

- **Un marco en toda la pantalla.** La barra es su lado de abajo. También puede ser de píldoras, de islas, o ir sin marco.
- **Paneles en los bordes.** Arriba, hora, clima, calendario, música y rendimiento; a la derecha, notificaciones, ajustes
  rápidos, notas y un temporizador. Se abren apuntando al borde, tirando de él o con el teclado.
- **Un Inicio que encuentra cualquier archivo o carpeta** de la PC, también los ocultos, separados por categoría.
- **Snippets, historial del portapapeles, ventanas ordenadas con el teclado, cálculos y unidades** en la misma búsqueda.
- **Los colores salen del fondo de pantalla**, o los elegís vos.
- **Un explorador y un administrador de tareas** propios, opcionales.
- En 16 idiomas (algunos textos todavía están en inglés en varios de ellos).

En reposo usa entre 30 y 55 MB de memoria y alrededor del 0,02 % del procesador ([mediciones](docs/PLAN.md)).

Sin cuenta y sin rastreo: lo que guarda queda en `%LOCALAPPDATA%\Zerolestia`. Lo que sale a internet (clima, letras de
canciones, actualizaciones) se puede apagar.

## Instalar

`zerolestia.exe` es un solo archivo y se instala a sí mismo, sin permisos de administrador: abrilo, y en la última pantalla
de la bienvenida dejá activado **Instalar en este equipo**. También con `zerolestia.exe --install`.

Queda en `%LOCALAPPDATA%\Programs\Zerolestia`, con su acceso directo en Inicio. Se quita desde **Aplicaciones instaladas**.

Para probarlo sin instalar nada ni ocultar la barra de Windows: `zerolestia.exe --try`.

**Si algo sale mal**, `zerolestia.exe --restore` devuelve la barra de Windows. También vuelve sola si el programa se cierra.

## Compilar

Hacen falta [Rust](https://rustup.rs) y las herramientas de C++ de Visual Studio.

```powershell
cargo build -p smooth-shell --release
```

```powershell
target\release\zerolestia.exe --try
```

Más en [CONTRIBUTING.md](CONTRIBUTING.md). Qué es y qué falta: [docs/SPEC.md](docs/SPEC.md) y [docs/PLAN.md](docs/PLAN.md).

## English

A desktop shell for Windows 11, written in Rust: a frame around the screen, out of which the bar, Start and the panels flow
like a liquid. It finds any file on the PC, takes its colours from the wallpaper, and idles at 30 to 55 MB of memory and
about 0.02 % of the processor. The interface speaks 16 languages; the documents are in Spanish.

It is being tested and there is no download yet. To build it: `cargo build -p smooth-shell --release`, then
`target\release\zerolestia.exe --try` opens it beside the Windows taskbar and changes nothing. `--install` installs it for
the current user, and `--restore` brings the Windows taskbar back if anything goes wrong.

## Licencia y créditos

Software libre bajo la [GNU GPL, versión 3](LICENSE).

Zerolestia es una versión modificada, desde diciembre de 2026, de
[Smooth Desktop](https://github.com/laroping/smooth-desktop), que a su vez parte de
[Smooth](https://github.com/fursonek/smooth), de fursonek y colaboradores (GPL-3.0). El explorador, el administrador de
tareas y lo que comparten vienen de [WinRust](https://github.com/HuhDept/WinRust), © 2026 Lemxy, MIT o Apache-2.0
([licenses/winrust](licenses/winrust)), también modificados. El marco y los paneles que fluyen se inspiran en
[Caelestia-shell](https://github.com/caelestia-dots/shell) (GPL-3.0); están escritos de nuevo para Windows. Algunas ideas
vienen de [yasbelestia](https://github.com/AshbornXS/yasbelestia) y de
[Spicy Lyrics](https://github.com/spikerko/spicy-lyrics), sin usar su código.

Los crates `motion`, `shapes` y `compose` se pueden usar bajo MIT o Apache-2.0. Datos del clima de
[Open-Meteo](https://open-meteo.com), CC BY 4.0. Letras de [LRCLIB](https://lrclib.net), si se activan.

Proyecto independiente, sin relación con Smooth, Smooth Desktop, WinRust, Caelestia ni Microsoft.
