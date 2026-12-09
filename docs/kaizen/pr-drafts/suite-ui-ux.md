# Descriptor: suite-ui-ux

## Resumen
Añadir un dashboard de proyectos a la TUI de `ag` con componentes reutilizables, animación con propósito y un contrato determinista compartido con agentes IA.

## Alcance
- `crates/ag-cli/src/tui/components.rs` (nuevo): Panel, StatusBadge, KeyValueList con scroll, ProgressBar, Spinner, HelpOverlay. Estilos solo desde `theme::Theme`.
- `crates/ag-cli/src/tui/dashboard.rs` (nuevo): 3 paneles (Estado / Configuración de solo lectura / Acciones), 11 acciones literales, snapshot saneado, `Msg::Tick` por `event::poll(100 ms)`.
- `mod.rs`, `home.rs`, `text.rs`, `theme.rs`, `config_form.rs`: navegación `i/d`, detección de motion, migración de dos `Style::new()` a tokens, textos nuevos.
- ADR-0015 y decisión DEC-001 del proyecto `suite-ui-ux`.

## Justificación de hardcoding detectado (S-3)
El hook `kaizen-security` avisó en `dashboard.rs:638,641` sobre una ruta con aspecto absoluto en el fixture de tests:
`"/home/user/secrets/CANARY-SECRET.pem"` y el bind `"127.0.0.1:8080"`.
- **No es una credencial**: es un marcador sintético (`CANARY-SECRET`) creado únicamente para verificar que el panel de configuración REDACTA rutas de clave privada y no las imprime en pantalla (hallazgo SEN-01 del dictamen de seguridad).
- Se usa solo dentro de `#[cfg(test)]`, en `snapshot_from_config`, nunca en producción ni en logs.
- No apunta a un archivo real del repositorio ni del sistema; no se abre ni se lee.
- El bind `127.0.0.1:8080` es el valor de desarrollo ya usado por el proyecto y es datos no sensibles.
No se añade ninguna supresión ni se silencia el aviso (S-10): se documenta aquí, que es lo que pide el hook.

## Documentos tocados (K-7)
`crates/ag-cli/README.md` y `docs/modules/ag-cli/README.md` (pendientes de actualizar en el seguimiento), `CHANGELOG.md`, ADR-0015 y este descriptor.

## Criterios de aceptación (resumen)
- 3 paneles y ≥4 acciones en una pantalla; 54 tests TUI congelados intactos.
- `grep 'Color::' components.rs dashboard.rs` → 0; `Style::new()` → 0.
- Animación ~10 fps desactivable por `CI`/`NO_COLOR`/`TERM=dumb`/`AG_NO_TUI`/`AG_REDUCE_MOTION`; headless sin ANSI.
- Configuración solo lectura y saneada; cada acción emite un comando literal determinista (envelope 0.2.0 donde aplica).
- `cargo fmt --all -- --check` y `cargo test -p ag-cli --features tui` en verde.
- 0 dependencias nuevas; 0 secretos; 0 gasto; sin máquina Windows.

## Pruebas ejecutadas
`cargo fmt --all -- --check` → rc=0.
`cargo test -p ag-cli --features tui` → 282 passed, 0 failed, 0 ignored (12 suites; 61 tests TUI = 54 congelados + 7 nuevos).
`git diff --check` → rc=0.
Pendiente: `scripts/kaizen check` del orquestador.

## Plan de prueba
1. `cargo fmt --all -- --check` → rc=0.
2. `cargo test -p ag-cli --features tui` → 282 passed, 0 failed, 0 ignored (61 tests TUI: 54 congelados + 7 nuevos).
3. `grep -n 'Color::' crates/ag-cli/src/tui/{components,dashboard}.rs` → 0; `grep -n 'Style::new()' home.rs config_form.rs` → 0.
4. `grep -nE 'std::fs|Command|std::env|config set' dashboard.rs` → 0.
5. `scripts/kaizen check` y `scripts/kaizen-security check` → verdes; `git diff --check` → rc=0.
6. `cargo test -p ag-cli --no-default-features` → 2 fallos preexistentes documentados en el outbox (no se silencian).

## Cierre de issues
Closes #216

## Excepciones y deuda honesta
- `cargo test -p ag-cli --no-default-features` falla en 2 tests preexistentes de `tests/json_output.rs` (`workers doctor` no existe sin `workers-runtime`; clap responde antes del envelope 0.2.0). No causado por este cambio; se reporta en el outbox, no se silencia.
- SEN-01 residual: `tui/config_form.rs` (formulario editable existente) sigue mostrando valores crudos; el dashboard nuevo sí sanea. Escalar a `security`.
- S-12: secreto detectado en una transcripción de auditoría; requiere rotación humana antes de publicar.

## Rollback
Revertir los commits que añaden `components.rs`/`dashboard.rs` y la línea `mod dashboard;`; los 54 tests y la home anterior quedan intactos. Feature `tui` desactivable en una línea. Sin migraciones ni borrado destructivo (L-7).
