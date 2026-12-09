---
id: GUIA-IDENTIDAD-AG
version: 1
created: 2026-11-29
owner: marketing
status: propuesta-en-revision
source_ids:
  - REPO:README.md:3-12
  - REPO:README.md:45-51
  - REPO:README.md:64-81
  - REPO:docs/roadmap/STATUS.md:65
  - REPO:docs/governance/external-deliverables.md:24,50-51
  - MEASURE:WCAG2.1-contrast-2026-11-29
related:
  - ../../.kaizen/team/projects/identidad-logo/propuesta-identidad.md
---

# Guía de identidad — Anti-Gravital

> Estado: propuesta del equipo (tarea B1). No marca cerrada la casilla de
> branding en [`docs/roadmap/STATUS.md`](../roadmap/STATUS.md). El acuerdo y la
> geometría detallada están en la [propuesta de identidad](../../.kaizen/team/projects/identidad-logo/propuesta-identidad.md).
> Idioma canónico del proyecto: inglés (ADR-0008); esta guía sigue el idioma
> del resto de `docs/`.

## 1. Concepto

**El núcleo suspendido.** Un hexágono vacío —núcleo modular, ligero y
auditable— flota sobre dos chevrones ascendentes que representan el campo
anti-gravedad y las capas de *The Shield*. La levitación se comunica con el
espacio negativo entre núcleo y chevrones, no con una línea de suelo.
Anclaje: `README.md:3-12` (posicionamiento) y `README.md:64-81` (The Shield,
19 crates, binario estático de 5.3 MB).

Tagline operativo (no registrado): *ligero por diseño, seguro por defecto*.

## 2. Assets

| Archivo | Uso |
| --- | --- |
| [`../assets/anti-gravital-mark.svg`](../assets/anti-gravital-mark.svg) | Símbolo, versión para fondo claro |
| [`../assets/anti-gravital-logo.svg`](../assets/anti-gravital-logo.svg) | Lockup: símbolo + wordmark `Anti-Gravital` |
| [`../assets/anti-gravital-mark-mono.svg`](../assets/anti-gravital-mark-mono.svg) | Monocromo: un solo color (`ag-void`); sobre fondo oscuro sustituir por `ag-cloud` |

Los tres son SVG puro, auto-contenidos, sin JavaScript, sin referencias
remotas, con `viewBox`, `role="img"` y `<title>` accesible. No se versionan
rasteres.

Ejemplo de uso en Markdown:

```markdown
![Anti-Gravital](../assets/anti-gravital-logo.svg)
```

Para fondo oscuro, usa el mark con los tokens de la columna «oscuro» de la
tabla siguiente (los assets incluidos son la variante clara; la guía de color
permite reemplazar los dos `fill`/`stroke` sin tocar la geometría).

## 3. Paleta

| Token | Hex | Rol |
| --- | --- | --- |
| `ag-void` | `#0B1120` | Tinta principal / fondo oscuro |
| `ag-cloud` | `#F8FAFC` | Fondo claro / texto sobre oscuro |
| `ag-core` | `#4338CA` | Núcleo sobre claro; enlaces |
| `ag-core-soft` | `#A5B4FC` | Núcleo sobre oscuro |
| `ag-lift` | `#22D3EE` | Levitación sobre oscuro |
| `ag-lift-deep` | `#0E7490` | Levitación sobre claro |
| `ag-slate` | `#475569` | Texto secundario sobre claro |

Contraste WCAG 2.1 (fórmula de luminancia relativa, medido localmente el
2026-11-29; comando reproducible en la propuesta):

| Par | Ratio | Resultado |
| --- | --- | --- |
| `ag-void` / `ag-cloud` | 18.00:1 | AAA |
| `ag-core` / `ag-cloud` | 7.55:1 | AAA |
| `ag-lift-deep` / `ag-cloud` | 5.12:1 | AA texto, AAA gráficos |
| `ag-slate` / `ag-cloud` | 7.24:1 | AAA |
| `ag-cloud` / `ag-void` | 18.00:1 | AAA |
| `ag-lift` / `ag-void` | 10.42:1 | AAA |
| `ag-core-soft` / `ag-void` | 9.45:1 | AAA |
| `ag-core` / `ag-void` | 2.38:1 | **Prohibido** |

Regla: fondo claro → `ag-core` + `ag-lift-deep`; fondo oscuro → `ag-core-soft`
+ `ag-lift`. Nunca `ag-lift` sobre claro ni `ag-core` sobre oscuro.

## 4. Tipografía

Sin webfonts ni dependencias nuevas:

```
system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif
```

Wordmark: 700, `letter-spacing: -0.8`. Código:
`ui-monospace, SFMono-Regular, Consolas, "Liberation Mono", monospace`.
El wordmark del SVG usa la pila anterior con fallbacks; su aspecto puede
variar ligeramente entre sistemas y el viewBox ya reserva margen para ello.

## 5. Reglas de uso

- Tamaños mínimos: mark 16 px (12 mm impreso); lockup 160 px (45 mm);
  wordmark aislado 18 px.
- Espacio libre: ≥ 0.25 × la altura del mark en los cuatro lados.
- Fondos: `ag-cloud`/blanco con la variante clara; `ag-void` con la variante
  oscura; sobre foto o degradado, placa sólida previa.
- No estirar, sesgar, rotar ni cambiar los 5 unidades de separación entre
  núcleo y chevrón. No añadir sombras, degrades ni contornos. No invertir los
  chevrones. No poner texto dentro del mark. No incrustar scripts ni URLs.

## 6. Geometría (resumen)

`viewBox 0 0 64 64`. Hexágono de centro `(32,24)`, `R=11`, hueco `r=4.5`,
con `fill-rule="evenodd"`. Chevrones rellenos (no trazos, por portabilidad):
`M32 40 L21.5 46.5 L21.5 49.5 L32 43 L42.5 49.5 L42.5 46.5 Z` y
`M32 46.5 L16 54 L16 56.5 L32 49 L48 56.5 L48 54 Z`. Hueco de levitación:
5 unidades entre `y=35` y `y=40`. Coordenadas completas en la propuesta.

## 7. Verificación y límites

- KPI cumplido en B1: 3 SVG + 2 documentos nuevos, 0 dependencias, 0 raster,
  0 secretos; pares de texto ≥ 4.5:1 y pares gráficos ≥ 3:1 (medición real).
- Render local verificado con ImageMagick (MSVG): mark a 16 px y 256 px con
  bbox `33x45+16+13` (núcleo + dos chevrones). Los chevrones pasaron de trazo
  a polígono relleno porque ese backend no dibujaba `stroke`; hallazgo
  documentado en la propuesta, no silenciado.
- **Aplicación al README (B2, 2026-11-29)**: el lockup quedó debajo del título
  (`README.md:3-6`) y la guía está enlazada en los dos mapas de documentación
  (inglés y español). Evidencia reproducible:
  `grep -n 'anti-gravital-logo.svg\|docs/brand/IDENTIDAD.md' README.md`.
- **No verificado**: render en navegador y revisión humana a 16 px. No se cerró
  ninguna casilla de roadmap: `docs/governance/external-deliverables.md:50-51`
  condiciona el branding a acuerdo humano con el equipo de diseño.
- `docs/governance/external-deliverables.md:50-51` condiciona el branding a
  acuerdo con diseño: este proyecto es ese acuerdo en curso; el cierre lo
  decide un humano.
