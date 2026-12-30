# HANDOFF

Leer esto primero. Se actualiza al cerrar cada tarea.

## Estado (2026-12-30)
F0 (fork con identidad propia) y F1 (prototipo del marco) hechas. Commiteadas en la rama `base-zerolestia`;
`main` sigue en `upstream/main` (Smooth 1.0.5). No hay repo en GitHub ni nada subido.

- Qué es y decisiones del usuario: `docs/SPEC.md`. Fases, mediciones y decisiones técnicas: `docs/PLAN.md`.
- Motor: `docs/DESIGN.md` (de Smooth, sigue valiendo).

## Lo que cambió respecto de Smooth
- `tools/rebrand.sh`: renombra todo lo que Windows ve (exe, datos, mutex, clases, registro). Los crates siguen siendo `smooth-*`.
- `crates/compose/src/fluid.rs`: marco y paneles que fluyen, con tests. `crates/compose/examples/frame.rs`: el prototipo.
- `crates/compose/src/painter.rs`: `shape`. `crates/files/build.rs` y `crates/tasks/build.rs`: manifiesto para que sus tests arranquen.
- Quitado: `install::renamed*` y `WAS` (se llevaban los datos del Smooth viejo). `updates` viene en `false`. Versión 0.1.0.

## Comandos
- `cargo build -p smooth-shell --profile fast` y `target\fast\zerolestia.exe --try` (no oculta la barra ni toma teclas).
- `cargo run --release -p smooth-compose --example frame` (tocar el centro del borde de arriba; `--auto`, `--hold`, `--rest`, `--seconds N`).
- `tools\frame-cost.ps1`: mide el prototipo, incluido `dwm.exe`.
- Tests: `cargo test --workspace`. Pasan 1.638; falla uno por los contadores de disco apagados en esta PC (PLAN, Problemas conocidos).

## Cuidado
- El usuario usa Smooth Desktop instalado. No cerrarlo ni tocar `%LOCALAPPDATA%\Smooth Desktop`. Para probar datos aparte: `ZEROLESTIA_HOME`.
- No correr Zerolestia sin `--try` mientras Smooth esté abierto: los dos reemplazan la misma barra.
- Medir siempre también `dwm.exe`: el proceso propio puede dar 0 % y el costo estar ahí.
- No hay Python en la máquina. `~/Downloads/Compressed` tiene el código de Caelestia 2.7.0, Smooth 1.0.5 y WinRust 0.9.1.

## Próximo paso
F2: llevar `Fluid` a `crates/shell/src/overlay.rs`, reservar los cuatro lados, y la barra unida, con píldoras o con islas.
F4 (búsqueda en toda la PC, `crates/platform/src/files.rs`) es independiente y se puede hacer antes.
