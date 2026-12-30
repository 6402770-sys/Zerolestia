#!/usr/bin/env bash
# Le pone la identidad de Zerolestia a un árbol de Smooth Desktop. Es repetible: correrlo dos veces no cambia nada.
#
# Sirve para traer novedades de upstream con pocos conflictos: aplicarlo primero sobre upstream/main en una rama
# aparte y recién después mezclar esa rama (ver docs/PLAN.md, "Traer cambios de upstream").
#
# Nada de lo que Windows ve puede coincidir con un Smooth Desktop instalado: exe, carpeta de datos, mutex, clases de
# ventana, mensajes registrados, tareas programadas y claves del registro. Los nombres de los crates (smooth-*) quedan.
set -euo pipefail
cd "$(dirname "$0")/.."

mapfile -d '' files < <(find crates -type f \( -name '*.rs' -o -path '*/lang/*.txt' \) -print0)
perl -CSD -Mutf8 -i -pe '
  s/laroping\/smooth-desktop/6402770-sys\/Zerolestia/g;
  s/Smooth contributors/\x{1}/g;
  s/Smooth Desktop/Zerolestia/g;
  s/SmoothDesktop/Zerolestia/g;
  s/smooth-desktop/zerolestia/g;
  # Ayudantes con otro prefijo: el código busca los procesos propios por "empieza con zerolestia".
  s/\bsmooth-(shell|keys)\b/zero-$1/g;
  s/\bSmooth-Shell\b/Zero-Shell/g;
  s/smooth-(apps-watch|arguments|update|probe)-/zerolestia-$1-/g;
  # Clases de ventana, propiedades, mensajes y mutex: siempre adentro de una cadena.
  s/"Smooth(?=[A-Z])/"Zerolestia/g;
  s/(Local\\{1,2})Smooth(?=[A-Z])/$1Zerolestia/g;
  s/"Smooth (keys|test|Screenshot)/"Zerolestia $1/g;
  s/(Program Files\\{1,2})Smooth(?=\\)/$1Zerolestia/g;
  s/folder\("ProgramFiles", "Smooth"\)/folder("ProgramFiles", "Zerolestia")/g;
  # Lo que Files y Task Manager comparten entre procesos.
  s/(Local\\{1,2})(WinRust|RTaskMgr)/$1Zerolestia-$2/g;
  s/"RTaskMgr-(Activate-Window|Main-Window)/"Zerolestia-RTaskMgr-$1/g;
  s/\bSoftware(\\{1,2})WinRust\b/Software$1Zerolestia$1WinRust/g;
  s/\bSMOOTH_(HOME|TEST|SCREEN|HOPS)\b/ZEROLESTIA_$1/g;
  s/\x{1}/Smooth contributors/g;
' "${files[@]}"
for kind in ico manifest; do
  if [ -f "crates/shell/res/smooth-desktop.$kind" ]; then mv "crates/shell/res/smooth-desktop.$kind" "crates/shell/res/zerolestia.$kind"; fi
done
perl -i -pe 's/SmoothDesktop|Smooth Desktop/Zerolestia/g; s/smooth-desktop/zerolestia/g' crates/shell/res/zerolestia.manifest
perl -i -pe 's/^name = "smooth-desktop"/name = "zerolestia"/' crates/shell/Cargo.toml
