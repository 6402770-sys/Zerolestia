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
| Parecido con Caelestia | Como en el video que mostró, con la barra abajo |
| Ideas de yasbelestia | Los tres grupos: Wallpaper Engine, panel de arriba más completo y borde derecho |
| Letra de las canciones | Al estilo de Spicy Lyrics |
| Diseño del Inicio | El mismo que el portapapeles, con cualquier tipo de archivo y cada uno en su categoría |
| Colores | Además de los que trae el programa, los que agregue el usuario |
| De ZeroStart | Snippets con autoexpansión, ordenar ventanas, unidades en la calculadora, acciones con Ctrl+K y recorrer carpetas desde Inicio |
| Importar ajustes de ZeroStart, ZeroBar o Smooth | No |
| Ícono | Una esfera con marea y luna; sin letra |
| Dónde vive | Repo público en GitHub |
| Nombre | Zerolestia |

## Cómo se ve

- **Marco.** Una banda fina rodea la pantalla, con las esquinas interiores redondeadas. La barra es el lado de abajo del marco.
- **Paneles que fluyen.** Un panel no aparece encima: crece desde el borde, unido a él por curvas, y vuelve a entrar.
- **Cada borde tiene su tema.**

  | Borde | Panel |
  |---|---|
  | Arriba (el lado opuesto a la barra) | Dashboard con cuatro pestañas: General (con próximos eventos), Música (con letra, si se activa), Rendimiento y Clima |
  | Abajo | Barra y launcher |
  | Derecha | Notificaciones, ajustes rápidos, volumen y brillo, no dormir, micrófono, papelera, actualizaciones, apagado |
  | Izquierda | Libre. Ahí irá la barra vertical |

- **Los colores salen del fondo**, en todo el shell y no solo en lo resaltado. Se puede apagar, o elegir un color propio. Con Wallpaper Engine, del fondo que de verdad se ve.
- **Inicio** tiene el diseño del portapapeles: categorías arriba (Todo, Aplicaciones, Carpetas, Documentos, Imágenes, Videos, Audio, Otros), resultados a la izquierda y vista previa a la derecha. `>` muestra comandos. Se puede volver a la cuadrícula.
- **Apagado, volumen y avisos** salen del borde derecho, chicos. Se puede volver a verlos en la barra.
- **Se abre** acercando el mouse al borde, arrastrando desde él o con el teclado. Cada forma se puede apagar.

## Forma de la barra

Tres estilos, a elección:

1. **Unida:** todo sobre el marco, sin islas ni píldora. Es la predeterminada.
2. **Píldoras:** como Smooth hoy.
3. **Islas:** grupos separados y rectos, sin la píldora central.

La información que hoy vive en la píldora (música, temporizador, avisos) tiene que verse también sin ella.

## Búsqueda de toda la PC

Hecha en F4 ([names.rs](../crates/platform/src/names.rs)). Cómo funciona y cuánto cuesta: [PLAN.md](PLAN.md), "F4 sin administrador".

- Se indexan todos los discos fijos, con carpetas ocultas y de sistema incluidas.
- Lo oculto y lo que es de programas aparece **después** de lo del usuario, salvo que el nombre coincida exacto.
- Se puede excluir una carpeta desde el resultado ("No buscar aquí") y volver al modo de antes en Configuración > Menú Inicio y búsqueda.
- La papelera no se busca y los enlaces no se siguen.
- Sin permisos de administrador.

## Presupuesto

Medido con la build release, fondo sólido, en la PC del usuario (Ryzen 7 9800X3D, 2560×1440 a 180 Hz).

| | Objetivo | Referencia |
|---|---|---|
| RAM privada del proceso principal, en reposo | ≤ 60 MB | Smooth: 57 MB. ZeroBar + ZeroStart: 145-155 MB |
| CPU en reposo | ≤ 0,03 % | Smooth: ~0,016 %. ZeroBar: 0,025 %. Con el contador de Windows; contando ciclos da más (PLAN, F4c) |
| Lo que agrega el marco | ≤ 3 MB y 0 % en reposo | |
| CPU propia al abrir o cerrar un panel | ninguna después de lanzar la animación | |
| Búsqueda en toda la PC | primeros resultados en ≤ 100 ms | Medido: 8 a 41 ms |

## Reglas

Las cinco de [DESIGN.md](DESIGN.md) siguen valiendo. La primera es la más importante: la barra de Windows siempre puede volver.

Además:

- Nada de lo que Windows ve puede coincidir con un Smooth Desktop instalado ([rebrand.sh](../tools/rebrand.sh)).
- Un juego o un video en pantalla completa no ve nada del marco.
- Lo que manda datos a internet sobre lo que hace el usuario viene apagado (las letras). Nada se borra ni se instala sin una pregunta o un clic propio.
- Lo que se escribe en otros programas no se guarda ni se registra, y los snippets no actúan en contraseñas.
- Con las animaciones de Windows apagadas, los paneles aparecen de una.

## Fuera de alcance

- Reemplazar la pantalla de bloqueo: Windows no lo permite.
- Mosaico automático de ventanas (tiling). En Caelestia eso lo hace Hyprland, no el shell.
