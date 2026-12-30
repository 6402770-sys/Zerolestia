# HANDOFF

Leer esto primero. Se actualiza al cerrar cada tarea.

## Estado (2026-12-30)
F0 (fork), F1 (prototipo), F2 (marco y tres formas de barra) y F3 (paneles que salen del marco) hechas. Todo está commiteado en la
rama `base-zerolestia`: F0 y F1 en `14bf1ea`; F2, las zonas de la barra (cada isla a la izquierda, al centro o a la derecha, arrastrándola) y
F3 en el commit siguiente. `main` sigue en `upstream/main` (Smooth 1.0.5). No hay repo en GitHub.

F3: arriba, el panel general (hora, clima, calendario, música, rendimiento); a la derecha, notificaciones y ajustes rápidos; Inicio y los demás
salen de la barra unida. Se abren apuntando al borde, con clic, tirando o con Win+W y Win+N, y se cierran empujándolos. Todo se puede apagar
en Configuración > Barra y > Atajos. Probado en películas de una copia de prueba: las tres formas, barra arriba, sin marco, barra oculta, tema
claro, vidrio sólido, paneles flotantes. En modo real, con teclas y puntero simulados: Win+W, Win+N, Esc y apuntar al borde de arriba. El shell
real del usuario ya corre con F3 (`target\swap.ps1` lo cierra, pone `target\lab\fast` y lo abre). Falta: varios monitores, otra escala y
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
- Quitado: `install::renamed*` y `WAS` (se llevaban los datos del Smooth viejo). `updates` viene en `false`. Versión 0.1.0.

## Comandos
- `cargo build -p smooth-shell --profile fast` y `target\fast\zerolestia.exe --try` (no oculta la barra ni toma teclas).
- Modo real: el mismo exe sin `--try`, lanzado por el usuario o desde su terminal (lo que esta app escribe en HKCU puede quedar en una copia privada). `--quit` lo cierra y devuelve todo; `--restore` recupera la barra si algo quedó mal.
- `cargo run --release -p smooth-compose --example frame` (tocar el centro del borde de arriba; `--auto`, `--hold`, `--rest`, `--seconds N`).
- `tools\frame-cost.ps1`: mide el prototipo, incluido `dwm.exe`.
- `tools\shell-cost.ps1`: mide el shell y `dwm.exe` con y sin marco. `zerolestia.exe --quit` lo cierra.
- Si el shell real está abierto, `target\fast` está bloqueado: compilar las pruebas con `CARGO_TARGET_DIR=target/lab`.
- `zerolestia.exe --render dash salida.png es`: dibuja una vista con datos inventados y avisa qué texto no entra.
- Tests: `cargo test --workspace`. Shell 87, core 127 y 5, platform 88 y compose 17, bien, con F3; files y tasks no cambiaron desde F1, donde falla uno por los contadores de disco apagados en esta PC (PLAN, Problemas conocidos).

## Cuidado
- El usuario usa Smooth Desktop instalado. No cerrarlo ni tocar `%LOCALAPPDATA%\Smooth Desktop`. Para probar datos aparte: `ZEROLESTIA_HOME`.
- No correr Zerolestia sin `--try` mientras Smooth esté abierto: los dos reemplazan la misma barra.
- Una copia `--try` maneja el sonido, el brillo y las notificaciones de verdad: en las pruebas, no hacer clic en esos botones.
- Medir siempre también `dwm.exe`: el proceso propio puede dar 0 % y el costo estar ahí.
- No hay Python en la máquina. `~/Downloads/Compressed` tiene el código de Caelestia 2.7.0, Smooth 1.0.5 y WinRust 0.9.1.

## Próximo paso
F4: búsqueda en toda la PC (`crates/platform/src/files.rs`), para que aparezcan `AppData` y cualquier otra carpeta. Ver el presupuesto en SPEC.
