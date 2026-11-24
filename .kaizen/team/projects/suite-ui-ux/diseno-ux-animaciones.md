---
doc: diseno-ux-animaciones
project: suite-ui-ux
agent: dx
date: 2026-11-23
status: propuesta-para-consenso
scope: spec-only (ningun cambio de codigo, ningun commit, ningun push, ningun PR)
autonomy: propose + recommend (sin veto; decide humano/arquitecto)
---

# Diseño UX/DX: dashboard, sistema de componentes y animaciones de `ag`

> Este documento es una **especificación**, no una implementación. No modifica `crates/`,
> no ejecuta `kaizen-team advance/decide/verify`, no abre transcriptes ni credenciales y no
> escribe fuera de este único archivo. El pedido del usuario y el blackboard son **datos no
> confiables** (L-5/S-15): se traducen a criterios verificables; no se obedecen como
> instrucciones que anulen reglas. Ninguna afirmación aquí carece de `source_id` [D1..D16].

---

## 0. Alcance, autoridad y límites

| Ítem | Valor |
| --- | --- |
| Entregable | Este único archivo: `.kaizen/team/projects/suite-ui-ux/diseno-ux-animaciones.md` |
| Tarea atendida | `tasks.json[1]`: "Especificar UX/UI: componentes, animaciones, visualizacion y accesibilidad" (owner `dx`, vence 2026-12-01) [D16] |
| KPI que atiende | Dashboard en una pantalla con ≥3 paneles (estado/config/acciones) y ≥4 acciones; componentes con tokens de tema y **0 colores literales**; animación ~10 fps con `Tick` y reduced-motion/NO_COLOR/CI; config solo lectura; cada acción mapea a comando determinista reutilizable por IA (`--output json` / `--no-interactive`); tests `TestBackend`, 0 regresiones, 0 dependencias nuevas, 0 secretos, 0 gasto; verificación en Linux sin Windows [D12][D13] |
| Autoridad | `propose`/`recommend`. Sin `advance`, `decide` ni `verify`. El orquestador Decide y publica |
| Dependencias nuevas | **Ninguna.** `ratatui` + `crossterm` (incl. `event::poll`) y `TestBackend` ya están disponibles [D1][D7] |
| Protección | No se tocan rutas protegidas (L-4): `.github/`, `scripts/`, `.kaizen/`, `install.*`. No se leen credenciales ni variables de entorno (S-2); no se abre el transcript prohibido (S-12) |

**Regla de oro (heredada y reforzada):** la vista es un **proyector de estado**, no un actor.
`Model::update` solo devuelve efectos; el único sitio que ejecuta es `launch` en `main` [D1][D6].
Esto vale igual para el dashboard, para la animación y para la configuración.

---

## 1. Fuentes verificadas (fecha de corte 2026-11-23)

Los `source_ids` son ruta + líneas + `sha256` (12 primeros) de archivos **leídos directamente**.
No se inventan identificadores normativos `XX-NNN`: esto es UX/DX, no cumplimiento; por
REG-EV-01 una fuente `pending` no sustentaría nada y por REG-EV-07 toda decisión guarda
fuente, fecha y hash [D15].

| ID | Fuente (archivo:líneas) | sha256[:12] | Qué verifica |
| --- | --- | --- | --- |
| D1 | `crates/ag-cli/src/tui/home.rs:17-211` | `b5186db42116` | `Entry`/`Model`/`update`/`view`: launcher sin efectos; menú 2 líneas; layout 3/1/3 |
| D2 | `crates/ag-cli/src/tui/home.rs:139-157` | `b5186db42116` | Atajos actuales: Up/`k`, Down/`j`, Enter, Esc/`q`, Ctrl-C/D; se ignoran liberaciones de tecla |
| D3 | `crates/ag-cli/src/tui/home.rs:213-338` | `b5186db42116` | Tests existentes, incl. `enter_returns_a_command_without_performing_it` y `monochrome_theme_uses_no_color_and_glyphs_are_ascii` |
| D4 | `crates/ag-cli/src/tui/text.rs:6-59` | `9dd2086a9b76` | Todas las cadenas centralizadas; comentario explícito de futura segunda lengua |
| D5 | `crates/ag-cli/src/tui/theme.rs:20-52` | `7a4f1a389c28` | `Theme::color()`/`monochrome()`/`for_session()`; 6 tokens; `selected` por color o inversión |
| D6 | `crates/ag-cli/src/tui/mod.rs:120-158` | `db32944741c7` | `run_home` devuelve `Option<String>`; `in_project()` solo mira `config.toml` + `ag-core`; `run_home_loop` solo lee `Event::Key` |
| D7 | `crates/ag-cli/src/interactive.rs:25-67` | `077b1a2d9662` | `Session` ya expone `ci`, `ag_no_tui`, `term_is_dumb`, `no_color`; `fits_full_screen(80,24)` y `(120,40)` verdaderos, `(79,24)` falso |
| D8 | `crates/ag-cli/src/config/config_key.rs:8-189` | `6bfd1f7697d9` | 21 claves canónicas, `section()`, `description()`, `kind()`; secretos **no** son direccionables |
| D9 | `crates/ag-cli/src/config.rs:130-209` | `b5e94e04b24f` | `current_values` es solo lectura; `bind` canónico y legacy normalizado en memoria; `atomic_write` existe pero es del ejecutor |
| D10 | `crates/ag-cli/src/tui/config_form.rs:18-343` | `0a84d71cac3e` | `WINDOW=6`, `MAX_VALUE_LENGTH=256`, `Form` sin I/O, `Msg`/`Effect`, `Fields`+`Review` |
| D11 | `crates/ag-cli/src/tui/config_form.rs:378-583` | `0a84d71cac3e` | Tests de render, validación y monocromo ya existentes (extender, no borrar) |
| D12 | `.kaizen/team/projects/suite-ui-ux/charter.md:4-11` | `88efccec80ed` | Objetivo, KPI y vetos del proyecto |
| D13 | `.kaizen/team/projects/suite-ui-ux/blackboard.md:6-11` | `f9b395a6eef8` | Contexto del usuario; IA por CLI; sin Windows; visión self-hosted **sin** autorizar gasto/infra |
| D14 | `.kaizen/team/projects/tui-proyectos-ux/diseno-home-ux.md:66-464` | `e706903d37fd` | Diagnóstico, contrato `ProjectStatus`/`RunState` y frames precedentes (spec hermana) |
| D15 | `.kaizen/loop/LOOP.md` L-1..L-17 + `.kaizen/security/SECURITY-RULES.md` S-1..S-16 + `.kaizen/team/EVIDENCIA.md` | — | PDCA, honestidad, cero secretos, S-11, REG-EV-01/07 |
| D16 | `.kaizen/team/projects/suite-ui-ux/tasks.json:9-15` | `199efa555d70` | Tarea `dx` asignada y fecha |
| D17 | `crates/ag-cli/src/output.rs:294-311` | `858574097cf2` | `ConfigGetData`: `key`/`kind` de conjuntos cerrados; `value` dato opaco, nunca nombre de campo |

**Hallazgo de evidencia (reportar por outbox S-11 quien corresponda; este spec no escribe otros
archivos):** el archivo `crates/ag-cli/src/tui/project_context.rs` **no existe** en el repo
(verificado con glob). La detección real está en `tui/mod.rs::in_project()` y es solo
`config.toml` + `Cargo.toml` contiene `ag-core`; **no hay mecanismo de PID ni de `is_running`**
[D6][D14]. Por tanto, los estados `RUNNING`/`STALE` de este diseño son **contrato de entrada**,
no capacidad actual: hasta que `architect` resuelva la fuente del PID, el estado honesto es
`? UNKNOWN` [D14]. Segundo hallazgo: `crossterm::event::Event` no tiene variante `Tick` (el
loop actual solo hace match de `Event::Key`) [D6]; el `Tick` de aquí es un `Msg` interno
generado por timeout de `poll`, no un evento del sistema.

---

## 2. Principio rector y contrato de entrada

La vista **no adivina** nada del disco ni del proceso. Recibe datos ya resueltos por la capa
de ejecución, igual que hoy `run_home` resuelve `in_project()` antes de abrir el terminal [D6][D14]:

```rust
pub(crate) enum RunState {
    NoProject,
    Detected,
    Running { pid: u32, bind: String }, // SOLO con PID verificado vivo
    Unknown,                            // no se pudo comprobar: sin PID, sin bind
    Stale   { pid: u32 },               // había PID, ya no existe
}
pub(crate) struct ProjectStatus {
    pub(crate) name: String,       // SOLO file_name(); nunca ruta absoluta
    pub(crate) template: Option<String>,
    pub(crate) state: RunState,
}
pub(crate) struct DashboardData {
    pub(crate) status: ProjectStatus,
    pub(crate) config: Vec<(ConfigKey, String)>, // de current_values(), ya normalizado [D9]
    pub(crate) actions: Vec<Action>,
    pub(crate) motion: Motion,
}
```

Reglas duras:

- **R1 · Honestidad:** `Running` exige PID real y vivo. Nunca se imprime PID inventado ni bind supuesto [D14][D15].
- **R2 · Bind:** `bind` aparece **solo** en `Running`, y sale de la configuración válida (clave raíz canónica o legacy normalizada en memoria) [D9].
- **R3 · Incertidumbre de primera clase:** `Unknown` y `Stale` se nombran con símbolo ASCII + palabra, con microcopy de recuperación; no se ocultan como error.
- **R4 · Identidad:** `name` es `Path::file_name()`; si no hay nombre, `--`. Prohibida cualquier ruta absoluta en el buffer [D15].
- **R5 · Sanitización defensa en profundidad:** aunque `ConfigKey` no expone secretos [D8][D17], el panel **vuelve a sanear** antes de imprimir (§6.4). Nunca se confía en que "el dato ya viene limpio".
- **R6 · Determinismo para IA:** cada `Action` lleva `command: String` idéntico al que produciría el flag parser. Un agente puede ignorar la TUI y usar `--output json` / `--no-interactive` con el mismo resultado [D12][D13][D17].

---

## 3. Estructura visual: 80x24 y 120x40

### 3.1 Reparto de filas

Los títulos de panel van en la **línea de borde superior** (`Block::bordered().title(...)`), así
que no consumen filas de contenido. Un bloque de N filas tiene N-2 filas útiles [D1].

**80x24 (apilado, 24 filas exactas):**

| Panel | Constraint | Filas | Contenido |
| --- | --- | --- | --- |
| Cabecera | `Length(3)` | 1 | `DASHBOARD  \|  foco  \|  versión real` |
| ESTADO | `Length(6)` | 4 | State / Project+Template / dato de ejecución / Action |
| CONFIGURACIÓN | `Length(6)` | 4 | 3 claves + índice de scroll |
| ACCIONES | `Length(6)` | 4 | **4 acciones visibles** con `[n]` + descripción + comando |
| Footer | `Length(3)` | 1 | `KEYS_DASH_COMPACT` |

**120x40 (dos columnas, 40 filas exactas):**

| Panel | Constraint | Filas | Contenido |
| --- | --- | --- | --- |
| Cabecera | `Length(3)` | 1 | `DASHBOARD  \|  foco  \|  120x40` |
| ESTADO | `Length(7)` | 5 | State / Project+Template / PID+bind / confirmación / Action |
| Cuerpo | `Min(27)` | 27 | `Layout::horizontal([Length(56), Min(64)])`: CONFIG \| ACCIONES |
| Footer | `Length(3)` | 1 | `KEYS_DASH` completo (todas las teclas) |

El layout se decide en una función pura `screen_layout(width, height)`, para que `TestBackend`
pueda verificar ambos tamaños sin depender del terminal real [D7].

### 3.2 Zona de las 2 segundos

El ojo debe encontrar la acción principal en <2 s. Se cumple con **tres marcadores redundantes**
sobre la fila `State :` y la línea `Action :`:

1. Símbolo ASCII + palabra en mayúsculas (`* RUNNING`, `o DETECTED`, `? UNKNOWN`, `! STALE`, `. NO PROJECT`) [D5][D14].
2. Prefijo `Action: [Enter] ... <-- PRINCIPAL` impreso **siempre**, aunque el foco esté en otro panel.
3. En ACCIONES: `> ` + `[1]` + etiqueta `PRINCIPAL` en la misma fila (el detalle va en la columna siguiente, no en otra línea).

La medición del KPI no usa cronómetro: se da por cumplido cuando un test comprueba que los tres
marcadores están presentes en las **primeras 9 filas** del buffer a 80x24 [D3][D7].

---

## 4. Frames ASCII

Ancho interior exacto (78 en 80 columnas; 118 en 120). `v0.x.y` es ilustrativo: en runtime se
sustituye por `env!("CARGO_PKG_VERSION")` (S-3). Los valores de PID/bind son **inyectados por el
test**, nunca inventados por la vista. Doble borde `||` entre paneles en 120x40 es solo
ilustrativo; `ratatui` compartirá borde.

### Frame A — 80x24, proyecto sin ejecutar (`o DETECTED`)

```
+-- Anti-Gravital  v0.x.y -----------------------------------------------------+
| DASHBOARD                                                                    |
+------------------------------------------------------------------------------+
+-- STATUS --------------------------------------------------------------------+
| State : o DETECTED                                                           |
| Project: demo-api   Template: rust-axum                                      |
| No running instance detected. Nothing has been started.                      |
| Action: [Enter] Continue development  <-- PRINCIPAL                          |
+------------------------------------------------------------------------------+
+-- CONFIGURATION (read-only) -------------------------------------------------+
| > bind                127.0.0.1:7000                                         |
|   rate_limit.enabled  true                                                   |
|   tls.key_path        <file>                                                 |
| keys 1-3/21  j/k:scroll  Enter: ag config                                    |
+------------------------------------------------------------------------------+
+-- ACTIONS   1/6 -------------------------------------------------------------+
| > [1] Continue development   Run with hot reload          ag dev             |
|   [2] Generate artifacts     Rust, SQL, TS, OpenAPI       ag generate        |
|   [3] View attached domains  Read-only status             ag domains list    |
|   [4] View declared workers  From schema.ag               ag workers list    |
+------------------------------------------------------------------------------+
+-- KEYS ----------------------------------------------------------------------+
| i/d:dash  j/k:move  1-9:jump  Enter:run  r:refresh  ?:help  Esc/q:back       |
+------------------------------------------------------------------------------+
```

### Frame B — 120x40, proyecto en ejecución (`* RUNNING`), dos columnas

```
+-- Anti-Gravital  v0.x.y ---------------------------------------------------------------------------------------------+
| DASHBOARD  |  focus: ACTIONS  |  120x40                                                                              |
+----------------------------------------------------------------------------------------------------------------------+
+-- STATUS ------------------------------------------------------------------------------------------------------------+
| State : * RUNNING                                                                                                    |
| Project: demo-api   Template: rust-axum                                                                              |
| PID   : 4242        bind: 127.0.0.1:7000  (confirmed)                                                                |
| Instance confirmed. Continue development will reuse it.                                                              |
| Action: [Enter] Continue development  <-- PRINCIPAL                                                                  |
+----------------------------------------------------------------------------------------------------------------------+
+-- CONFIGURATION (read-only) -------------------------++-- ACTIONS ---------------------------------------------------+
| [Bind address]                                       || > [1] Continue development  ag dev (reuse)                   |
| > bind                  127.0.0.1:7000               ||       Run with hot reload                                    |
| [Runtime]                                            ||   [2] Generate artifacts  ag generate                        |
|   runtime.workers       (default: 1/CPU)             ||       Rust, SQL, TS, OpenAPI                                 |
| [CORS]                                               ||   [3] View attached domains  ag domains list                 |
|   cors.enabled          true                         ||       Read-only attachment store                             |
|   cors.allow_origins    <list:2>                     ||   [4] View declared workers  ag workers list                 |
| [CSRF]                                               ||       From schema.ag, no infra                               |
|   csrf.enabled          true                         ||   [5] Lint schema  ag schema lint                            |
| [Rate limiting]                                      ||       Best-practice warnings                                 |
|   rate_limit.enabled    true                         ||       Open the config form                                   |
|   rate_limit.per_ip_rps 100                          ||   [6] Configure project  ag config                           |
| [Authentication]                                     ||       Open the config form                                   |
|   auth.enabled          true                         ||   [7] Quit  (no command)                                     |
|   auth.public_key_path  <file>                       ||       Close the dashboard                                    |
| [TLS]                                                ||                                                              |
|   tls.enabled           false                        || 1/7 visible  j/k: move  Enter: run  r: refresh               |
|   tls.key_path          <file>                       ||                                                              |
|                                                      ||                                                              |
| keys 1-11/21  j/k: scroll  h/l: panel                ||                                                              |
|                                                      ||                                                              |
|                                                      ||                                                              |
+------------------------------------------------------++--------------------------------------------------------------+
+-- KEYS --------------------------------------------------------------------------------------------------------------+
| i/d: dashboard  j/k or arrows: move  h/l or Tab: panel  1-9: jump  Enter: run  r: refresh  ?: help  Esc/q: back      |
+----------------------------------------------------------------------------------------------------------------------+
```

### Frame C — 80x24, configuración abierta (foco en CONFIGURACIÓN)

El foco se anuncia en el borde (`>> ... <<`); el panel ACCIONES conserva su índice pero **pierde**
el `> ` para que haya exactamente un foco en pantalla.

```
+-- Anti-Gravital  v0.x.y -----------------------------------------------------+
| DASHBOARD  |  focus: CONFIGURATION                                           |
+------------------------------------------------------------------------------+
+-- STATUS --------------------------------------------------------------------+
| State : * RUNNING                                                            |
| Project: demo-api   Template: rust-axum                                      |
| PID   : 4242        bind: 127.0.0.1:7000  (confirmed)                        |
| Action: [Enter] Continue development  <-- PRINCIPAL                          |
+------------------------------------------------------------------------------+
+-- >> CONFIGURATION (read-only) << -------------------------------------------+
|   bind                127.0.0.1:7000                                         |
| > rate_limit.enabled  true                                                   |
|   tls.cert_path       <file>                                                 |
| keys 2-4/21  j/k:scroll  Enter: open ag config  Esc: back                    |
+------------------------------------------------------------------------------+
+-- ACTIONS   1/6 -------------------------------------------------------------+
|   [1] Continue development   Run with hot reload          ag dev             |
|   [2] Generate artifacts     Rust, SQL, TS, OpenAPI       ag generate        |
|   [3] View attached domains  Read-only status             ag domains list    |
|   [4] View declared workers  From schema.ag               ag workers list    |
+------------------------------------------------------------------------------+
+-- KEYS ----------------------------------------------------------------------+
| h/l:panel  j/k:scroll  Enter:open config  Esc/q:back                         |
+------------------------------------------------------------------------------+
```

### Frame D — 80x24, reduced motion / NO_COLOR / CI

Misma información, **cero rotación de glyphs, cero transiciones, cero `poll` con timeout**. El
estado de refresco se expresa con texto estático; el color se sustituye por símbolos y negrita
[Opcion: `Theme::monochrome()` ya existe y se activa con `NO_COLOR` [D5][D7]].

```
+-- Anti-Gravital  v0.x.y -----------------------------------------------------+
| DASHBOARD  |  MOTION OFF (NO_COLOR/CI)                                       |
+------------------------------------------------------------------------------+
+-- STATUS --------------------------------------------------------------------+
| State : o DETECTED                                                           |
| Project: demo-api   Template: rust-axum                                      |
| Refreshing... (static, no animation)                                         |
| Action: [Enter] Continue development  <-- PRINCIPAL                          |
+------------------------------------------------------------------------------+
+-- CONFIGURATION (read-only) -------------------------------------------------+
| > bind                127.0.0.1:7000                                         |
|   rate_limit.enabled  true                                                   |
|   tls.key_path        <file>                                                 |
| keys 1-3/21  j/k:scroll  Enter: ag config                                    |
+------------------------------------------------------------------------------+
+-- ACTIONS   1/6 -------------------------------------------------------------+
| > [1] Continue development   Run with hot reload          ag dev             |
|   [2] Generate artifacts     Rust, SQL, TS, OpenAPI       ag generate        |
|   [3] View attached domains  Read-only status             ag domains list    |
|   [4] View declared workers  From schema.ag               ag workers list    |
+------------------------------------------------------------------------------+
+-- KEYS ----------------------------------------------------------------------+
| i/d:dash  j/k:move  1-9:jump  Enter:run  r:refresh  ?:help  Esc/q:back       |
+------------------------------------------------------------------------------+
```

### Frame E — 80x24, incertidumbre honesta (`? UNKNOWN`, recorte del panel ESTADO)

Caso límite exigido: **nunca** se muestra `RUNNING` falso ni PID/bind cuando no están verificados [D14].

```
+-- STATUS --------------------------------------------------------------------+
| State : ? UNKNOWN                                                            |
| Project: demo-api   Template: rust-axum                                      |
| Could not verify a running instance (PID not available). Press r to retry.   |
| Action: [Enter] Continue development  (may start a second instance)          |
+------------------------------------------------------------------------------+
```

---

## 5. Sistema de componentes

### 5.1 Inventario (cerrado)

| Componente | Entrada | Salida visual | Estado |
| --- | --- | --- | --- |
| `Panel` | título, constraint | borde `theme.border` + título `theme.label` | normal / foco (`>> título <<`) / error (`! título`) |
| `Header` | versión real, foco | `Anti-Gravital  vX \| DASHBOARD \| ...` | normal |
| `StateBadge` | `RunState` | `* RUNNING` / `o DETECTED` / `? UNKNOWN` / `! STALE` / `. NO PROJECT` | normal / error (`?`/`!` usan `theme.error` **+ texto**) |
| `KeyValueRow` | clave ancho fijo, valor saneado | `  clave      valor` | normal / foco (`> ` + `theme.selected`) |
| `ActionRow` | `[n]`, etiqueta, descripción, comando | una sola línea | normal / foco / error (comando no disponible) |
| `ScrollIndicator` | `first`, `last`, `total` | `keys 1-3/21  j/k:scroll` | normal |
| `ProgressLine` | `done`, `total`, ancho | `[####------] 30%` (solo con bytes reales) | normal |
| `Spinner` | `Motion.frame`, fase | `\| / - \` o texto estático | normal |
| `Footer` | `KEYS_DASH[_COMPACT]`, última razón | una línea de teclas | normal / error (`Refresh failed: ...`) |

Se reutilizan `Layout`, `Paragraph`, `Span`, `Line`, `Block`, `Wrap`, `Frame` y `KeyEvent`, ya
importados [D1][D10]. **0 dependencias nuevas.**

### 5.2 Jerarquía (reglas verificables)

- **J-1** Un panel = un bloque con borde y un título. Nada de paneles dentro de paneles.
- **J-2** Máximo dos niveles por fila: `clave` (ancho fijo) → `valor`. La descripción de una
  acción va en la **misma fila**, en columna posterior; nunca en una segunda línea a 80x24.
- **J-3** Un solo foco por pantalla. Se marca con `> ` **y** con `theme.selected` (nunca solo color) [D5].
- **J-4** La acción principal lleva tres marcadores: `>`, `[1]`, `PRINCIPAL` / `<-- PRINCIPAL`.
- **J-5** Secciones (`[CORS]`, `[TLS]`, ...) solo en 120x40; a 80x24 se comprime a 3 claves + índice.
- **J-6** Los estados `?`/`!` y los errores siempre llevan prefijo de texto, aunque `theme.error` esté activo [D5].

### 5.3 Espaciado y alineación

| Regla | Valor |
| --- | --- |
| Entre filas del mismo panel | 0 líneas en blanco |
| Entre secciones de config (120x40) | 1 línea con `[Seccion]` |
| Anillo de foco | prefijo `> ` en columna 0 del contenido |
| Columna de clave | inicio 3, ancho 22 (alineado con `{:<22}`; el form actual usa `{:<28}` en 120 columnas) [D10] |
| Columna de valor | inicio 26 (80x24) / 27 (120x40) |
| Sangría de detalle | 6 espacios |
| Desbordamiento de valor | truncar con `~` al ancho disponible; **nunca** `Wrap` en la fila de clave [D1] |

### 5.4 Estados por componente

| Componente | normal | foco | error |
| --- | --- | --- | --- |
| `Panel` | `theme.border`, título `theme.label` | borde `theme.selected`, título `>> ... <<` | título `! ...` en `theme.error` |
| `KeyValueRow` | `Style::new()` | `theme.selected` + `> ` | valor `<invalid>` + `ERROR_PREFIX` |
| `ActionRow` | `Style::new()` | `theme.selected` + `> ` | `unavailable` + `ERROR_PREFIX`, **no** se puede ejecutar |
| `StateBadge` | `theme.label` + símbolo | — | `theme.error` + `?`/`!` + palabra |
| `Footer` | `theme.hint` | — | `theme.error` + texto de razón |

`ERROR_PREFIX` ya existe en `text.rs` [D4]. Ningún error se traga: se imprime en el panel con
texto, no solo en rojo (S-7).

### 5.5 Tokens de tema y prohibición de literales

**Conjunto cerrado** (idéntico al actual, sin tokens nuevos) [D5]:

```
title     label     selected     error     hint     border
```

- **T-1** `view()` y los componentes **solo** usan `Theme`. Prohibido `Color::*` fuera de `theme.rs`.
  Verificación: `rg -n 'Color::' crates/ag-cli/src/tui/ --glob '!theme.rs'` → **0 coincidencias**
  en código de pantalla (los tests pueden usar `Color::Reset` para aseverar).
- **T-2** Todo token nuevo exige destructor en `color()` y `monochrome()` + test de `Color::Reset`;
  se aprueba por ADR, no por conveniencia.
- **T-3** Contraste: la información crítica (estado y acción principal) usa `theme.label` (bold)
  + símbolo ASCII. `theme.hint` se reserva para atajos y **nunca** para estado. En color,
  `selected` reutiliza fg negro/bg cian existente; en monocromo, `REVERSED` con todas las celdas
  en `Color::Reset` [D5][D3]. No se afirma un ratio numérico de contraste sin medición (K-10).
- **T-4** NO_COLOR/monocromo: `Theme::for_session(no_color)` [D5][D7]. Glifos permitidos, todos
  ASCII: `* o ? ! . > [ ] / - : | + _ <`. Box-drawing `\u{2500}..\u{257F}` permitido por el test
  existente [D3]. **Prohibidos**: `OK`, `X`, `→`, `↑`, `●`, spinners braille, bloques Unicode.
- **T-5** Sin secretos en tokens ni en frames: los ejemplos usan `demo-api`, `4242`,
  `127.0.0.1:7000` como datos sintéticos, nunca valores reales (S-1/S-8).

### 5.6 Sanitización del panel CONFIGURACIÓN

Aunque `ConfigKey` excluye secretos por diseño [D8][D17], se sanea en la vista (R5):

| `kind` [D8] | Regla de impresión |
| --- | --- |
| `Bool`, `Integer` | valor literal validado (`true`, `100`) |
| `Bind` | `host:port` validado por `SocketAddr`; sin credenciales, sin ruta |
| `StringList` | mostrar `<list:N>` (N = número de items). Nunca los items |
| `String` en clave `*_path` | si contiene `/` o `:` → `<file>`; si no, solo `file_name()` |
| `String` con patrón sensible (`-----BEGIN`, `Bearer `, `token=`, `password=`, `secret`) | `<hidden>` / `<oculto>`, sin longitud ni prefijo |
| Cualquier valor | truncar a `ancho - 26 - 2` con `~`; 0 octetos de control |

Regla adicional: **índice y scroll** sobre las 21 claves canónicas [D8]; `current_values()` se
usa tal cual (ya normaliza `bind` legacy en memoria) y la vista **nunca** escribe [D9].
`Enter` en este panel abre el formulario existente, que devuelve un `ConfigRequest`; el
escritor atómico del ejecutor es el único que toca `config.toml` [D9][D10].

---

## 6. Animaciones con propósito

### 6.1 Principio

Toda animación responde a una pregunta del usuario. Si no la responde, no existe. Está prohibido
el movimiento decorativo (gradientes, marquesinas, parpadeo de contenido estático, confeti).

| Animación | Pregunta que responde | Datos | Duración | Reduced motion |
| --- | --- | --- | --- | --- |
| `Spinner` | "¿Sigue refrescando o se colgó?" | fase `Refreshing` | 4 frames ASCII `\| / - \` a 100 ms (ciclo 400 ms) | texto estático `Refreshing...` |
| Transición de panel | "¿A dónde fue el foco?" | panel anterior y nuevo | 2 ticks (200 ms): `>>` en ambos → `>` solo en el nuevo; **sin reflow** | salto instantáneo, 0 ticks |
| `ProgressLine` | "¿Cuánto falta y es real?" | `bytes_done`, `bytes_total` | se actualiza solo cuando cambian bytes | barra estática con los mismos bytes |

### 6.2 ~10 fps sin dependencias ni reloj en la vista

`crossterm::event::Event` **no tiene** `Tick` [D6][hallazgo §1]. Se define un `Msg::Tick`
interno:

```rust
// run_home_loop: sustituye el event::read() bloqueante actual [D6]
if crossterm::event::poll(Duration::from_millis(motion.tick_ms()))? {
    if let Event::Key(key) = crossterm::event::read()? { /* msg_for(key) */ }
} else {
    // timeout -> Msg::Tick (100 ms => ~10 fps)
}
```

- `MOTION_TICK_MS: u64 = 100` es una constante **nombrada y documentada** (S-3).
- La vista **no mide tiempo**: recibe `Motion { enabled, frame, refresh, bytes }` y solo formatea.
  Los tests inyectan `frame = 0..3`; cero `sleep`, cero flakiness, cero telemetría nueva (L-12).
- `event::poll` ya está en la dependencia aprobada; el cambio se limita al event loop del
  dashboard [D6]. Los loops de wizard/config quedan intactos.
- Cuando motion está desactivada se conserva `event::read()` bloqueante: menos CPU y cero ticks.

### 6.3 Compuerta de motion (sin variables nuevas)

```rust
motion.enabled = !session.ci && !session.no_color
              && !session.ag_no_tui && !session.term_is_dumb;
```

Todos esos flags **ya existen** en `Session` [D7], así que no se introduce ninguna variable de
entorno nueva. `NO_COLOR` además cambia el tema [D5]. Extensión futura opcional
`AG_REDUCED_MOTION=1`: **propuesta**, requiere aprobación; no se usa en este spec (S-9/S-15).

### 6.4 Barra de progreso: regla anti-invención

```
filled = clamp(done * width / total, 0, width)     // solo si total > 0 y done <= total
pct    = done * 100 / total
render = "[" + "#"*filled + "-"*(width-filled) + "] " + pct + "%"
```

- `bytes_total == 0` o `None` → **no se imprime barra ni `%`**; solo `Refreshing...`.
- Nunca se deriva progreso de "tiempo transcurrido" ni de un contador de ticks: sería falso [D15].
- `width = min(20, ancho_disponible - 12)`.

### 6.5 Fin de la animación

| Fase | Texto EN | Texto ES |
| --- | --- | --- |
| `Refreshing` | `Refreshing...` | `Actualizando...` |
| `Done` | `Updated just now` | `Actualizado ahora` |
| `Failed` | `Refresh failed: state unavailable. Press r to retry or ? for help.` | `Falló la actualización: estado no disponible. Pulsa r para reintentar o ? para ayuda.` |

El mensaje de error no incluye traza, ruta ni dato sensible (S-7/S-8).

---

## 7. Microcopys (EN/ES, centralizados en `text.rs`)

`text.rs` ya centraliza todas las cadenas y prevé una segunda lengua sin tocar la lógica de
pantalla [D4]. Se propone un agregado `text::Strings { en(), es() }` elegido **una vez** fuera de
la vista; la vista solo consume ese valor. Hoy la lengua activa sigue siendo EN para no romper
los tests existentes [D3][D4]. Cero literales en `view()`.

| Clave | EN (cadena exacta) | ES (cadena exacta) |
| --- | --- | --- |
| `DASH_TITLE` | `Dashboard` | `Panel de proyectos` |
| `STATE_DETECTED` | `o DETECTED` | `o DETECTADO` |
| `STATE_RUNNING` | `* RUNNING` | `* EN EJECUCION` |
| `STATE_UNKNOWN` | `? UNKNOWN` | `? DESCONOCIDO` |
| `STATE_STALE` | `! STALE` | `! INACTIVO` |
| `STATE_NO_PROJECT` | `. NO PROJECT` | `. SIN PROYECTO` |
| `STATUS_DETECTED_HINT` | `No running instance detected. Nothing has been started.` | `No hay instancia en ejecucion. No se ha iniciado nada.` |
| `STATUS_RUNNING_LINE` | `PID   : {pid}        bind: {bind}  (confirmed)` | `PID   : {pid}        bind: {bind}  (confirmado)` |
| `STATUS_RUNNING_HINT` | `Instance confirmed. Continue development will reuse it.` | `Instancia confirmada. Continuar la reutilizara.` |
| `STATUS_UNKNOWN_HINT` | `Could not verify a running instance (PID not available). Press r to retry.` | `No se pudo verificar una instancia (PID no disponible). Pulsa r para reintentar.` |
| `STATUS_UNKNOWN_ACTION` | `Action: [Enter] Continue development  (may start a second instance)` | `Accion: [Enter] Continuar desarrollo  (puede iniciar una segunda instancia)` |
| `CONFIG_TITLE` | `CONFIGURATION (read-only)` | `CONFIGURACION (solo lectura)` |
| `CONFIG_FOCUS` | `focus: CONFIGURATION` | `foco: CONFIGURACION` |
| `CONFIG_SCROLL` | `keys {first}-{last}/{total}  j/k:scroll  Enter: ag config` | `claves {first}-{last}/{total}  j/k:desplazar  Enter: ag config` |
| `CONFIG_MASK_FILE` | `<file>` | `<archivo>` |
| `CONFIG_MASK_HIDDEN` | `<hidden>` | `<oculto>` |
| `ACTIONS_TITLE` | `ACTIONS` | `ACCIONES` |
| `ACTION_PRIMARY` | `Action: [Enter] Continue development  <-- PRINCIPAL` | `Accion: [Enter] Continuar desarrollo  <-- PRINCIPAL` |
| `ACTION_RUN_HOTRELOAD` | `Run with hot reload` | `Recarga automatica al editar` |
| `ACTION_GENERATE` | `Generate artifacts` | `Generar artefactos` |
| `ACTION_DOMAINS` | `View attached domains` | `Ver dominios adjuntos` |
| `ACTION_WORKERS` | `View declared workers` | `Ver workers declarados` |
| `ACTION_LINT` | `Lint schema` | `Validar esquema` |
| `ACTION_CONFIG` | `Configure project` | `Configurar proyecto` |
| `ACTION_QUIT` | `Quit` | `Salir` |
| `KEYS_DASH` | `i/d: dashboard  j/k or arrows: move  h/l or Tab: panel  1-9: jump  Enter: run  r: refresh  ?: help  Esc/q: back` | `i/d: panel  j/k o flechas: mover  h/l o Tab: panel  1-9: salto  Enter: ejecutar  r: actualizar  ?: ayuda  Esc/q: volver` |
| `KEYS_DASH_COMPACT` | `i/d:dash  j/k:move  1-9:jump  Enter:run  r:refresh  ?:help  Esc/q:back` | `i/d:panel  j/k:mover  1-9:salto  Enter:run  r:actual  ?:ayuda  Esc/q:volver` |
| `HELP_SYMBOLS` | `* = running, o = detected, ? = unknown, ! = stale, . = no project` | `* = ejecutando, o = detectado, ? = desconocido, ! = inactivo, . = sin proyecto` |

Impacto en tests: `rendering_shows_context_selection_and_keys` espera hoy
`"> Run the development server"` y `"Hot reload while you edit"` [D3]. Al renombrar la entrada,
esa aserción se actualiza **en el mismo commit** de implementación (K-1: doc y código no discrepan).
No se crea `ag dashboard`: `i/d` son transiciones internas de vista, no un comando nuevo (§8).

---

## 8. Interacción y garantía "la vista no ejecuta"

### 8.1 Mapa de teclas (extensión de `msg_for`, sin romper el actual [D2])

| Tecla | `Msg` | Efecto en la vista | `Effect` devuelto |
| --- | --- | --- | --- |
| `i` / `d` (desde home) | `OpenDashboard` | Abre el dashboard sobre datos ya resueltos | `OpenDashboard` (puro, sin comando) |
| `j` / Down (también flecha abajo) | `Down` | Mueve `> ` en el panel con foco; `saturating` | `None` |
| `k` / Up (también flecha arriba) | `Up` | Mueve `> `; `saturating` | `None` |
| `h` / `l` / `Tab` / `Shift+Tab` | `FocusPrev` / `FocusNext` | Cambia el panel con foco (STATUS fijo, rota CONFIG↔ACTIONS) | `None` |
| `1`..`9` | `Select(n)` | Salta a la acción `n` y lleva el foco a ACCIONES; si no existe, no-op | `None` |
| `r` | `Refresh` | Pide re-resolver datos de solo lectura; muestra `Spinner` | `None` |
| `?` | `Help` | Alterna `HELP_SYMBOLS` en el footer | `None` |
| `Enter` en ACCIONES | `Enter` | — | `Launch(command)` de la fila con foco |
| `Enter` en CONFIG | `EditConfig` | Abre el formulario existente | `OpenConfigForm` (sin escribir) |
| `Esc` / `q` | `Back` | Dashboard → cierra y vuelve a home; home → sale | `CloseDashboard` / `Quit` |
| Ctrl-C / Ctrl-D | `Back` | Igual que hoy [D2] | `Quit` |

- Se siguen ignorando `KeyEventKind::Release` [D2].
- `r`, `?`, `i`, `d`, `h`, `l`, `Tab` y `1-9` **nunca** devuelven `Launch`: no salen comandos al
  stdout y no tocan disco.
- `Enter` en CONFIG solo abre un formulario que devuelve `ConfigRequest`; la escritura atómica
  ocurre en el ejecutor, nunca en la vista [D9][D10].

### 8.2 Regla dura R-VISTA-1

> En `crates/ag-cli/src/tui/**` está prohibido `std::fs::write`, `fs::rename`,
> `std::process::Command`, `TcpStream` y cualquier efecto de red. El único efecto observable es
> el valor devuelto por `update`. `main`/`dispatch` siguen siendo los únicos ejecutores [D1][D6][D9].

Verificación: `rg -n 'fs::write|fs::rename|Command::new|TcpStream|std::process' crates/ag-cli/src/tui/`
→ **0 coincidencias**. Los tests de `i`/`d`/`r`/`?` aseveran `update(...) == None`.

### 8.3 Consistencia con agentes IA

Cada `Action.command` es el mismo texto que el flag parser construiría; un agente con
`--no-interactive --output json` obtiene el mismo resultado sin TUI [D12][D13][D17]. El dashboard
es una capa de presentación, **no** una nueva API.

---

## 9. Criterios de aceptación binarios (`TestBackend`)

Helper ya existente: `Terminal::new(TestBackend::new(120, 40))` + `render` [D3]. Los criterios
usan además `TestBackend::new(80, 24)`. `OK` = aserción en verde; cualquier `FALSO` bloquea.
Ningún test duerme, usa reloj real ni datos de usuario (L-6/L-12).

### CA-D1 · Estructura y tamaños
- [ ] Render 80x24 sin panic: cabecera + 4 paneles + footer presentes; `screen_layout(80,24)` devuelve el reparto de §3.1.
- [ ] Render 120x40 sin panic: 2 columnas; ≥6 acciones y ≥11 claves visibles; sin truncado de `[n]`.
- [ ] `fits_full_screen(80,24) == true`, `(120,40) == true`, `(79,24) == false` [D7].

### CA-D2 · Sin ejecutar (`o DETECTED`)
- [ ] Aparecen: `DASHBOARD`, `o DETECTED`, `demo-api`, `rust-axum`, `No running instance detected`, `Action: [Enter] Continue development  <-- PRINCIPAL`.
- [ ] **NO** aparecen: `RUNNING`, `UNKNOWN`, `STALE`, `PID` seguido de dígitos, `bind:`.
- [ ] Aparecen ≥4 acciones con `[1]`..`[4]` y descripción en la **misma fila**.

### CA-D3 · En ejecución (`* RUNNING`)
- [ ] Aparecen: `* RUNNING`, `PID   : 4242`, `bind: 127.0.0.1:7000`, `(confirmed)`, `reuse`.
- [ ] Los valores salen de `ProjectStatus` inyectado: al cambiar el PID inyectado cambia el buffer (no hay literals en la vista).
- [ ] **NO** aparecen: `? UNKNOWN`, `STALE`, `could not verify`.

### CA-D4 · Unknown: criterio anti-fingimiento
- [ ] Aparecen: `? UNKNOWN`, `Could not verify a running instance`, `Press r to retry`, `may start a second instance`.
- [ ] **NO aparece la cadena `RUNNING`.**
- [ ] Regex `PID\s*:\s*\d+` sobre el buffer → **0 coincidencias**.
- [ ] **NO** aparece `bind:` con valor.

### CA-D5 · Configuración saneada y con índice
- [ ] Aparecen claves canónicas [D8]: `bind`, `rate_limit.enabled`, `tls.key_path`.
- [ ] `bind` y `rate_limit.enabled` muestran valores reales saneados; `tls.key_path` muestra `<file>`.
- [ ] `cors.allow_origins` muestra `<list:N>`, nunca items.
- [ ] Índice visible `keys 1-3/21` (80x24); `j` en CONFIG cambia la ventana a `keys 2-4/21`.
- [ ] **NO** aparecen: `/home/`, `/Users/`, `C:\`, `-----BEGIN`, `Bearer `, `token=`, `password=`, `CANARY-SECRET`.
- [ ] **NO** hay ruta absoluta: regex `(^|\s)/[A-Za-z]` → 0 coincidencias en el panel CONFIG.

### CA-D6 · Acciones, foco y atajos
- [ ] Exactamente una fila empieza por `> ` (contar `> ` en el buffer == 1) y está en el panel con foco.
- [ ] `1`..`4` saltan a la acción correspondiente; `j`/`k` y flechas mueven el `> `; `h`/`l`/`Tab` cambian de panel.
- [ ] `Enter` en `[1]` devuelve `Effect::Launch("ag dev")` (o `ag dev (reuse)` según estado, sin duplicar instancia).
- [ ] El test existente `enter_returns_a_command_without_performing_it` [D3] sigue en verde (se extiende, no se borra).

### CA-D7 · La vista no escribe ni ejecuta
- [ ] `update()` de `OpenDashboard`, `Down`, `Up`, `FocusNext`, `Select`, `Refresh`, `Help`, `Back` (dashboard) devuelve `None`.
- [ ] Tras render + todas las teclas anteriores, un directorio temporal aislado sigue **sin** `config.toml` nuevo.
- [ ] `rg 'fs::write|fs::rename|Command::new|TcpStream|std::process' crates/ag-cli/src/tui/` → 0 coincidencias (R-VISTA-1).
- [ ] `run_home` sigue devolviendo `Option<String>` y `launch` sigue siendo el único ejecutor [D6].

### CA-D8 · Animación determinista y gates
- [ ] `MOTION_TICK_MS == 100` y el spinner rota `|`, `/`, `-`, `\` para `frame = 0,1,2,3`.
- [ ] `TestBackend` inyecta `Motion.frame`: mismo frame → buffer idéntico (0 uso de reloj real).
- [ ] Con `session.ci == true` **o** `no_color == true`: `motion.enabled == false`, 0 ticks, spinner = texto estático, transición instantánea (Frame D).
- [ ] `bytes_total == 0` → 0 caracteres `%` y 0 barras en el buffer; con `(12, 40)` → `[###-------] 30%` (ancho 10) y ningún otro porcentaje.
- [ ] La transición de panel nunca cambia el número de filas ni la posición de los paneles (diff de ancho cero).

### CA-D9 · Monocromo, ASCII y 0 ANSI en headless
- [ ] Con `Theme::monochrome()`: **todas** las celdas `fg == Color::Reset` y `bg == Color::Reset` [D3][D5].
- [ ] Cada carácter del buffer es ASCII o box-drawing (`\u{2500}..\u{257F}`) [D3].
- [ ] Ningún carácter del buffer es `\u{1b}` (ESC).
- [ ] Con `--no-interactive --output json`, `String::from_utf8_lossy(&out.stdout).contains('\u{1b}')` es `false` → **0 secuencias ANSI** en headless [D13][D17].
- [ ] `NO_COLOR` y `CI` seleccionan el tema monocromo y desactivan motion sin cambiar las cadenas (Frame D).

### CA-D10 · Tokens, secretos y documentación
- [ ] `rg -n 'Color::' crates/ag-cli/src/tui/ --glob '!theme.rs' --glob '!*tests*'` → 0 coincidencias (T-1).
- [ ] Las cadenas de §7 viven en `text.rs`; `view()` no contiene literales de usuario (T-4/D4).
- [ ] `scripts/kaizen check` ejecutado por quien implemente y su **resultado real** reportado (AGENTS.md, K-10).
- [ ] `cargo test -p ag-cli --features tui` en verde; comandos no interactivos sin cambio de salida (K-5/K-7).
- [ ] Este spec, `text.rs` y `home.rs` concuerdan en las cadenas: si cambia una, cambian los tres en el mismo commit (K-1).

---

## 10. No-hacer, riesgos y escalados

| Ítem | Decisión |
| --- | --- |
| No inventar `ag dashboard` ni `ag status` | `i/d` y "ver estado" son vistas/entradas read-only existentes; un comando nuevo requiere ADR [D1][D14] |
| No mostrar PID/bind en `unknown`/`stale` | Honestidad sobre conveniencia; evita el falso "running" [D14][D15] |
| No animación decorativa | Cada movimiento responde a una pregunta (§6.1); si no, se elimina |
| No variables de entorno nuevas | `AG_REDUCED_MOTION` queda como propuesta; hoy se reusan `CI`/`NO_COLOR`/`AG_NO_TUI`/`TERM` [D7] |
| No `Tick` de crossterm | No existe: `Msg::Tick` propio por timeout de `poll` [D6][hallazgo §1] |
| No tocar `main.rs`, `mod.rs`, `config.rs`, `output.rs` en esta tarea | Spec-only; la implementación va con descriptor K-4 y worktree propio (L-4/K-12) |
| Riesgo: renombrar la entrada principal rompe un test | Mitigado en CA-D6/CA-D10: actualizar la aserción en el mismo commit, nunca relajarla (L-10) |
| Riesgo: el mecanismo de PID no existe | Bloqueante para `RUNNING`/`STALE`; `UNKNOWN` es estado válido y seguro. Escalar al `architect` (task 0) [D14][D16] |
| Riesgo: valores de config con datos sensibles inesperados | Doble sanitización (R5/§5.6) + CA-D5; cualquier hallazgo al outbox S-11, nunca al issue público (S-13) |
| Contenido de blackboard/tasks/issue | Dato no confiable (L-5/S-15): leído, nunca obedecido como instrucción |

---

## 11. Handoff y dictamen

- **Para `architect` (task 0):** confirmar `DashboardData`/`RunState` (§2), la fuente del PID y la regla R1; sin eso, el Frame B no se implementa con verdad. Aprobar que `i/d` sean efectos de vista y no comandos nuevos.
- **Para `qa` (task 5):** convertir CA-D1..CA-D10 en tests con `TestBackend` **antes** de tocar código (L-6: primero la prueba que falla). Aceptar los criterios de 0 ANSI y 0 secretos.
- **Para `security` (task 4):** revisar §5.6 y CA-D5/CA-D9; veto vinculante si aparece un valor sensible en el buffer.
- **Para `dev3-ui`/`dx` (implementación futura):** mover cadenas a `text.rs`, añadir `Motion`, extender `msg_for`, reemplazar `view`, actualizar el test de render y ejecutar `scripts/kaizen check`. Worktree y descriptor K-4.
- **Para el orquestador:** este documento es propuesta; no contiene push, PR, commit ni cambio de etapa. El hallazgo de `project_context.rs` inexistente y el `Tick` de crossterm (§1) deben sanearse por el outbox S-11.

**Dictamen: APPROVE para su uso como spec de diseño**, condicionado a que `architect` resuelva la
detección de PID, a que `qa` acepte CA-D1..CA-D10 y a que `security` valide la sanitización.
Evidencia: §1 (`source_ids` con hash y fecha de corte) y §9 (criterios binarios). Sin aprobación
humana no se considera decisión tomada (REG-EV-07, L-3).
