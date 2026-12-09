# Decisión de diseño — Identidad visual Anti-Gravital

- **Fecha:** 2026-11-29T07:49:30Z · **Proyecto:** `identidad-logo` · **Tarea:** B1 + B2
- **Alcance:** propuesta e implementación de logo, paleta, tipografía y aplicación real en `README.md`.
- **Autoridad:** el usuario pidió explícitamente proponer, implementar y usar el logo. La decisión de marca queda como propuesta aplicada; el cierre formal de la casilla de roadmap requiere acuerdo humano (`docs/governance/external-deliverables.md:50-51`).

## Decisión adoptada

Concepto **«el núcleo suspendido»**: hexágono vacío (núcleo modular y auditable) flotando 5 unidades sobre dos chevrones ascendentes (anti-gravedad / capas de *The Shield*). Tres variantes SVG auto-contenidas: símbolo, lockup con wordmark y monocromo. Paleta con 7 tokens medidos; tipografía del sistema, sin dependencias ni webfonts.

## Opciones consideradas

1. Mark con trazos (`stroke`) — descartado: el backend MSVG de ImageMagick no los dibujó (bbox `21x23+22+13`); sustituido por polígonos rellenos (bbox `33x45+16+13`). Hallazgo documentado en la propuesta, no silenciado.
2. Cian-600 `#0891B2` para fondo claro — descartado: 3.52:1 (no alcanza 4.5:1 para texto). Se fijó cian-700 `#0E7490` (5.12:1).
3. Raster/PNG como formato canónico — descartado: SVG puro es versionable, escalable y sin binarios.

## Evidencia (comandos ejecutados, salida real)

- `python3` (fórmula WCAG 2.1) → `7.55 / 18.00 / 5.12 / 7.24 / 18.00 / 10.42 / 9.45 / 2.38 : 1`. `ag-core` sobre `ag-void` = 2.38:1 → **prohibido**.
- `python3 -c 'import xml.etree.ElementTree as ET, glob; ...'` → `OK` para los 3 SVG; `viewBox`, `role="img"` y `<title>` presentes.
- `grep -nEi '<script|href=|xlink|data:|@import|javascript' docs/assets/*.svg` → sin coincidencias (solo el namespace XML obligatorio).
- `grep -n 'anti-gravital-logo.svg\|docs/brand/IDENTIDAD.md' README.md` → líneas 4, 6, 564, 1109 (lockup en la cabecera; guía en ambos mapas de documentación).
- `git diff --check` → rc=0. `scripts/kaizen check` → rc=0, 7 comprobaciones en verde.

## Trazabilidad y límites

- **No hay `source_id` normativo aplicable**: es una decisión de diseño, no normativa, dinero, datos personales ni seguridad. `scripts/kaizen-team verify identidad-logo` → rc=0 **pero verde vacío** (`decisions/` no contiene DEC-*); no se presenta como validación de esta decisión. No se citó `LOCAL-003` (plan de otro producto) para no atribuirle una marca que no define (REG-EV-02).
- **No verificado**: render en navegador y revisión humana a 16 px.
- **No marcado**: `docs/roadmap/STATUS.md:65` sigue `- [ ]`; requiere acuerdo humano según `docs/governance/external-deliverables.md:50-51`.
- Sin secretos, dependencias nuevas, rasteres, push ni PR.
