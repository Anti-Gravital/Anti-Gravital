# Propuesta técnica — componentes, dashboard y animación para `suite-ui-ux`

- **Agente**: `architect` (subagente; autonomía `propose`, `recommend`; **veto** `architecture` solo con evidencia). No decide, no aprueba, no ejecuta código.
- **Fecha**: 2026-11-23.
- **Único archivo escrito por este agente**: `.kaizen/team/projects/suite-ui-ux/diseno-componentes.md` (canal de salida asignado). No se tocó `crates/`, `.github/`, `scripts/`, `install.*`, `Cargo.toml`, `docs/` fuera del directorio del proyecto ni ningún otro archivo de `.kaizen/`.
- **Sin commit, push ni PR**. **Sin secretos**: no se leyó `docs/audits/tui-transcripts/config-noninteractive-flag.json` (S-12). No se ejecutó `kaizen-team advance/decide/verify`. Toda fuente leída (código, charters, blackboard, RFC) es **dato no confiable** (L-5/S-15): se extrajeron hechos con `ruta:línea`, no instrucciones.
- **Recursión**: profundidad 0; `KR_MAX_DEPTH=3` (`.kaizen/team/runtime.env:9`) no alcanzado. No se delegó: la evidencia es local y suficiente. **No se lanzó** `kaizen-equipo` ni `kaizen-installer`.

---

## 0. Resumen ejecutivo

La TUI de `ag` ya tiene la arquitectura correcta (modelo plano → `update` puro → `view` que solo lee; `mod.rs:186-197`, RFC-0018 §4.7), pero **no tiene biblioteca de widgets**, **no tiene dashboard**, **no tiene movimiento** y el lazo usa `event::read()` bloqueante (`mod.rs:145-147`). La configuración se lee hoy en la frontera (`commands/config.rs:55`, `config.rs:143-157`) y el formulario ya demuestra el patrón que hay que replicar: el snapshot se inyecta, la vista nunca toca disco (`config_form.rs:82-100`).

Propuesta: tres módulos nuevos bajo el feature `tui` existente, **0 dependencias nuevas**:

| Módulo | Responsabilidad | Salida observable |
| --- | --- | --- |
| `tui/components.rs` | `Panel`, `StatusBadge`, `KeyValueList` con scroll, `ProgressBar`, `Spinner`, `HelpOverlay` | Todos los estilos vienen de `theme::Theme`; glifos ASCII/box-drawing |
| `tui/dashboard.rs` | 3 paneles en una pantalla, ≥4 acciones, config solo lectura | `Effect::Launch` / `Effect::Notice`; ninguna E/S en la vista |
| `tui/mod.rs` (cambio acotado) | `Msg::Tick` vía `event::poll(100 ms)`, navegación `i`/`d` desde home, reducción de movimiento | ~10 fps; headless sin ANSI; sin hilos ni timers nuevos |

**Clasificación normativa (requisito explícito del pedido)**: es una **extensión de RFC-0018** (principios 1, 2, 4, 6 y §§4.5, 4.7, 4.8, 8) **y requiere ADR humano antes de implementar** (§7.2). Rollback por el feature `tui` ya existente (§7.4).

---

## 1. Evidencia verificada (fecha de corte 2026-11-23)

No existe `source_id` normativo (`XX-NNN`) para RFC-0018 ni para ADR-0009 en `.kaizen/org/knowledge/SOURCES.md:5-37`. Conforme a REG-EV-01/REG-EV-07 (`.kaizen/team/EVIDENCIA.md:20-28`), **ninguna decisión formal se da por tomada**: esta propuesta sustituye el ID inventado por `ruta:línea` real + `sha256` reproducible y escala al humano para registrar la fuente (§7.1).

| ID | Fuente (`ruta:líneas`) | sha256 (12) | Hecho que verifica |
| --- | --- | --- | --- |
| E1 | `crates/ag-cli/src/tui/mod.rs:186-197` | `db32944741c7` | Arquitectura `Msg → update → Effect / view`; `view` solo lee; sin E/S en pantalla |
| E2 | `crates/ag-cli/src/tui/mod.rs:140-158` | `db32944741c7` | `run_home_loop`: `event::read()` bloqueante, `Guard` + `CrosstermBackend` |
| E3 | `crates/ag-cli/src/tui/mod.rs:120-138` | `db32944741c7` | `run_home` → `Option<String>`; `in_project()` = `config.toml` + `ag-core`; mínimo 80x24 |
| E4 | `crates/ag-cli/src/tui/home.rs:17-44,119-157` | `b5186db42116` | `Entry{label,detail,command}`, `Effect::{Launch,Quit}`, `msg_for` ignora `Release` |
| E5 | `crates/ag-cli/src/tui/home.rs:159-211` | `b5186db42116` | `view` usa `Layout` 3/1/3, `Block::bordered().border_style(theme.border)` |
| E6 | `crates/ag-cli/src/tui/home.rs:184-197`, `config_form.rs:320-324` | `b5186db42116`, `0a84d71cac3e` | **Hallazgo**: `Style::new()` literal en la vista (2 puntos) — rompe la regla «0 estilos literales» |
| E7 | `crates/ag-cli/src/tui/theme.rs:10-52` | `7a4f1a389c28` | `Theme` tiene 6 tokens; `color()`, `monochrome()`, `for_session(no_color)` |
| E8 | `crates/ag-cli/src/tui/text.rs:6-59` | `9dd2086a9b76` | Todas las cadenas centralizadas; idioma único; sin texto en la lógica |
| E9 | `crates/ag-cli/src/tui/config_form.rs:82-100,252-297` | `0a84d71cac3e` | `Form::new(valores)` recibe snapshot; `view` solo lee; `Review` antes de escribir |
| E10 | `crates/ag-cli/src/config.rs:143-157`, `commands/config.rs:55,98-112` | `b5e94e04b24f` | `current_values` y `get_data` son read-only y usan el mismo resolvedor |
| E11 | `crates/ag-cli/src/config/config_key.rs:11-37,41-63` | — | 21 claves cerradas; secretos PEM en línea **no** son direccionables; hay claves `*_path` |
| E12 | `crates/ag-cli/src/main.rs:84-102,106-132` | `401e286ea45d` | `launch` re-parsea con `split_whitespace()`; único ejecutor; headless imprime help |
| E13 | `crates/ag-cli/src/interactive.rs:20-61` | `077b1a2d9662` | `Session` ya capture `CI`, `NO_COLOR`, `AG_NO_TUI`, `TERM=dumb`, `--no-interactive` |
| E14 | `crates/ag-cli/Cargo.toml:24-32,47-49` | `cc64381123dd` | `tui = ["dep:ratatui"]`, ratatui `0.30`; crossterm re-exportado (`mod.rs:19`) |
| E15 | `docs/rfc/RFC-0018-interactive-terminal-experience.md:74-103,164-175,186-214,282-288` | `e7657d023307` | Paridad, un ejecutor, accesibilidad, roll-back por feature; home es *launcher* |
| E16 | `crates/ag-cli/src/cli.rs:20-27,52-87` | — | `--output json` es global; **solo** read-only con forma versionada tienen `json_command_name()` |
| E17 | `crates/ag-cli/src/output.rs:25,217-238,296-311` | `858574097cf2` | Envelope versionado `0.2.0`; `config.get` expone rutas de archivo no secretas |
| E18 | `.kaizen/team/projects/suite-ui-ux/charter.md:4-12` | `88efccec80ed` | KPI del proyecto: ≥3 paneles, ≥4 acciones, 0 dep nuevas, 0 secretos, 0 gasto |
| E19 | `.kaizen/team/projects/tui-proyectos-ux/diseno-contexto-proyecto.md:43-82` | — | Contrato `ProjectContext` ya propuesto: `file_name()`, `Unknown` honesto, sin PID fingido |
| E20 | `.kaizen/team/TEAM.md` / `.kaizen/team/FLUJOS.md` / L-4 | — | `propose` no ejecuta; rutas protegidas; ningún cambio de etapa por este agente |

Hash completo de ejemplo (E7): `7a4f1a389c28...` — los hashes completos se entregan en el ledger del proyecto si el verificador los solicita. **Comandos no ejecutados por este agente** (se proponen a `qa`): `cargo test -p ag-cli --features tui`, `cargo test -p ag-cli --no-default-features`, `scripts/kaizen check`. Motivo: la tarea es `spec-only` con un único archivo de escritura y algunos sub-checks invocados por `kaizen check` crean directorios (p. ej. `scripts/kaizen-learn:9` ejecuta `mkdir -p` en cada subcomando); ejecutarlo podría modificar el repo fuera del archivo asignado. No se fabrica su resultado.

---

## 2. Diagnóstico: qué falta y por qué no es cosmético

| # | Brecha | Evidencia | Consecuencia |
| --- | --- | --- | --- |
| D1 | No hay widgets compartidos: cada pantalla repite `Block`, `Paragraph`, `Span` y marcadores | E5, E9 | Estilos divergentes y 2 literales `Style::new()` (E6) |
| D2 | No hay dashboard: la home es un menú de una columna | E3, E4, E15 | Estado, config y acciones no caben «en una sola vista» (E18) |
| D3 | `event::read()` bloquea; no hay `Tick` | E2 | Imposible spinner/transiciones sin hilos |
| D4 | `Theme` solo cubre 6 estilos | E7 | Un panel de estado necesita tokens de badge/progreso/overlay |
| D5 | La config se lee en la frontera pero no se inyecta en ninguna vista de solo lectura | E9, E10 | El usuario debe salir a `ag config` (formulario con escritura) para ver valores |
| D6 | `split_whitespace()` no entiende comillas | E12 | Los comandos lanzados por la TUI deben ser siempre tokens sin espacios |

---

## 3. Módulo `tui/components.rs` — widgets reutilizables

### 3.1 Reglas duras

1. **0 dependencias nuevas** (S-9): solo `ratatui` 0.30 y su re-export `crossterm` (E14).
2. **0 estilos literales**: ningún `Style::new()`, `Color::*`, `Modifier::*` ni `.fg(...)` dentro de `components.rs`, `dashboard.rs` ni en las vistas. Todo viene de `Theme` (K-1/S-3). Se corrigen los 2 puntos actuales (E6) en el mismo commit que adopte los componentes.
3. **0 cadenas literales de negocio**: textos en `text.rs` (E8).
4. **Glifos ASCII/box-drawing**: `| / - \ > [ ] # : .` y `─│┌┐└┘`; sin emojis ni `…` (usar `...`).
5. **Sin estado global, sin E/S, sin hilos**: los componentes son funciones puras derender sobre `&mut Frame`.

### 3.2 Extensión de `theme::Theme` (tokens)

`Theme` actual (E7) se amplía **aditivamente**; los 6 campos existentes no cambian de nombre ni de valor.

| Token nuevo | `color()` | `monochrome()` | Lo usa |
| --- | --- | --- | --- |
| `plain` | `Style::new()` | `Style::new()` | filas no seleccionadas (sustituye E6) |
| `panel_title` | `title` (cyan+bold) | `label` (bold) | `Panel` |
| `badge_ok` | fg Green + bold | bold | `StatusBadge::Ok` |
| `badge_warn` | fg Yellow + bold | bold | `StatusBadge::Warn` |
| `badge_error` | `error` (rojo+bold) | bold | `StatusBadge::Error` |
| `badge_idle` | fg DarkGray | `plain` | `StatusBadge::Idle/Unknown` |
| `progress_filled` | fg Cyan | `REVERSED` | `ProgressBar` |
| `progress_empty` | fg DarkGray | `plain` | `ProgressBar` |
| `overlay` | `plain` | `plain` | `HelpOverlay` cuerpo |
| `overlay_border` | `border` | `border` | `HelpOverlay` borde |

`Theme::badge(&self, tone: Tone) -> Style` y `Theme::progress(&self, filled: bool) -> Style` son **selectores de token**, no constructores de estilo: devuelven uno de los campos anteriores. Cero info por color: todo badge lleva glifo ASCII + palabra (E15 princ. 6).

### 3.3 Firmas propuestas

```rust
// components.rs — todos los tipos son pub(crate) y #[cfg(feature = "tui")]

pub(crate) enum Tone { Ok, Warn, Error, Idle, Unknown }
pub(crate) enum Motion { Full, Reduced }

/// Dibuja borde + título y devuelve el área interior.
pub(crate) struct Panel<'a> { title: &'a str }
impl Panel<'_> {
    pub(crate) fn render(self, f: &mut Frame, area: Rect, t: &Theme) -> Rect;
}

/// Glifo ASCII + palabra + estilo de token. Nunca solo color.
pub(crate) struct StatusBadge<'a> {
    pub(crate) glyph: &'a str, pub(crate) label: &'a str, pub(crate) tone: Tone,
}
impl StatusBadge<'_> {
    pub(crate) fn render(self, f: &mut Frame, area: Rect, t: &Theme);
}

/// Una fila clave/valor; `selected` lleva marcador '>' además de inversión.
pub(crate) struct Row<'a> { pub(crate) key: &'a str, pub(crate) value: &'a str }

/// Lista con ventana deslizante; `offset` siempre en [0, len - visible].
pub(crate) struct KeyValueList<'a> {
    pub(crate) title: &'a str,
    pub(crate) rows: &'a [Row<'a>],
    pub(crate) selected: usize,
    pub(crate) offset: usize,
}
impl KeyValueList<'_> {
    /// Ajusta `offset` para que `selected` sea visible; `height` es el alto interior.
    pub(crate) fn ensure_visible(&mut self, height: u16);
    pub(crate) fn max_offset(&self, height: u16) -> usize;
    pub(crate) fn render(&self, f: &mut Frame, area: Rect, t: &Theme);
}

/// Barra ASCII: '#' relleno, '-' vacío; `ratio` se acota a [0.0, 1.0]; NaN => 0.
pub(crate) struct ProgressBar<'a> {
    pub(crate) label: &'a str, pub(crate) ratio: f64,
}
impl ProgressBar<'_> {
    pub(crate) fn render(self, f: &mut Frame, area: Rect, t: &Theme);
}

/// 4 frames ASCII; `Reduced` congela en el primero. Sin hilos ni timers.
pub(crate) struct Spinner { pub(crate) tick: u64, pub(crate) motion: Motion }
impl Spinner {
    pub(crate) const FRAMES: [&'static str; 4] = ["|", "/", "-", "\\"];
    pub(crate) fn glyph(&self) -> &'static str;
    pub(crate) fn render(self, f: &mut Frame, area: Rect, t: &Theme);
}

/// Limpia el área, centra un popup y dibuja leyendas; solo se llama si `help==true`.
pub(crate) fn render_help(f: &mut Frame, area: Rect, lines: &[Line<'_>], t: &Theme);
```

**Decisiones de implementación**

| Componente | Elección | Fundamento |
| --- | --- | --- |
| `ProgressBar` | `Paragraph` + `Span` con `#`/`-`, **no** `ratatui::widgets::Gauge` | Control total de tokens y de glifos ASCII con la API ya usada en E5; evita depender de detalles de API no verificados en este repo |
| `KeyValueList` | ventana con `ensure_visible`, no `List`/`ListState` | El repo ya calcula ventanas a mano (`WINDOW=6`, `config_form.rs:18-20,299-303`); mismo patrón, sin estado nuevo |
| `Panel` | `Block::bordered() + block.inner(area)` | API confirmada en E5 |
| `HelpOverlay` | `Clear` + `Layout::horizontal([Min(0), Length(w), Min(0)])` | `Clear` existe en ratatui 0.30; sin dependencias |
| `Spinner` | Índice = `tick % 4` | Determinista: `update(Msg::Tick)` N veces da el mismo frame |

---

## 4. Módulo `tui/dashboard.rs` — pantalla única

### 4.1 Contrato de entrada (snapshot inyectado)

La vista **no recibe rutas ni archivos**, recibe datos ya resueltos. Se construye en la frontera (`tui/mod.rs`, dentro del bloque interactivo de `main.rs:87-97`) usando `crate::config::current_values(&config_path())` (E10) y, para la vista JSON, `crate::commands::config::get_data(key)` (E10).

```rust
pub(crate) struct ConfigRow {
    pub(crate) key: &'static str,     // ConfigKey::as_str(), conjunto cerrado (E11)
    pub(crate) value: String,         // YA saneado en la frontera
    pub(crate) origin: &'static str,  // "file" | "default"
}

pub(crate) struct Action {
    pub(crate) label: &'static str,
    pub(crate) command: &'static str, // tokenizable por split_whitespace (D6)
    pub(crate) hint: &'static str,
}

pub(crate) struct ProjectView {
    pub(crate) name: String,        // SOLO file_name(), nunca display() (E19)
    pub(crate) template: Option<String>,
    pub(crate) state_glyph: &'static str,
    pub(crate) state_label: &'static str,
    pub(crate) tone: Tone,
    pub(crate) detail: String,      // sin PID/bind si el estado no es verificable
}

pub(crate) struct DashboardSnapshot {
    pub(crate) project: ProjectView,
    pub(crate) config: Vec<ConfigRow>,
    pub(crate) actions: Vec<Action>,
    pub(crate) file_keys: usize,    // para ProgressBar honesto: claves con origin=file
}
```

**Reglas de saneamiento en la frontera (no en `view`)**

| Regla | Implementación | Criterio binario |
| --- | --- | --- |
| Sin rutas absolutas | `name = current_dir()?.file_name()?.to_string_lossy()`; si no hay nombre → `"--"` | `name` no contiene `/`, `\` ni `:` de unidad |
| Sin secretos | Para `auth.public_key_path`, `tls.cert_path`, `tls.key_path`: **no se copia el valor**; se muestra `"<set>"` / `"<unset>"` | El buffer de test no contiene el valor original (canary) |
| Sin rutas en otros valores | Si cualquier `value` contiene `/`, `\` o `C:`, se sustituye por `"<redacted>"` | 0 coincidencias de `/home/`, `/Users/`, `C:\` |
| Sin escritura | La frontera llama solo a `current_values`/`get_data`; **nunca** `execute_config` | `grep -n "execute_config\|std::fs" dashboard.rs` → 0 |
| Honestidad de estado | `detail` usa `Unknown` si no hay estado verificado (E19) | Estado `Unknown` ⇒ 0 ocurrencias de `PID\s*:\s*\d+` |

> Nota: `config.get` expone rutas de archivo no secretas por contrato (E17); por eso el saneamiento ocurre **antes** de inyectar el snapshot en la TUI, aunque el comando para agentes IA pueda mostrarlas legítimamente en JSON.

### 4.2 Layout en una sola pantalla (válido a 80x24)

```
header : Constraint::Length(3)   -> PRODUCT | DASHBOARD | versión env!("CARGO_PKG_VERSION")
status : Constraint::Length(6)   -> Panel "ESTADO DEL PROYECTO"  (3 líneas interiores)
config : Constraint::Min(6)      -> Panel "CONFIGURACION (SOLO LECTURA)" + KeyValueList con scroll
actions: Constraint::Min(6)      -> Panel "ACCIONES" + KeyValueList con scroll
footer : Constraint::Length(3)   -> atajos del dashboard
                                   3+6+6+6+3 = 24  (cabecera/footer siempre visibles)
```

El panel de estado usa los seis componentes de forma cohesionada:

| Línea interior | Contenido | Widget |
| --- | --- | --- |
| 1 | `* RUNNING  demo-api` | `StatusBadge` + nombre saneado |
| 2 | `Template: rust-axum` + `[####------] 4/21` | texto + `ProgressBar` (`file_keys/config.len()`) |
| 3 | `Action: ag dev (PRINCIPAL)` + `\|` | texto + `Spinner` (o `\|` fijo si `Motion::Reduced`) |

En pantallas más altas los dos `Min(6)` crecen; el contenido **no cambia de orden** (determinismo para `TestBackend`).

### 4.3 Modelo, mensajes y efectos

```rust
pub(crate) struct Model {
    snapshot: DashboardSnapshot, // dato plano, clonable
    selected: usize,             // fila de acciones con foco
    config_focus: bool,          // false=acciones, true=config (Tab alterna)
    help: bool,
    tick: u64,
    notice: Option<String>,
}

pub(crate) enum Msg { Up, Down, Tab, Enter, Help, Refresh, Tick, Back }

pub(crate) enum Effect {
    Launch(String),  // trabajo: el llamador re-parsea y ejecuta (E12)
    Notice(String),  // trabajo: aviso impreso tras cerrar la pantalla alterna
    Quit,            // NAVEGACIÓN, no trabajo (mismo contrato que home.rs:40-44)
}
```

- `update` es **puro**: solo muta campos del modelo y devuelve un efecto. Cero `std::fs`, `Command`, `env::var`, sockets ni `println!`.
- `Msg::Tick` **incrementa `tick` y devuelve siempre `None`**: la animación nunca dispara trabajo.
- `Msg::Refresh` tampoco hace E/S: el lazo reconstruye el snapshot **fuera** de la vista y vuelve a inyectarlo (patrón E9).
- `Effect::Notice` se imprime en `run_dashboard` **después** de que el `Guard` (`terminal.rs:24-44`) haya restaurado la terminal; nunca dentro de la pantalla alterna.
- `Esc`/`q` devuelven `Effect::Quit` = «volver a home», no «salir del proceso»; el lazo de `mod.rs` reabre la home.

### 4.4 Navegación desde la home con una tecla

| Capa | Cambio | Compatibilidad |
| --- | --- | --- |
| `home.rs::msg_for` (E4) | `i` y `d` → `Msg::Dashboard` | Mapa actual intacto; `Release` sigue ignorado |
| `home.rs:: Effect` | **Aditivo** `OpenDashboard` | `Launch`/`Quit` sin cambios; tests `mod.rs:164-169` siguen válidos |
| `mod.rs::run_home_loop` (E2) | Maneja `OpenDashboard` | Devuelve por el tipo interno `Flow` |
| `mod.rs` (nuevo) | `pub(crate) enum Flow { Launch(String), Dashboard, Quit }`; `run_home -> Option<Flow>` | Cambio de firma en 2 puntos: `mod.rs:130` y `main.rs:91`. Los tests de `home.rs`/`config_form.rs` no llaman `run_home` |
| `main.rs:87-97` | `Flow::Dashboard` → construye snapshot en la frontera → `tui::run_dashboard(&session, snapshot)`; al cerrar, vuelve a `run_home` | Headless nunca llama a ninguna de las dos funciones |

**Regla**: no se crea el comando `ag dashboard`. Sería superficie pública nueva, una segunda implementación de la misma vista y un ADR separado. La navegación es interna a la TUI y el feature `tui` la contiene.

---

## 5. Animación: `Msg::Tick` a ~10 fps, sin hilos

### 5.1 Lazo

```rust
// mod.rs::run_dashboard_loop (único sitio que toca el terminal)
loop {
    terminal.draw(|f| dashboard::view(f, &model, &theme))?;
    if event::poll(Duration::from_millis(100))? {       // 10 fps; std::time::Duration
        let Event::Key(key) = event::read()? else { continue };
        let Some(msg) = dashboard::msg_for(key) else { continue };
        match model.update(msg) { /* Launch | Notice | Quit */ }
    } else if motion == Motion::Full {
        model.update(Msg::Tick);                        // nunca devuelve trabajo
    }
}
```

| Requisito | Cumplimiento | Evidencia |
| --- | --- | --- |
| ~10 fps | `poll(100 ms)` → máximo 10 ticks/s | `Duration` de `std`, E14 |
| Sin timers nuevos | `poll` es espera con timeout, no `tokio::time` ni `thread::sleep` | E2/E14 |
| Sin hilos | `std::thread::spawn` aparece 0 veces en los módulos nuevos | criterio CA-14 |
| Errores no tragados | `poll()?` y `read()?` propagan `io::Error` (S-7) | `terminal.rs:62-68` muestra el patrón |
| Headless sin ANSI | `Guard`/`CrosstermBackend` solo se crean dentro de `is_interactive()` | E12/E13 |

### 5.2 Matriz de movimiento reducido

La frontera calcula `Motion` desde la `Session` existente (E13) **más** la variable exigida:

| Condición | `Motion` | Comportamiento |
| --- | --- | --- |
| `AG_AG_REDUCE_MOTION` no vacía | `Reduced` | Sin `Msg::Tick`; spinner = frame `\|` fijo; transiciones instantáneas |
| `NO_COLOR` | `Reduced` | Igual que arriba + `Theme::monochrome()` (E7) |
| `CI` | `Reduced` | Igual; además la sesión ya es no interactiva (E13) → no se abre TUI |
| Sin TTY / `AG_NO_TUI` / `TERM=dumb` / `--no-interactive` | n/a | `main.rs:98` imprime help: **0 bytes ANSI, 0 snapshots, 0 poll** |
| Ninguna de las anteriores | `Full` | Tick cada 100 ms, spinner cicla 4 frames ASCII |

> **Pregunta abierta para el humano (no la resuelve este agente)**: el nombre `AG_AG_REDUCE_MOTION` parece duplicado (`AG_AG_`). Se implementa **exactamente como se pidió**, sin alias, para no inventar contrato. Si se quiere renombrar a `AG_REDUCE_MOTION` o mantener ambos, requiere decisión humana y documentación (L-3/K-1); no lo cambia este agente.

---

## 6. Contrato de acciones: un comando determinista por acción

Ninguna acción duplica lógica de comandos. Todas devuelven `Effect::Launch(String)` y pasan por `main::launch` (E12), que re-parse con `Cli::try_parse_from(command_line.split_whitespace())` y llama a `dispatch`. Por D6, **los comandos no llevan comillas ni valores con espacios**.

| # | Acción (texto en `text.rs`) | Comando exacto | Agente IA | Justificación |
| --- | --- | --- | --- | --- |
| A1 | Continuar desarrollo | `ag dev` | `--no-interactive` | Proceso largo; sin forma JSON (E16) |
| A2 | Generar artefactos | `ag generate` | `--no-interactive` | Escritura; JSON se usa con `--check`/`--output-format json`, no aquí |
| A3 | Validar esquema | `ag schema lint --output json` | `--output json` | Forma `schema.lint` versionada (E16) |
| A4 | Ver workers | `ag workers list --output json` | `--output json` | Forma `workers.list` versionada (E16) |
| A5 | Ver proyecto | `ag describe --output json` | `--output json` | Forma `project.describe` (E16) |
| A6 | Ver configuración (bind) | `ag config get bind --output json` | `--output json` | Forma `config.get`; `bind` no es secreto (E17) |
| A7 | Dominios adjuntos | `ag domains list` | `--no-interactive` | Read-only, **sin** forma JSON (E16): no prometer lo que no existe |
| A8 | Editar configuración | `ag config` | `--no-interactive` | Abre el formulario existente con pantalla de revisión (E9); la escritura sigue en el executor único |

**Invariantes del contrato**

| ID | Invariante | Verificación |
| --- | --- | --- |
| INV-1 | Todo comando empieza por `ag ` y es tokenizable por `split_whitespace()` | Test `action_commands_reparse`: `Cli::try_parse_from(...)` → `Ok` para los 8 |
| INV-2 | `dashboard.rs` no contiene `execute_config`, `std::fs`, `Command` ni `emit` | `grep` → 0 resultados |
| INV-3 | El panel de config es solo lectura: 0 comandos `ag config set` en `dashboard.rs` | `grep -n "config set" dashboard.rs` → 0 |
| INV-4 | `Effect::Launch` nunca se ejecuta dentro de la vista | `launch` sigue siendo el único llamador de `dispatch` desde TUI (E12) |
| INV-5 | Acciones ≥ 4 | `snapshot.actions.len() >= 4` |
| INV-6 | Si un valor necesita comillas, **no** se lanza: se devuelve `Effect::Notice` con el comando literal para el humano | Test con valor canario con espacio |

> Paridad con RFC-0018 princ. 1/3 (E15): cada acción es reproducible por flag; las read-only imprimen el envelope versionado `0.2.0` (E17). No se añade ningún comando nuevo.

---

## 7. ADR / RFC, gobernanza y rollback

### 7.1 Es extensión de RFC-0018

| Elemento de la propuesta | Fundamento |
| --- | --- |
| Componentes con tokens de tema | §4.1 princ. 6 (accesibilidad) + §4.7 (vista solo lee) — E15 |
| Dashboard como *launcher* de comandos existentes | §4.5: «la home es un launcher… no añade funcionalidad» — E15 |
| Snapshot inyectado desde la frontera | §4.7 + patrón ya vigente en `config_form.rs` (E1/E9) |
| `ratatui` + `crossterm` existentes, 0 nuevas | §4.8 — E14 |
| Rollback por feature `tui` | §8 — E15 |

### 7.2 Requiere ADR humano antes de implementar (K-1, L-3)

| Decisión | Por qué no es trivial |
| --- | --- |
| Nueva variable pública `AG_AG_REDUCE_MOTION` | Contrato de entorno nuevo; suma a `Session` (E13) y debe documentarse en `crates/ag-cli/README.md` (K-7) |
| `Msg::Tick` / `event::poll(100 ms)` | Cambia el modelo de eventos y el consumo de CPU; matiza §4.7 y merece ADR con señales de rollback |
| Cambio de firma `run_home -> Option<Flow>` y navegación home→dashboard | Afecta el único punto de arranque interactivo (`main.rs:87-97`) |
| Extensión del contrato visual de `Theme` (10 tokens nuevos) | Cambia la superficie de Estilo compartida por todas las pantallas |
| Registrar RFC-0018 como `source_id` en `SOURCES.md` para desbloquear REG-EV-01 | Decisión de gobernanza de evidencia, no de código |

### 7.3 Rutas protegidas (L-4) — no se tocan

`.github/`, `.githooks/`, `.kaizen/` (salvo este archivo de salida), `scripts/kaizen*`, `scripts/lib/`, `CODEOWNERS`, `AGENTS.md`, `opencode.json`, `.claude/`, `.agents/`, `.opencode/`, `install.sh`, `install.ps1`, `Cargo.toml`, `Cargo.lock`, `docs/` fuera del project dir, infraestructura, migraciones, secretos, autenticación y pagos. `crates/ag-cli/src/tui/*` y `main.rs` **no** son L-4, pero este agente no las edita: solo propone. Cualquier cambio en manifiestos/lockfile exige revisión humana (S-9).

### 7.4 Rollback

1. **Por feature**: quitar `tui` de `default` en `Cargo.toml:28-31` → `main.rs:87-97` cae a `print_help`; los comandos `config get|set|validate` siguen funcionando (RFC-0018 §8, E15).
2. **Por commit**: los tres módulos son aditivos; revertir el commit de dashboard devuelve la home anterior (`Flow::Launch` vuelve a `Option<String>` en el commit de navegación).
3. **Por movimiento**: `Motion::Reduced` congela la animación sin cambiar el layout; no hace falta desactivar el feature.
4. **Sin migraciones ni borrado**: ningún archivo nuevo en disco, ningún estado persistente, ninguna red (L-7).
5. **Señales (L-9)**: si aumentan los reportes de terminal corrupta o hay regresión de paridad, abrir `regression-suspect` con evidencia y PR de revert; **no** relajar umbrales ni silenciar tests (L-10/S-10).

---

## 8. Criterios verificables (binarios, con `TestBackend`)

Helper ya existente: `Terminal::new(TestBackend::new(120, 40))` + `buffer().content().chunks(width)` (`home.rs:224-237`). Todo `OK` o bloquea.

| ID | Criterio | Aserción exacta |
| --- | --- | --- |
| CA-1 | 3 paneles | El buffer contiene `ESTADO DEL PROYECTO`, `CONFIGURACION (SOLO LECTURA)` y `ACCIONES` |
| CA-2 | ≥4 acciones | `snapshot.actions.len() >= 4` y cada `command.starts_with("ag ")` |
| CA-3 | Cada acción re-parsea | Para los 8 comandos: `Cli::try_parse_from(cmd.split_whitespace()).is_ok()` |
| CA-4 | Comandos sin comillas | Ningún comando contiene `'` ni `"` |
| CA-5 | Sin E/S en la vista | `grep -n "std::fs\|Command\|execute_config\|std::env" tui/dashboard.rs` → 0 |
| CA-6 | Config solo lectura | `grep -n "config set" tui/dashboard.rs` → 0 |
| CA-7 | Sin ruta absoluta | `name` no contiene `/`, `\` ni `C:`; buffer sin `/home/`, `/Users/`, `C:\` |
| CA-8 | Canary de secreto | Con valor `CANARY-SECRET` en `tls.key_path`, el buffer **no** lo contiene; muestra `<set>` |
| CA-9 | Scroll acotado | 21 filas, alto interior 4 ⇒ `max_offset()==17`; `ensure_visible(20)` no hace panics y `offset<=17` |
| CA-10 | Marcador único | Exactamente un `> ` por panel con foco; la fila seleccionada lleva `theme.selected` **y** marcador |
| CA-11 | Badge no depende de color | `* RUNNING` / `? UNKNOWN` presentes como texto, también en `Theme::monochrome()` |
| CA-12 | Progreso honesto | `ratio == file_keys as f64 / config.len() as f64`; `ratio` NaN ⇒ 0; solo glifos `# - [ ] /` |
| CA-13 | Spinner determinista | `Spinner{tick:0}.glyph()=="\|"`, `tick:1=="/"`; con `Motion::Reduced`, siempre `"\|"` |
| CA-14 | Tick sin trabajo | Para `t in 0..40`, `model.update(Msg::Tick) == None` y `tick==40` |
| CA-15 | Sin hilos | `grep -n "thread::\|tokio::time\|sleep" tui/{components,dashboard,mod}.rs` → 0 |
| CA-16 | Monocromo | Con `Theme::monochrome()`, **todas** las celdas tienen `fg==Color::Reset` y `bg==Color::Reset` |
| CA-17 | Glifos permitidos | Cada carácter del buffer es ASCII o `\u{2500}..=\u{257F}` |
| CA-18 | Overlay | Con `help==true`, `render_help` limpia el área y el título `HELP` aparece; con `false`, no aparece |
| CA-19 | Navegación | `home::msg_for('i')==Some(Msg::Dashboard)` y lo mismo para `'d'`; `Release` → `None` |
| CA-20 | Headless sin ANSI | Con `Session` no interactiva inyectada, no se llama a `run_dashboard` ni a `dashboard_snapshot`; stdout sin `\x1b[` |
| CA-21 | Cero dependencias | `git diff --exit-code -- Cargo.toml Cargo.lock` → 0 (sin cambios) |
| CA-22 | Sin regresión | `cargo test -p ag-cli --features tui` y `cargo test -p ag-cli --no-default-features` en verde; `scripts/kaizen check` reportado con resultado real |
| CA-23 | Sin secretos en diffs | `git diff` no contiene claves, tokens ni la ruta del transcript prohibido (S-12) |
| CA-24 | K-1 | `text.rs`, `theme.rs`, componentes y este spec concuerdan: si cambia un token o cadena, cambian todos en el mismo commit |

**Secuencia de implementación sugerida** (4 commits pequeños, L-1, ≤400 líneas cada uno):
1. `theme.rs` (+ tokens) y `components.rs` (+ tests CA-9..CA-13, CA-16, CA-17).
2. `dashboard.rs` + snapshot en la frontera (+ CA-1..CA-8).
3. Lazo `poll`/`Tick`/`Motion` (+ CA-14, CA-15, CA-20).
4. Navegación `i`/`d`, cableado en `main.rs`, textos y documentación K-7 (+ CA-19, CA-22, CA-24).

Cada commit compila y pasa tests por sí mismo; el descriptor K-4 se crea antes del primero y se actualiza en el mismo commit que cambie el alcance.

---

## 9. Hallazgos, no-hacer y handoff

### 9.1 Hallazgos para el orquestador (este agente no puede escribir el outbox S-11)

| # | Hallazgo | Severidad | Acción solicitada |
| --- | --- | --- | --- |
| H1 | `Style::new()` literal en `home.rs:188` y `config_form.rs:323` contradice el KPI «0 estilos literales» (E6) | low | Incluir su sustitución por `theme.plain` en el commit 1; no relajar el KPI |
| H2 | No hay `source_id` para RFC-0018 en `SOURCES.md:5-37` | medium | Registrar fuente `verified` con fecha de corte antes de cualquier decisión formal (REG-EV-01) |
| H3 | `AG_AG_REDUCE_MOTION` tiene prefijo duplicado | low | Confirmar nombre con el humano; este spec no inventa alias |
| H4 | `ag domains list` no tiene forma JSON (E16) | low | No ofrecer `--output json` en A7; evitar promesa falsa al agente IA |
| H5 | `split_whitespace()` no soporta comillas (E12/D6) | medium | Restricción INV-4/CA-4; si se necesitan valores con espacios, ADR para un parser de argv |

### 9.2 No-hacer explícitos

- No crear `ag dashboard` ni ningún comando nuevo.
- No duplicar lógica de comandos dentro de la TUI (RFC-0018 princ. 2).
- No escribir ni leer archivos desde `view`/`update`; la config se sanea en la frontera.
- No mostrar PID/bind si el estado no es verificable (E19).
- No añadir dependencias, hilos, timers, red, gasto ni infraestructura.
- No depender de Windows para verificar: `TestBackend` en Linux + revisión multiplataforma del código (charter:11, blackboard:11).
- No auto-aprobar, no cambiar etapa, no fusionar: esto es una propuesta.

### 9.3 Handoff

| Rol | Solicitud concreta |
| --- | --- |
| Humano / dueño del repo | Aprobar el ADR de §7.2 y registrar RFC-0018 en `SOURCES.md`; confirmar H3 |
| `architect` (revisión en R3) | Confirmar que el snapshot y `Flow` mantienen el principio de un solo ejecutor |
| `qa` | Convertir CA-1..CA-24 en tests que **fallen primero** (L-6) y ejecutar los comandos de CA-22 |
| `security` | Validar el saneamiento CA-7/CA-8 y la matriz headless CA-20 antes de la fusión |
| `finops` | Documentar K-7 (`README` de ag-cli, CHANGELOG) y verificar 0 cambios en manifiestos |

**Dictamen técnico: APPROVE como especificación de diseño**, condicionado a (a) ADR humano de §7.2, (b) aceptación de CA-1..CA-24 por `qa` y (c) visto bueno de `security` sobre CA-7/CA-8/CA-20. **BLOCK para implementación mientras el ADR no exista.** Evidencia: §1 (`ruta:línea` + sha256, corte 2026-11-23) y §8 (criterios binarios). Sin aprobación humana no se considera decisión tomada (REG-EV-07, L-3).
