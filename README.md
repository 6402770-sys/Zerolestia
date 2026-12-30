# Zerolestia

Un shell de escritorio para Windows 11, escrito en Rust: un marco alrededor de la pantalla del que salen la barra, el
launcher y los paneles como si fueran líquidos. Reemplaza a [ZeroBar](https://github.com/6402770-sys/ZeroBar) y
[ZeroStart](https://github.com/6402770-sys/ZeroStart) en un solo programa.

**Está en desarrollo.** Todavía no hay una versión para usar todos los días.

- [Qué va a ser](docs/SPEC.md)
- [Plan y mediciones](docs/PLAN.md)
- [Cómo funciona el motor](docs/DESIGN.md) (documento de Smooth Desktop)

## Compilar

Hacen falta [Rust](https://rustup.rs) y las herramientas de C++ de Visual Studio.

```powershell
cargo build -p smooth-shell --profile fast
```

```powershell
target\fast\zerolestia.exe --try
```

`--try` lo abre al lado de la barra de Windows, sin ocultar nada ni tomar teclas. Si alguna vez la barra de Windows no
vuelve: `zerolestia.exe --restore`.

El prototipo del marco:

```powershell
cargo run --release -p smooth-compose --example frame
```

## Licencia y créditos

Software libre bajo la [GNU GPL, versión 3](LICENSE).

Zerolestia es una versión modificada, desde diciembre de 2026, de
[Smooth Desktop](https://github.com/laroping/smooth-desktop), que a su vez parte de
[Smooth](https://github.com/fursonek/smooth), de fursonek y colaboradores (GPL-3.0). El explorador, el administrador de
tareas y lo que comparten vienen de [WinRust](https://github.com/HuhDept/WinRust), © 2026 Lemxy, MIT o Apache-2.0
([licenses/winrust](licenses/winrust)), también modificados. El marco y los paneles que fluyen se inspiran en
[Caelestia-shell](https://github.com/caelestia-dots/shell) (GPL-3.0); están escritos de nuevo para Windows.

Los crates `motion`, `shapes` y `compose` se pueden usar bajo MIT o Apache-2.0. Datos del clima de
[Open-Meteo](https://open-meteo.com), CC BY 4.0.

Proyecto independiente, sin relación con Smooth, Smooth Desktop, WinRust, Caelestia ni Microsoft.
