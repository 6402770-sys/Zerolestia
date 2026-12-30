# Zerolestia: qué es

Un shell de escritorio para Windows 11, en Rust, que reemplaza a ZeroBar y a ZeroStart en un solo programa.
Usa el motor de Smooth Desktop y toma la forma y la interacción de Caelestia-shell.

## Decisiones del usuario (2026-12-30)

| Tema | Decisión |
|---|---|
| Base | Fork de Smooth Desktop. Licencia GPL-3.0 |
| Marco | Alrededor de toda la pantalla, con opción de apagarlo |
| Barra | Abajo. La vertical queda para el final, cuando haya una versión estable |
| Explorador y administrador de tareas | Se conservan como vienen |
| Búsqueda del Inicio | Tiene que encontrar cualquier archivo o carpeta de la PC, también `AppData` |
| Píldoras | Tienen que ser opcionales: no a todos les gustan |
| Funciones de ZeroBar y ZeroStart | Solo las que valgan la pena, y al final salvo que entren solas en el camino |
| Nombre | Zerolestia |

## Cómo se ve

- **Marco.** Una banda fina rodea la pantalla, con las esquinas interiores redondeadas. La barra es el lado de abajo del marco.
- **Paneles que fluyen.** Un panel no aparece encima: crece desde el borde, unido a él por curvas, y vuelve a entrar.
- **Cada borde tiene su tema.**

  | Borde | Panel |
  |---|---|
  | Arriba (el lado opuesto a la barra) | Dashboard: hora, calendario, música, clima, rendimiento |
  | Abajo | Barra y launcher |
  | Derecha | Notificaciones, ajustes rápidos, volumen y brillo, apagado |
  | Izquierda | Libre. Ahí irá la barra vertical |

- **Se abre** acercando el mouse al borde, arrastrando desde él o con el teclado. Cada forma se puede apagar.

## Forma de la barra

Tres estilos, a elección:

1. **Unida:** todo sobre el marco, sin islas ni píldora. Es la predeterminada.
2. **Píldoras:** como Smooth hoy.
3. **Islas:** grupos separados y rectos, sin la píldora central.

La información que hoy vive en la píldora (música, temporizador, avisos) tiene que verse también sin ella.

## Búsqueda de toda la PC

Hoy no aparece `AppData` porque el índice lo saltea a propósito, igual que todo lo oculto, y solo recorre la carpeta del usuario
([files.rs](../crates/platform/src/files.rs), función `walk`).

- Se indexan todos los discos fijos, con carpetas ocultas y de sistema incluidas.
- Lo oculto y lo que es de programas aparece **después** de lo del usuario, salvo que el nombre coincida exacto.
- Se puede excluir carpetas y volver al modo de antes.
- Sin permisos de administrador.

## Presupuesto

Medido con la build release, fondo sólido, en la PC del usuario (Ryzen 7 9800X3D, 2560×1440 a 180 Hz).

| | Objetivo | Referencia |
|---|---|---|
| RAM privada del proceso principal, en reposo | ≤ 60 MB | Smooth: 57 MB. ZeroBar + ZeroStart: 145-155 MB |
| CPU en reposo | ≤ 0,03 % | Smooth: ~0,016 %. ZeroBar: 0,025 % |
| Lo que agrega el marco | ≤ 3 MB y 0 % en reposo | |
| CPU propia al abrir o cerrar un panel | ninguna después de lanzar la animación | |
| Búsqueda en toda la PC | primeros resultados en ≤ 100 ms | |

## Reglas

Las cinco de [DESIGN.md](DESIGN.md) siguen valiendo. La primera es la más importante: la barra de Windows siempre puede volver.

Además:

- Nada de lo que Windows ve puede coincidir con un Smooth Desktop instalado ([rebrand.sh](../tools/rebrand.sh)).
- Un juego o un video en pantalla completa no ve nada del marco.
- Con las animaciones de Windows apagadas, los paneles aparecen de una.

## Fuera de alcance

- Reemplazar la pantalla de bloqueo: Windows no lo permite.
- Mosaico automático de ventanas (tiling). En Caelestia eso lo hace Hyprland, no el shell.
