---
id: PROP-B1-IDENTIDAD
task: B1-concepto-identidad
agent: marketing
created: 2026-11-29
status: propuesta
autonomy: propose
source_ids:
  - REPO:README.md:3-12
  - REPO:README.md:45-51
  - REPO:docs/roadmap/STATUS.md:65
  - REPO:docs/governance/external-deliverables.md:24,50-51
  - MEASURE:WCAG2.1-contrast-2026-11-29
local_evidence: "README.md, docs/roadmap/STATUS.md, docs/governance/external-deliverables.md (leídos en este repositorio); ninguna fuente externa consultada"
external_sources: "No aplica: decisión de diseño, no normativa/dinero/datos. Ningún source_id externo citado."
---

# Propuesta de identidad visual — Anti-Gravital (B1)

## 1. Concepto: «el núcleo suspendido»

El símbolo es un **núcleo hexagonal vacío que flota sobre dos frentes ascendentes**.
Cada elemento significa algo verificable en el producto:

| Elemento | Significado | Anclaje en el repositorio |
| --- | --- | --- |
| Hexágono con hueco | Núcleo modular, ligero y **auditable**: se ve a través de él. Un crate, no un bloque opaco. | `README.md:48-51` (19 crates, binario estático 5.3 MB), `README.md:64-77` |
| Dos chevrones ascendentes anidados | El campo **anti-gravedad** que sostiene el núcleo; también las capas apiladas de **The Shield**. | `README.md:64-66` |
| Separación vacía entre núcleo y chevrones | La levitación: el espacio negativo **es** el mensaje. No se dibuja una línea de suelo. | Nombre y posicionamiento (`README.md:3-6`) |

El mark no intenta ilustrar una nave ni una flecha hacia abajo: invierte la
convención gravitacional y la convierte en una forma geométrica neutra, legible
a 16 px y reproducible con cuatro primitivas SVG (`path`, `line`, `polyline`, `circle` no usado).

Frase de uso interno: *«ligero por diseño, seguro por defecto»* (derivada de
`README.md:64-66` y `README.md:79-81`). Es tagline operativo, no eslogan registrado.

## 2. Geometría precisa (para implementar en SVG)

Lienzo: `viewBox="0 0 64 64"`. Eje de simetría `x = 32`. Unidades = px del viewBox.

**A. Núcleo (hexágono apuntado arriba, hueco).**
Centro `(32, 24)`, radio circunscrito `R = 11`, radio del hueco `r = 4.5`.
Vértices exteriores, en sentido horario desde el ápice superior:

```
32.000,13.000  41.526,18.500  41.526,29.500
32.000,35.000  22.474,29.500  22.474,18.500
```

Vértices interiores (mismo centro, `r = 4.5`):

```
32.000,19.500  35.897,21.750  35.897,26.250
32.000,28.500  28.103,26.250  28.103,21.750
```

Se dibuja un único `<path>` con los dos contornos y `fill-rule="evenodd"`
(contorno exterior en sentido horario, interior en sentido antihorario) para
obtener el anillo sin máscara ni referencia externa. Grosor resultante del
anillo: `6.5` unidades.

**B. Frente de levitación inferior (dos chevrones anidados, rellenos).**
Se usan **polígonos rellenos, no trazos**: `fill` garantiza la misma geometría
en cualquier renderizador (ver hallazgo en §7). Grosor vertical 3 y 2.5 unidades.

Chevron interno (ápice exterior `(32,40)`, ápice interior `(32,43)`):

```
M32 40 L21.5 46.5 L21.5 49.5 L32 43 L42.5 49.5 L42.5 46.5 Z
```

Chevron externo (ápice exterior `(32,46.5)`, ápice interior `(32,49)`):

```
M32 46.5 L16 54 L16 56.5 L32 49 L48 56.5 L48 54 Z
```

**C. Hueco de levitación (negative space).**
Ápice inferior del núcleo `y = 35`; ápice exterior del chevron interno `y = 40`.
Separación exacta: **5 unidades** (= 7.8 % de la altura del viewBox).
Es la medida crítica: no reducir por debajo de 4 unidades o el mark se lee
como un núcleo «apoyado». El segundo chevrón queda separado del primero
(≈ 3.5 unidades en el eje central), sin solapamiento.

**D. Lockup.** `viewBox="0 0 320 64"`. Mark reutilizado como `<svg>` anidado
en `(0, 0, 64, 64)`. Wordmark `Anti-Gravital`, `x = 80`, `y = 42`,
`font-size = 30`, `font-weight = 700`, `letter-spacing = -0.8`. El texto
termina alrededor de `x ≈ 240-280` según el sistema; el lienzo de 320 deja ≥ 40
unidades de margen derecho y absorbe la variación de métricas sin recorte.
Sin `<text>` dentro del mark.

## 3. Paleta y contraste (medido, no estimado)

| Token | Hex | Rol | Uso |
| --- | --- | --- | --- |
| `ag-void` | `#0B1120` | Tinta principal / fondo oscuro | Texto sobre claro; fondo del lockup oscuro |
| `ag-cloud` | `#F8FAFC` | Fondo claro / texto sobre oscuro | Fondo del mark claro; texto sobre `ag-void` |
| `ag-core` | `#4338CA` | Núcleo (índigo 700) | Relleno del hexágono sobre fondo claro; enlaces |
| `ag-core-soft` | `#A5B4FC` | Núcleo sobre oscuro (índigo 300) | Relleno del hexágono sobre `ag-void` |
| `ag-lift` | `#22D3EE` | Levitación (cian 400) | Chevrones sobre fondo oscuro; acento UI |
| `ag-lift-deep` | `#0E7490` | Levitación sobre claro (cian 700) | Chevrones sobre fondo claro |
| `ag-slate` | `#475569` | Texto secundario sobre claro | Metadatos, captions |

Contraste WCAG 2.1 calculado con la fórmula de luminancia relativa
(Python local, 2026-11-29; salida real reproducida abajo):

| Par | Ratio | WCAG AA |
| --- | --- | --- |
| `ag-void` sobre `ag-cloud` | 18.00:1 | AAA (texto) |
| `ag-core` sobre `ag-cloud` | 7.55:1 | AAA (texto), AAA (no-texto) |
| `ag-core` sobre `#FFFFFF` | 7.90:1 | AAA (texto) |
| `ag-lift-deep` sobre `ag-cloud` | 5.12:1 | AA (texto), AAA (no-texto) |
| `ag-slate` sobre `ag-cloud` | 7.24:1 | AAA (texto) |
| `ag-cloud` sobre `ag-void` | 18.00:1 | AAA (texto) |
| `ag-lift` sobre `ag-void` | 10.42:1 | AAA (texto), AAA (no-texto) |
| `ag-core-soft` sobre `ag-void` | 9.45:1 | AAA (texto) |
| `ag-core` sobre `ag-void` | 2.38:1 | **NO USAR** en oscuro |

> Nota de honestidad: en la primera pasada se evaluó cian-600 `#0891B2`
> (3.52:1 sobre `ag-cloud`). Cumplía el mínimo de 3:1 para gráficos pero no
> el de 4.5:1 para texto; por eso el token de fondo claro se fijó en cian-700
> `#0E7490` (5.12:1). El valor 3.52 se conserva aquí como traza de la decisión.

Comando reproducible (sin secretos):

```bash
python3 - <<'PY'
def lum(h):
    h=h.lstrip('#'); r,g,b=[int(h[i:i+2],16)/255 for i in (0,2,4)]
    f=lambda c: c/12.92 if c<=0.04045 else ((c+0.055)/1.055)**2.4
    r,g,b=f(r),f(g),f(b); return 0.2126*r+0.7152*g+0.0722*b
def cr(a,b):
    x,y=lum(a),lum(b); return (max(x,y)+0.05)/(min(x,y)+0.05)
for a,b in [('#4338CA','#F8FAFC'),('#0B1120','#F8FAFC'),('#0E7490','#F8FAFC'),('#475569','#F8FAFC'),('#F8FAFC','#0B1120'),('#22D3EE','#0B1120'),('#A5B4FC','#0B1120'),('#4338CA','#0B1120')]:
    print(a,b,f'{cr(a,b):.2f}:1')
PY
```

**Regla de color:** fondo claro → `ag-core` + `ag-lift-deep`; fondo oscuro →
`ag-core-soft` + `ag-lift`. Nunca `ag-core` sobre `ag-void` (2.38:1).
Nunca `ag-lift` sobre fondo claro (insuficiente para texto y gráficos).

## 4. Tipografía (cero dependencias)

Pila del sistema, sin webfonts, sin descargas, sin lintas nuevas:

```
system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif
```

- Wordmark: 700 (bold), `letter-spacing: -0.8`, caja alta solo la inicial.
- Cuerpo de documentación: la pila que ya use el sitio; la identidad no impone
  una fuente de cuerpo nueva.
- Monoespacio para código: `ui-monospace, SFMono-Regular, Consolas, "Liberation Mono", monospace`.
- Letra usada en el wordmark embebido en SVG con `font-family` y fallbacks:
  el aspecto puede variar entre sistemas; por eso el viewBox del lockup
  reserva margen derecho holgado (el render local terminó en `x≈182` de 320).

## 5. Reglas de uso

**Tamaños mínimos**

- Mark: 16 px digital; 12 mm impreso (por debajo se cierra el hueco del núcleo).
- Lockup: 160 px de ancho digital; 45 mm impreso.
- Wordmark aislado: 18 px.

**Espacio libre (clear space)**

Mínimo `0.25 ×` la altura del mark (16 unidades en el viewBox de 64) en los
cuatro lados. En el lockup se mide desde el borde del símbolo y del texto.
Ningún otro elemento gráfico, regla o borde entra en esa zona.

**Fondos**

- Claro: `ag-cloud` o `#FFFFFF`. Mark en `ag-core` + `ag-lift-deep`.
- Oscuro: `ag-void`. Mark en `ag-core-soft` + `ag-lift`.
- Fondo fotográfico o degradado: placa sólida `ag-cloud` o `ag-void` debajo.
- El SVG monocromo usa un único `fill` fijo `ag-void`; para fondo oscuro se
  sustituye por `ag-cloud` (misma geometría, sin `currentColor`, para que
  renderice también en visores SVG sin CSS).

**Qué NO hacer**

1. No estirar, sesgar, rotar el mark ni alterar los 5 px de separación.
2. No cambiar el hexágono por un círculo, escudo ni triángulo.
3. No añadir sombra, degrade, relieve ni contorno grueso.
4. No invertir los chevrones (apuntar hacia abajo contradice el concepto).
5. No usar `ag-lift` sobre claro ni `ag-core` sobre oscuro (ver ratio 2.38:1).
6. No colocar texto dentro del mark ni incrustar el wordmark en el símbolo.
7. No convertir a raster para documentación versionada; el formato canónico es SVG.
8. No añadir `script`, `foreignObject`, `@import`, URL remotas ni fuentes embebidas a los assets.

## 6. Variantes y archivos

| Variante | Archivo | Contenido |
| --- | --- | --- |
| Símbolo | `docs/assets/anti-gravital-mark.svg` | Núcleo `ag-core` + chevrones `ag-lift-deep`, sobre fondo claro |
| Lockup | `docs/assets/anti-gravital-logo.svg` | Mark + wordmark `Anti-Gravital` en `ag-void` |
| Monocromo | `docs/assets/anti-gravital-mark-mono.svg` | Misma geometría en `ag-void` (un solo color) |

Las tres son SVG puro, auto-contenidos, con `viewBox`, `role="img"` y `<title>`.

## 7. Evidencia, KPI e hipótesis verificable

- **Evidencia local:** `README.md:3-12,45-51,64-81`; `docs/roadmap/STATUS.md:65`;
  `docs/governance/external-deliverables.md:24,50-51`. Leídos en este repositorio
  el 2026-11-29. No se consultaron fuentes externas (L-5/S-15).
- **Medición:** salida real del script WCAG arriba; ratios redondeados a 2 decimales.
- **KPI de esta tarea:** 3 SVG + 2 documentos nuevos; 0 dependencias nuevas;
  0 binarios raster; 0 secretos; todos los pares de texto usados ≥ 4.5:1 y todos
  los pares gráficos ≥ 3:1.
- **Render parcial verificado:** `convert -background white docs/assets/anti-gravital-mark.svg -resize 16x16 /tmp/opencode/ag-mark-16.png` → exit 0. El mark renderizado a 256 px (`convert ... -resize 256x256`) muestra bbox `33x45+16+13`, es decir núcleo y dos chevrones presentes. Es un render con el backend MSVG de ImageMagick, **no** un navegador; no equivale a revisión de diseño humana.
- **Hallazgo corregido durante B1 (S-11, no seguridad):** la primera versión de los chevrones usaba `<path fill="none" stroke="...">`; el backend MSVG de ImageMagick no dibujó los trazos (bbox `21x23+22+13`, solo el hexágono). Se sustituyeron por polígonos rellenos y el bbox pasó a `33x45+16+13`. No se silenció el hallazgo: queda documentado aquí y la geometría final usa `fill`.
- **Hipótesis verificable (para B2 / revisión):** «el mark sigue siendo reconocible a 16 px y el contraste medido se mantiene tras aplicarlo al README». El render local a 16 px ya está ejecutado; falta la reejecución del contraste sobre los colores finales del README y la revisión en navegador. La aplicación al README es responsabilidad de B2 y este agente no la modifica.

## 8. Limitaciones y escalados

1. `docs/governance/external-deliverables.md:50-51` dice que ningún branding
   entra al repositorio hasta acordar lineamientos con el equipo de diseño.
   Este proyecto de equipo (`charter.md`) es ese acuerdo en curso; **no** se
   marcan casillas en `STATUS.md` ni se edita `external-deliverables.md`.
   Corresponde a B2 / humano decidir el cierre de la casilla `STATUS.md:65`.
2. No se crea entrada de diario `docs/kaizen/journal/` ni outbox S-11: el
   alcance asignado es exclusivamente estos cinco archivos; el orquestador
   decide si los registra. No hay hallazgo de seguridad que reportar.
3. No se delegó a subagentes: el contraste se verificó localmente con comando
   reproducible. Profundidad usada: `KAZEN_AGENT_DEPTH=1` (tope 2).
4. Las decisiones de marca son recomendación (`autonomy: propose`): requieren
   consenso del equipo antes de declarar casilla cerrada.
