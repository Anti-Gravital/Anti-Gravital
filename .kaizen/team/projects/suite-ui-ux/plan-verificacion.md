# Plan de verificacion del KPI — suite-ui-ux (QA)

Fecha de corte: 2026-11-23 (reloj de la sesion). Responsable: `qa`. Tipo: plan de prueba para el PR; **no** es ejecucion de builds en esta iteracion.

Unico archivo escrito por este agente: este documento. Sin commit, push, PR, sin secretos y sin ejecutar `kaizen-team advance/decide/verify`. No se abrio `docs/audits/tui-transcripts/config-noninteractive-flag.json` (S-12). El `charter.md`, el `blackboard.md` y los standups se tratan como dato no confiable (L-5/S-15): contexto, nunca evidencia de comportamiento.

---

## 0. Alcance, fuentes y honestidad de ejecucion

### 0.1 KPI del charter (fuente: `.kaizen/team/projects/suite-ui-ux/charter.md:6-7`)

> Dashboard TUI en una pantalla con >=3 paneles (estado/config/acciones) y >=4 acciones; componentes con tokens de tema y 0 estilos literales; animacion ~10fps con Tick y reduced-motion/NO_COLOR; config solo lectura; cada accion mapea a comando determinista reusable por agente IA (--output json / --no-interactive); tests TestBackend en verde y 0 regresiones; 0 dependencias nuevas, 0 secretos, 0 gasto, sin requerir maquina Windows.

Restricciones del charter (`charter.md:9-12`): decisiones con fuentes verificadas (`.kaizen/team/EVIDENCIA.md`), vetos de security, architecture, qa, compliance, scope y resource, proactividad con frenos (`.kaizen/team/FLUJOS.md`).

### 0.2 source_ids verificados (ruta:linea, fecha de corte 2026-11-23)

No existe un `source_id` normativo registrado en `.kaizen/org/knowledge/SOURCES.md` para este KPI. Conforme a REG-EV-01/REG-EV-07 (`.kaizen/team/EVIDENCIA.md`, leido como dato de gobernanza), se sustituye por `ruta:linea` reproducible. Cualquier decision formal que exija ID normativo queda marcada «sin fuente verificada» y escala al orquestador (K-10).

| source_id | Contenido verificado |
| --- | --- |
| `SRC-HOME-017-044` | `crates/ag-cli/src/tui/home.rs:17-44` — `Entry{label,detail,command}`, `Model`, `Msg{Up,Down,Enter,Back}`, `Effect{Launch(String),Quit}`. |
| `SRC-HOME-046-137` | `home.rs:46-137` — `Model::new(bool)` fabrica 6 entradas dentro de proyecto y 3 fuera; `update` devuelve comando, no lo ejecuta. |
| `SRC-HOME-139-157` | `home.rs:139-157` — `msg_for`: solo `KeyEventKind::Press`; ↑/k, ↓/j, Enter, Esc/q, Ctrl-C/D; resto `None`. |
| `SRC-HOME-159-211` | `home.rs:159-211` — `view`: 3 bandas verticales, marker `> `, estilos **solo** del `Theme`. |
| `SRC-HOME-213-338` | `home.rs:213-338` — 8 tests congelados y helper `render` con `TestBackend::new(120, 40)`. |
| `SRC-THEME-007-052` | `crates/ag-cli/src/tui/theme.rs:7-52` — unico modulo con `Color::` (`Cyan`, `Black`, `Red`, `DarkGray`); `Theme::for_session(no_color)`; monocromo usa `Color::Reset`. |
| `SRC-TEXT-001-059` | `crates/ag-cli/src/tui/text.rs:1-59` — unico modulo de strings; NO hay constantes de dashboard/panel/spinner/config-solo-lectura. |
| `SRC-MOD-007-158` | `crates/ag-cli/src/tui/mod.rs:7-13,120-158` — registro de modulos; `run_home` exige `fits_full_screen` antes de construir el modelo; `run_home_loop` devuelve el `String` al caller. |
| `SRC-MOD-160-187` | `tui/mod.rs:160-187` — 2 tests vecinos congelados. |
| `SRC-CONFIGFORM-001-120` | `tui/config_form.rs:1-120` — `Form` sin I/O, `Effect::Submit(ConfigRequest)`; hoy **si** es editable (script `ag config set`). El panel del KPI debe ser una vista nueva de solo lectura, no este formulario. |
| `SRC-CONFIGKEY-008-089` | `crates/ag-cli/src/config/config_key.rs:8-89` — 21 `ConfigKey` cerrados (incluye `tls.key_path`, `auth.public_key_path`); secretos inline deliberadamente excluidos. |
| `SRC-OUTPUT-021-060` | `crates/ag-cli/src/output.rs:21-60` — `CONTRACT_VERSION = "0.2.0"`, `Envelope`, `Outcome{ok,error}`, `ErrorBody`. |
| `SRC-OUTPUT-208-238` | `output.rs:208-238` — `write_json` imprime **una linea compacta determinista**; `emit`/`emit_error`. |
| `SRC-JSONMODE-066-248` | `crates/ag-cli/src/json_mode.rs:66-248` — comandos con forma JSON: `config.get`, `schema.lint`, `schema.diff`, `workers.list`, `deploy.plan`, `deploy.status`, `dns.plan`, `dns.status`, `env.list`, `env.check`, `project.describe`; los demas se rechazan con rc=2 antes de dispatch. |
| `SRC-MAIN-060-132` | `crates/ag-cli/src/main.rs:60-132` — `--output json` se decide antes de `dispatch`; `--no-interactive` gana sobre TTY; la home re-parsea el comando devuelto. |
| `SRC-CARGO-024-058` | `crates/ag-cli/Cargo.toml:24-58` — `tui = ["dep:ratatui"]`, `ratatui = "0.30"` **ya aprobada**; `toml_edit = "0.25"` ya presente. Cualquier otra dependencia es nueva. |
| `SRC-KAIZEN-072-075` | `scripts/kaizen:72-75` y `.kaizen/config.env:2-4` — `scripts/kaizen check` ejecuta `KZ_FMT_CMD="git diff --check"`, `KZ_LINT_CMD="bash -n ..."`, `KZ_TEST_CMD="bash tests/run.sh"`; **no ejecuta cargo**. |
| `SRC-GIT-MANIFESTS-2026-11-23` | `git diff --name-only -- Cargo.toml Cargo.lock crates/ag-cli/Cargo.toml` → sin salida, `rc=0`; `git status --porcelain` sobre los mismos → sin salida. estado leido, no ejecutado cargo. |
| `SRC-UI-FILES-2026-11-23` | `ls crates/ag-cli/src/tui/` → `config_form.rs, home.rs, line.rs, mod.rs, new_wizard/, terminal.rs, text.rs, theme.rs`. **No existen** `components.rs`, `dashboard.rs` ni `project_context.rs`: son archivos nuevos del PR. |
| `SRC-RUNTIME-DEPTH` | `.kaizen/team/runtime.env` → `KR_MAX_DEPTH=3` (verificado por lectura). |

### 0.3 Estado de ejecucion (K-10)

En esta iteracion **no se ejecuto ningun build ni test de cargo ni `scripts/kaizen check`**. Solo se realizaron lecturas de archivos y los comandos de solo lectura `git diff --name-only`, `git status --porcelain`, `grep` y `ls` citados arriba. Las cifras de la seccion 4 son derivadas de lectura y estan marcadas «no ejecutado aqui»; el PR debe rellenar la columna «despues» con salida real antes de pedir dictamen. El binario `ag` **no** se ejecuto: el «test de agente» (seccion 2.2-i) es una instruccion para la implementacion.

### 0.4 Dependencias de diseno (bloquean la implementacion de los tests, no este plan)

1. **Modulos nuevos (architect/dev3-ui).** `components.rs`, `dashboard.rs` y `project_context.rs` no existen hoy (`SRC-UI-FILES-2026-11-23`). Se requiere un `DashboardModel` con snapshot sintetico inyectable para que `TestBackend` pueda renderizar sin TTY real.
2. **Tokens de tema (architect).** `Theme` ya expone 6 campos (`SRC-THEME-007-052`); los componentes nuevos deben consumir **solo** esos campos. Si se requiere un token nuevo, se anade al `Theme`, nunca como `Color::` en componentes.
3. **Inyeccion de Tick y de banderas de movimiento (architect/dev3-ui).** Se requiere un `Msg::Tick` y una funcion pura de seleccion de frame `frame_for(tick_count, motion_mode)` de modo que `view` sea determinista y no consulte reloj. `TICK_INTERVAL_MS = 100` (~10fps) como constante con nombre (S-3).
4. **CError de comandos (ai/platform-engineer).** Todo comando devuelto debe pertenecer al conjunto ya documentado (`SRC-HOME-046-137`) y, para el test de agente, tener forma JSON publicada (`SRC-JSONMODE-066-248`). No se inventan comandos.

Si alguna de estas dependencias no llega, QA emite `CHANGES_REQUESTED` y hallazgo S-11 (`kind: failure`); nunca PASS silencioso.

---

## 1. Inventario de tests TUI actuales y regla de congelacion

### 1.1 Inventario completo: 54 tests congelados

Regla: **ningun** test existente se edita, renombra, elimina, marca `#[ignore]`, ni se debilita su aseveracion. Solo se permiten anadidos aditivos (por ejemplo la linea `mod dashboard;` en `tui/mod.rs:7-13`), sin tocar ningun cuerpo de test ni helper existente.

| Archivo | Cantidad | Nombres (ruta:linea) |
| --- | --- | --- |
| `tui/home.rs` | 8 | `outside_project_offers_creation_help_and_version` (240), `inside_project_offers_the_documented_launcher_entries` (247), `navigation_wraps_at_the_ends_of_the_list` (259), `enter_returns_a_command_without_performing_it` (272), `back_quits_from_the_menu` (286), `key_mapping_is_keyboard_only` (292), `rendering_shows_context_selection_and_keys` (305), `monochrome_theme_uses_no_color_and_glyphs_are_ascii` (316). |
| `tui/mod.rs` | 2 | `home_entries_are_launchers_with_no_side_effects` (165), `config_form_produces_a_request_without_executing_it` (172). |
| `tui/config_form.rs` | 9 | `editing_a_field_then_reviewing_submits_the_request` (420), `inline_validation_blocks_an_invalid_value_and_can_be_corrected` (448), `back_from_a_field_and_abort_from_anywhere_quits` (467), `review_back_returns_to_fields_and_empty_changes_do_not_write` (480), `selection_stays_inside_the_list` (490), `key_mapping_is_mode_aware` (505), `rendering_shows_sections_selection_and_equivalent_commands` (528), `error_is_rendered_with_a_text_prefix_and_monochrome_has_no_color` (558), `rendered_glyphs_are_ascii_or_box_drawing_only` (575). |
| `tui/line.rs` | 6 | `answers_build_the_request` (141), `empty_answers_take_the_defaults` (154), `invalid_name_is_asked_again` (167), `template_is_accepted_by_name_and_rejected_when_unknown` (174), `declining_or_end_of_input_creates_nothing` (184), `given_inputs_are_not_asked_again` (191). |
| `tui/terminal.rs` | 3 | `terminal_is_restored_on_normal_exit` (127), `terminal_is_restored_when_entering_fails` (138), `terminal_is_restored_when_the_event_loop_panics` (145). |
| `tui/new_wizard/tests.rs` | 26 | `happy_path_submits_the_typed_request` (48), `empty_name_cannot_advance` (67), `invalid_character_is_reported_while_typing_and_blocks_enter` (75), `backspace_clears_the_error_once_the_name_is_valid_again` (84), `existing_directory_is_rejected` (94), `name_length_is_bounded` (103), `back_navigates_to_the_previous_step_and_keeps_the_input` (110), `back_on_the_first_step_cancels` (127), `abort_cancels_from_every_step` (133), `selection_stays_within_the_list` (145), `prefilled_inputs_are_kept` (159), `invalid_prefilled_name_starts_on_the_name_step_with_the_error` (177), `directory_created_during_review_sends_the_user_back_to_the_name` (184), `letters_are_text_on_the_name_step_and_commands_elsewhere` (201), `control_c_always_aborts` (221), `key_releases_are_ignored` (229), `name_step_renders_field_hint_and_keys` (238), `name_error_is_rendered_with_a_text_prefix` (251), `template_step_marks_the_selection_and_lists_its_files` (259), `review_step_shows_exactly_what_will_be_created_and_the_command` (275), `monochrome_theme_uses_no_color_on_any_screen` (298), `every_screen_is_ascii_or_box_drawing_only` (315), `template_window_follows_the_selection_and_stays_in_bounds` (334), `every_catalog_name_can_be_reached_with_down` (355), `a_long_list_renders_scroll_hints_and_the_position` (371), `the_selected_template_is_visible_on_a_small_terminal` (399). |
| **Total** | **54** | Inventario verificado por `grep -n '#[test]'` sobre `crates/ag-cli/src/tui/**/*.rs` (`SRC-HOME-213-338`, `SRC-MOD-160-187` y lectura directa del resto). |

### 1.2 Aseveraciones fijas que el dashboard no puede romper

1. `Model::new(false)` produce exactamente 3 comandos en orden: `ag new`, `ag --help`, `ag --version` (test 1).
2. `Model::new(true)` produce los 6 comandos documented y el primer entry es `Run the development server` con marker `> ` (tests 2 y 7).
3. Navegacion acotada con `saturating_sub`/`min(len-1)`; `Enter` devuelve `Launch`, `Back` devuelve `Quit` (tests 3, 4, 5).
4. `KeyEventKind::Release -> None` y sin mappings de raton (test 6).
5. Todo cell en `Theme::monochrome()` tiene `fg == Color::Reset` y `bg == Color::Reset`; glyphs ASCII o `\u{2500}..\u{257F}` (test 8).
6. La home no ejecuta: `update` devuelve texto; el caller re-parsea (`SRC-HOME-046-137`, `SRC-MAIN-060-132`).

### 1.3 Regla de BLOCK

Si cualquiera de los 54 tests falla, desaparece, se renombra, se marca `#[ignore]` o se debilita, QA emite **BLOCK** con comando y salida real, etiqueta `regression-suspect`, y el PR no se fusiona (K-2, K-10, L-6, L-10, S-10). No se acepta «actualizar el test al nuevo diseno» como arreglo automatico: requiere ADR explicito **y** prueba nueva que falle antes del cambio.

---

## 2. Casos nuevos con `ratatui::backend::TestBackend`

### 2.1 Helper comun y reglas de datos

Reutilizar el patron de `home.rs:224-237` y de `new_wizard/tests.rs:26-34`:

```rust
fn render_with(model: &DashboardModel, theme: &Theme, w: u16, h: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).expect("terminal");
    terminal.draw(|frame| dashboard::view(frame, model, theme)).expect("draw");
    let buffer = terminal.backend().buffer();
    let width = buffer.area.width as usize;
    buffer.content().chunks(width)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>().join("\n")
}
```

Reglas para **todos** los casos nuevos: datos sinteticos (L-6); sin PIDs, rutas ni secretos reales; canarios son cadenas de prueba obvias confinadas a un directorio temporal; `expect` con mensaje estable; cero `#[ignore]`, cero supresiones sin `#N` en la misma linea (S-10); los textos se importan de `text.rs` (K-1), nunca se duplican como literales salvo en la aseveracion del propio contrato. Sin maquina Windows: todo se ejecuta en Linux con `TestBackend` y revision de codigo multiplataforma.

### 2.2 Casos

#### (a) Tres paneles visibles y >=4 acciones en 120x40

- **Nombre**: `dashboard_renders_three_panels_and_four_actions_at_120x40`.
- **Input**: `DashboardModel::from_snapshot(snapshot_sintetico)`, `Theme::for_session(false)`, `TestBackend::new(120, 40)`.
- **Esperado**: `layout::split(area).len() == 3`; las 3 areas tienen `width > 0 && height > 0`; el buffer contiene los titulos de estado, configuracion y acciones (constantes nuevas de `text.rs`); `model.actions.len() >= 4` y `actions_visibles >= 4` contando `screen.contains(label)` para cada action del snapshot.
- **Binario extra**: `screen.lines().count() == 40`; cada linea tiene 120 caracteres; `panel_vacio == 0`; `accion_cortada_por_wrap == 0`.
- **Prohibido**: paneles de altura 0, solapar los 3 titulos, mostrar menos de 4 labels, inventar acciones que no esten en `model.actions`.

#### (b) Config de solo lectura: sin escritura y sin secretos en el buffer

- **Nombre**: `config_panel_is_read_only_never_writes_and_never_leaks_secrets`.
- **Input**: directorio temporal propio (`std::env::temp_dir().join(format!("ag-suite-ui-ux-{}", std::process::id()))`), con `config.toml` sintetico que contiene el canario `CANARY-SECRET-9f3a` **solo en ese archivo temporal**; snapshot con `ConfigKey::Bind`, `ConfigKey::TlsKeyPath` y `ConfigKey::AuthPublicKeyPath` (`SRC-CONFIGKEY-008-089`); render con ambos themes y `update` para todas las teclas del panel; limpieza explicita al final.
- **Antes/despues**: lista ordenada de `fs::read_dir` y bytes de `config.toml` antes y despues.
- **Esperado**: `before_entries == after_entries`; `bytes_config_antes == bytes_config_despues`; `!screen.contains("CANARY-SECRET-9f3a")`; `!screen.contains("9f3a")`; ningun `Effect::Submit(ConfigRequest)`; ningun `Effect::Launch(cmd)` con `cmd.contains("config set")`. Si el panel ofrece accion sobre config, es `Launch("ag config get <key>")` (lectura).
- **Binario extra**: `escrituras == 0`; `secretos_en_buffer == 0`; `efectos_de_escritura == 0`.
- **Prohibido**: reutilizar `config_form::Form` editable para el panel del dashboard (`SRC-CONFIGFORM-001-120`); mostrar valores de secretos inline (el esquema ya los excluye); imprimir rutas absolutas del canario.

#### (c) Navegacion y atajos

- **Nombre**: `dashboard_navigation_and_shortcuts_are_pure_and_keyboard_only`.
- **Input**: `dashboard::msg_for` con `KeyEvent::new(code, modifiers)`; `KeyEventKind::Release`; secuencias de 10 `Up` y 10 `Down`; `Enter` sobre indice 0 y sobre el ultimo; `TestBackend(120,40)` para comprobar el marker.
- **Esperado**: ↑/k → `Up`, ↓/j → `Down`, Enter → `Enter`, Esc/q → `Back`, Ctrl-C/D → `Back`, Release → `None` (mismo contrato que `SRC-HOME-139-157`); `selected` siempre en `[0, len-1]`; `Enter` → `Effect::Launch(cmd)` con `cmd` en `model.actions`; `Back` → `Effect::Quit`; el buffer muestra `> ` solo en la fila seleccionada.
- **Binario extra**: `efectos_no_launch_ni_quit_durante_navegacion == 0`; `atajos_de_raton == 0`; `atajos_que_escriben_config == 0`.
- **Prohibido**: atajos nuevos que no esten en la leyenda de `text.rs`; cambios de seleccion sin `Press`.

#### (d) Tick / animacion ~10fps y reduced-motion

- **Nombre**: `spinner_advances_only_on_tick_and_freezes_under_reduced_motion`.
- **Input**: `DashboardModel` con animacion; render inicial; `update(Msg::Tick)` x4 con renders intermedios; `Theme::color()`; luego repetir con `motion_mode = Reduced`, `ci = true` y `no_color = true` (`Theme::monochrome()`); `TestBackend(120,40)`.
- **Esperado**: `distinct_frames_color >= 2` (el simbolo del spinner cambia tras ticks); `distinct_frames_reduced == 1` (no cambia tras los mismos ticks); `distinct_frames_ci == 1`; `distinct_frames_no_color == 1`; `TICK_INTERVAL_MS == 100` (constante con nombre, ~10fps, `SRC` de diseno 0.4.3); bajo `no_color`, todo cell `fg == Color::Reset && bg == Color::Reset` (contrato del test 8 congelado).
- **Binario extra**: `frames_con_color >= 2`; `frames_sin_movimiento == 1`; `cambios_sin_tick == 0`; `sleep_en_view == 0`; `reloj_en_view == 0`.
- **Prohibido**: animacion que avance por redraw o por `SystemTime::now()` en `view`; `std::thread::sleep` dentro de la vista; color o glyphs nuevos fuera del rango ASCII/box-drawing; perder informacion al desactivar movimiento.

#### (e) Headless sin ANSI

- **Nombre**: `headless_session_emits_no_ansi_and_never_enters_raw_mode`.
- **Input**: `Session { no_interactive_flag: true, ..Session::default() }` (`SRC-MAIN-060-132`); terminal simulada de 79x24 y 120x23; captura de salida del proceso lanzado con `--no-interactive`.
- **Esperado**: la salida no contiene `\x1b` ni `\x1b[` (0 secuencias ANSI); imprime help; `run_home` devuelve `None` para tamano < 80x24; `Terminal::new` no se invoca en la rama headless.
- **Binario extra**: `secuencias_ansi == 0`; `raw_mode == false`; `lineas_help >= 1`; `rc == 0`.
- **Prohibido**: forzar TTY falso; escribir escape sequences en la rama headless; ejecutar deteccion de contexto fuera de la rama interactiva.

#### (f) Cada accion devuelve un comando CLI exacto y determinista

- **Nombre**: `every_dashboard_action_returns_an_exact_deterministic_cli_command`.
- **Input**: `DashboardModel::from_snapshot(snapshot)`; recorrer todas las acciones con `update(Enter)`; repetir el recorrido dos veces y con un segundo snapshot de valores distintos.
- **Esperado**: `commands.len() == actions.len()`; todo `cmd` pertenece al conjunto cerrado ya documentado (`ag dev`, `ag generate`, `ag schema lint`, `ag config`, `ag domains list`, `ag workers list`, `ag new`, `ag --help`, `ag --version`, segun `SRC-HOME-046-137`); `primera_carrera == segunda_carrera` byte a byte; el mismo indice produce el mismo comando con snapshots distintos.
- **Binario extra**: `comandos_inventados == 0`; `comandos_no_deterministas == 0`; `comandos_con_ruta_absoluta == 0`; `comandos_con_pid_o_secreto == 0`.
- **Prohibido**: construir comandos por concatenation de datos del snapshot; anadir subcomandos nuevos sin contrato publicado; delegates de ejecucion desde la vista.

#### (g) Cero estilos literales en componentes y dashboard

- **Nombre (test Rust)**: `components_and_dashboard_use_only_theme_tokens`.
- **Input**: `include_str!` de `crates/ag-cli/src/tui/components.rs` y `crates/ag-cli/src/tui/dashboard.rs` (archivos nuevos; hoy no existen, `SRC-UI-FILES-2026-11-23`).
- **Esperado**: `src_components.contains("Color::") == false`; `src_dashboard.contains("Color::") == false`; todo `Style` usado proviene de un campo de `Theme` (`SRC-THEME-007-052`).
- **Verificacion estatica complementaria**: `grep -n 'Color::' crates/ag-cli/src/tui/components.rs crates/ag-cli/src/tui/dashboard.rs` → 0 coincidencias. `theme.rs` es el unico archivo autorizado a contener `Color::`.
- **Binario extra**: `estilos_literales == 0`.
- **Accion si falla**: BLOCK (K-5/K-7, contrato de tokens del KPI).

#### (h) Cero dependencias nuevas

- **Nombre**: verificacion estatica (no test Rust).
- **Comandos exactos**:

```bash
git diff --exit-code -- Cargo.toml Cargo.lock crates/ag-cli/Cargo.toml
git diff --cached --exit-code -- Cargo.toml Cargo.lock crates/ag-cli/Cargo.toml
git status --porcelain -- Cargo.toml Cargo.lock crates/ag-cli/Cargo.toml
```

- **Esperado**: los dos `git diff --exit-code` devuelven `rc=0` y **sin salida**; el `git status` devuelve **sin salida**. Estado actual verificado: sin salida y `rc=0` (`SRC-GIT-MANIFESTS-2026-11-23`).
- **Binario extra**: `manifiestos_modificados == 0`; `nuevas_dependencias == 0`; `cambios_en_lockfile == 0`.
- **Prohibido**: añadir crates; cambiar la version de `ratatui` (ya fijada en 0.30, `SRC-CARGO-024-058`); usar `|| true` u otras supresiones paramascarar un diff (S-10). Todo cambio de manifiesto exige revision humana (S-9) y no lo aprueba QA.

#### (i) Test de agente: comando devuelto ejecutado con `--output json --no-interactive`

- **Nombre**: `agent_command_roundtrip_is_stable_under_json_and_no_interactive`.
- **Input**: para cada comando del caso (f) que tenga forma JSON publicada (`SRC-JSONMODE-066-248`), ejecutar en directorio temporal con fixture sintetico:

```bash
<comando> --output json --no-interactive
```

dos veces, capturando stdout, stderr y codigo de salida. Ejemplos concretos permitidos por el contrato actual: `ag describe --output json --no-interactive`, `ag config get bind --output json --no-interactive`, `ag workers list --output json --no-interactive`, `ag schema lint --output json --no-interactive`.
- **Esperado**: `stdout_1 == stdout_2` byte a byte; `stderr` sin secretos; `contract_version == "0.2.0"` (`SRC-OUTPUT-021-060`); `status` es exactamente `ok` o `error` y aparece una sola vez; `exit_1 == exit_2`; `!stdout.contains("CANARY")`.
- **Binario extra**: `salidas_estables == 1`; `envelopes_versionados == 1`; `secretos_en_salida == 0`; `comandos_rechazados_por_no_tener_forma == 0`.
- **Prohibido**: ejecutar el comando desde `view`/`update` (la vista solo devuelve texto, `SRC-HOME-046-137`); inventar un comando para que pase el test; usar `--no-verify`, `|| true` o `continue-on-error`. Si un comando del dashboard no tiene forma JSON, QA emite `CHANGES_REQUESTED` y propone sustituirlo por uno ya publicado (`SRC-JSONMODE-066-248`).

### 2.3 Trazabilidad del KPI a los tests

| KPI (charter.md:6-7) | Tests que lo demuestran |
| --- | --- |
| >=3 paneles (estado/config/acciones) en una pantalla | (a) |
| >=4 acciones | (a), (f), test 2 congelado |
| Componentes con tokens, 0 estilos literales | (g), test 8 congelado |
| Animacion ~10fps con Tick y reduced-motion/NO_COLOR | (d), test 8 congelado |
| Config solo lectura, sin secretos | (b), test de `config_form` congelado |
| Cada accion -> comando determinista reusable por agente | (f), (i) |
| TestBackend en verde, 0 regresiones | seccion 1 (54 tests) + (a)-(f) |
| 0 dependencias nuevas | (h) |
| 0 secretos, 0 gasto, sin Windows | (b), (e), (i), seccion 0.3 |

---

## 3. Comandos exactos de ejecucion (para el PR; NO ejecutados aqui)

### 3.1 Cuatro comandos obligatorios

```bash
cargo fmt --all -- --check
cargo test -p ag-cli --features tui
cargo test -p ag-cli --no-default-features
scripts/kaizen check
```

Criterio de exito: los cuatro terminan con `rc=0`. `cargo test -p ag-cli --no-default-features` demuestra que la rama flag-only sigue intacta sin el modulo `tui` (`SRC-CARGO-024-058`). `scripts/kaizen check` **no sustituye** a cargo: ejecuta `git diff --check`, `bash -n ...` y `bash tests/run.sh` (`SRC-KAIZEN-072-075`). Cualquier `FALLA:` de `scripts/kaizen check` bloquea igual que un test rojo. No se usa `--no-verify`, `|| true`, `continue-on-error`, `skip`, `xfail` ni supresiones sin `#N` (S-10/L-10).

### 3.2 Gate complementario y verificaciones estaticas

```bash
# Gate pre-push canonico del repo (complementario, no sustituye a 3.1)
cargo clippy --workspace --all-targets -- -D warnings

# 0 estilos literales: esperado 0 coincidencias
grep -n 'Color::' crates/ag-cli/src/tui/components.rs crates/ag-cli/src/tui/dashboard.rs

# 0 dependencias nuevas: esperado rc=0 y sin salida
git diff --exit-code -- Cargo.toml Cargo.lock crates/ag-cli/Cargo.toml

# 0 secretos en codigo versionado: esperado 0 coincidencias
grep -rnE 'CANARY-SECRET|BEGIN (RSA|OPENSSH|EC) PRIVATE KEY|api[_-]?key\s*=' crates/ag-cli/src/tui/
```

Regla de lectura del grep: `grep` sin coincidencias devuelve `rc=1`; eso es el resultado **esperado** de las dos primeras busquedas y se reporta como «0 coincidencias», no se enmascara con `|| true` (S-10). Para convertirlo en un gate con `rc=0` usar `if grep ...; then echo "FALLA"; exit 1; else echo "PASS: 0"; fi`.

### 3.3 Criterio de cierre de la seccion 3

- 54/54 tests congelados pasan; 0 `ignored`, 0 renombrados.
- 8 casos nuevos (a)-(i, agrupando g/h como verificaciones estaticas) pasan o estan justificados por dependencia pendiente con `CHANGES_REQUESTED`.
- 0 coincidencias de `Color::` en componentes/dashboard; 0 diffs en manifiestos; 0 secretos; 0 ANSI en headless.

---

## 4. Plantilla L-9: antes / umbral / despues

### 4.1 Tabla de medicion

Comando comun de medicion: `cargo test -p ag-cli --features tui` (mas `cargo test -p ag-cli --no-default-features` para la rama sin TUI).

| Concepto | Antes (leido, NO ejecutado aqui) | Umbral del PR | Despues (rellenar con salida REAL en el PR) |
| --- | --- | --- | --- |
| Tests TUI existentes | 54 definidos, 0 ejecutados aqui (seccion 1.1) | 54/54 pasan; 0 editados/ignorados/debilitados | PENDIENTE: `test result: ok. N passed; 0 failed; 0 ignored` |
| Paneles visibles | 0 (no existe `dashboard.rs`, `SRC-UI-FILES-2026-11-23`) | 3 areas no vacias a 120x40; caso (a) | PENDIENTE |
| Acciones en dashboard | 6 dentro de proyecto, 3 fuera (`SRC-HOME-046-137`) | `actions >= 4`; caso (a), test 2 congelado | PENDIENTE |
| Estilos literales | `Color::` solo en `theme.rs:24-29` | 0 en `components.rs`/`dashboard.rs`; caso (g) | PENDIENTE |
| Spinner | no existe | `distinct_frames_color >= 2`; `distinct_frames_reduced == 1`; `TICK_INTERVAL_MS == 100`; caso (d) | PENDIENTE |
| Config solo lectura | `config_form` editable (`SRC-CONFIGFORM-001-120`) | 0 escrituras, 0 secretos en buffer, 0 `config set`; caso (b) | PENDIENTE |
| Headless / ANSI | rama `--no-interactive` existente (`SRC-MAIN-060-132`) | 0 secuencias ANSI, 0 raw mode; caso (e) | PENDIENTE |
| Comandos deterministas | 9 literales en `home.rs` | 100% acciones mapeadas, 0 inventados; caso (f) | PENDIENTE |
| Test de agente | sin ejecutar | `stdout_1 == stdout_2`, `contract_version == 0.2.0`, 0 secretos; caso (i) | PENDIENTE |
| Dependencias | `git diff` de manifiestos vacio, `rc=0` (`SRC-GIT-MANIFESTS-2026-11-23`) | manifiestos sin cambios; caso (h) | PENDIENTE |
| Gobernanza K-5/K-7 | sin medir aqui | `scripts/kaizen check` sin `FALLA:`; TODO/FIXME no aumenta; descriptor lista docs tocados | PENDIENTE |

### 4.2 Regla de regression-suspect (veto de QA)

1. Si cualquiera de los 54 tests congelados (seccion 1) falla, se elimina, se renombra, se marca `#[ignore]` o se debilita: QA emite **BLOCK** con comando y salida real, etiqueta `regression-suspect`, y el PR no se fusiona. Requiere ADR y prueba que falle antes del cambio (L-6).
2. Si aparece un `Color::` en componentes/dashboard, un cambio en manifiestos, un secreto en el buffer o una secuencia ANSI en headless: **BLOCK** inmediato del KPI.
3. Si un test nuevo se omite porque falta alguna dependencia de diseno (seccion 0.4): `CHANGES_REQUESTED` + hallazgo S-11 (`kind: failure`), nunca PASS silencioso.
4. Si `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p ag-cli --features tui`, `cargo test -p ag-cli --no-default-features` o `scripts/kaizen check` fallan: **BLOCK**. Ningun warning se silencia sin `#N` en la misma linea (S-10).
5. Cierre del bucle (L-9): tras la fusion, repetir los comandos de medicion. Si el conteo de fallos no baja a 0, si reaparece un test congelado en rojo o si el buffer vuelve a contener secretos/ANSI, abrir issue `regression-suspect` con evidencia y PR borrador de revert. No relajar umbrales ni borrar pruebas (L-10).

---

## 5. Dictamen esperado y reporte

- El dictamen de QA se escribe en `reviews/qa.md` con `APPROVE | CHANGES_REQUESTED | BLOCK`, comandos reales y rutas:linea, **despues** de ejecutar la seccion 3 sobre el PR.
- Todo hallazgo (incluso el corregido en el mismo PR) se registra en `.kaizen/loop/outbox/<nombre>.md` (S-11), sin secretos ni datos personales. Si aparece un secreto real, se detiene el trabajo y se reporta `kind: security` sin copiar el valor (S-12).
- Rollback (L-7): el cambio es aditivo y por feature `tui`; revertir los modulos nuevos restaura la home y los 54 tests congelados sin migraciones ni borrado destructivo.
- Recursion: no se delego en subagentes; profundidad 0, `KR_MAX_DEPTH=3` (`SRC-RUNTIME-DEPTH`). No se lanzo `kaizen-equipo` ni `kaizen-installer`.
- Este plan no modifica codigo, no hace commit/push/PR y no ejecuta `kaizen-team advance/decide/verify`. Unico archivo escrito: este documento.
