# I5 — Gates y tests: estado real (rol qa)

- **Fecha:** 2026-11-29
- **Repositorio:** `/home/angel-nereira/Github-local-angelnereira/Anti-Gravital-org`
- **HEAD:** `31cd502bd48c1ab435ecb4b9f4eb25acb257ef07` (`31cd502 chore(team): advance suite-ui-ux to decide after verification`), rama `main`, `origin/main [ahead 20]`.
- **Toolchain:** `cargo 1.99.1 (5f94df478 2026-08-27)`, `rustc 1.99.1 (58cf8f9c3 2026-10-13)`.
- **Condición:** ningún comando se modificó, relajó ni silenció para que pase. Salida real transcrita (se recortaron listas largas de tests, se conservaron los totales y las líneas de fallo). Ningún comando agotó su `timeout`.

## Tabla: comando → rc → resultado → interpretación

| # | Comando (timeout aplicado) | rc | Salida relevante real | Interpretación |
| --- | --- | --- | --- | --- |
| 1 | `timeout 120 scripts/kaizen check` | **0** | `ok: descriptores validados` / `ok: politicas de contenido` / `ok: formato` / `ok: lint` / `ok: tests` / `ok: deuda 0 <= 0` / `ok: kaizen check: todo en verde` | **Verde.** La rama por defecto ejecuta también `check_security`, `check_swarm`, `check_org`, `check_team`, `check_eval`, `check_learn`, `check_gov` (`scripts/kaizen:106`); esas funciones solo imprimen en fallo, así que su silencio + rc=0 significa que pasaron. `formato`=`git diff --check`, `lint`=`KZ_LINT_CMD`, `tests`=`KZ_TEST_CMD=bash tests/run.sh` (`scripts/kaizen:73-75`, `.kaizen/config.env`). |
| 2 | `timeout 120 scripts/kaizen-security check` | **0** | `INF 0 commits scanned.` / `INF scanned ~0 bytes (0) in 90.7ms` / `INF no leaks found` / `kaizen-security: ok` | **Verde con alcance limitado:** sin argumentos usa `--cached` (`scripts/kaizen-security:94-97`), es decir el índice stageado, que está vacío. No es evidencia de historial completo; el escaneo de rango `origin/main HEAD` ocurre dentro del punto 1 (`scripts/kaizen:81`). |
| 3 | `git diff --check` | **0** | (salida vacía) | **Verde.** Sin errores de whitespace en el diff no stageado. |
| 4 | `git status --short --branch` | **0** | `## main...origin/main [ahead 20]` / `?? .kaizen/team/projects/inspeccion-estado-real/` | Sin archivos tracked modificados. El único contenido nuevo es el directorio del proyecto (untracked, sin commitear). Se repitió al final: idéntico. |
| 5 | `bash -n scripts/kaizen scripts/kaizen-security scripts/kaizen-loop scripts/kaizen-swarm scripts/bootstrap scripts/lib/swarm-common.sh tests/run.sh .githooks/commit-msg .githooks/pre-commit .githooks/pre-push && python3 -m py_compile scripts/kaizen-insights.py` | **0** | (salida vacía) | **Verde.** Sintaxis válida de los 9 scripts del config (`KZ_LINT_CMD`) y del módulo Python. Es literalmente el `lint` del punto 1. |
| 6 | `timeout 120 bash tests/run.sh` | **0** | `ok` ×29 (archivos canónicos, sintaxis, `ag-check --list` 8 compuertas, honestidad de fallos/SKIP) / `29 pruebas pasadas, 0 falladas` | **Verde.** Selftest del framework; no invoque cargo. Es literalmente el `tests` del punto 1. |
| 7 | `timeout 420 cargo test -p ag-cli --features tui` | **0** | unittests `184 passed`; integración: `alpha_prototype 4`, `deploy_cli 8`, `describe_cli 9`, `dns_loop 7`, `env_cli 11`, `generate_check 9`, `json_output 21`, `json_output_config 9`, `layered 3`, `non_interactive 11`, `wave4_regression 6`. **Total 282 passed; 0 failed; 0 ignored.** | **Verde.** Coincide con el journal `2026-11-24-suite-ui-ux.md` (`282 passed`). |
| 8 | `timeout 420 cargo test -p ag-cli --no-default-features` | **101** | unittests `121 passed`; `json_output.rs`: `19 passed; 2 failed`; `error: test failed, to rerun pass '-p ag-cli --test json_output'`. Fallos: `read_commands_without_a_shape_are_refused` y `read_commands_without_a_shape_are_refused_deploy`, ambos en `crates/ag-cli/tests/json_output_support/mod.rs:85` con `assertion left == right failed: snapshot mismatch for unsupported_command`, `left: ""`, `right: {"contract_version":"0.2.0",...}`. | **ROJO — fallo preexistente confirmado.** Cargo abortó tras el primer binario fallido; los binarios posteriores NO se ejecutaron en esta invocación. Detalle en la sección siguiente. |
| 9 | `timeout 180 cargo test -p ag-cli --no-default-features --test json_output_config --test layered --test non_interactive --test wave4_regression` | **0** | `json_output_config 9 passed`, `layered 3 passed`, `non_interactive 11 passed`, `wave4_regression 6 passed` → 29 passed, 0 failed | **Verde.** Cubre los 4 binarios que cargo omitió en el punto 8; confirma que el único fallo de la variante mínima es `json_output.rs`. |
| 10 | `timeout 480 cargo test --workspace --all-features` | **0** | 39 líneas `test result: ok`; **0 líneas `FAILED`, 0 errores**; doctests incluidos (algunos `ignored` preexistentes, p. ej. `ag-observe` 1 ignored) | **Verde.** Reverifica hoy la evidencia de la fila `Tests` de la puerta. |
| 11 | `timeout 480 cargo test --workspace` | **0** | 89 líneas `test result: ok`; **0 líneas `FAILED`, 0 errores** | **Verde.** Reverifica hoy la segunda mitad de la evidencia de la fila `Tests`. |

## Los 2 fallos preexistentes: ¿siguen presentes? — SÍ

- Journal `docs/kaizen/journal/2026-11-24-suite-ui-ux.md:7`: `cargo test -p ag-cli --no-default-features` → `209 passed, 2 failed` en `tests/json_output.rs` (“workers doctor no existe sin workers-runtime”).
- Outbox `no-default-features-json-tests.md` (2026-11-23) ya los documenta con fingerprint `no-default-features-json-workers-doctor`.
- Hoy (2026-11-29, HEAD `31cd502`) los mismos dos tests fallan con la misma causa de fondo: sin `workers-runtime` no se registra `workers doctor`, clap responde antes del dispatch y la salida del comando queda vacía (`left: ""`) en lugar del envelope `0.2.0` esperado. No son causados por el dashboard/TUI: ese código ni se compila sin la feature `tui`.
- Conteo honesto: en la invocación del punto 8, cargo se detiene en `json_output.rs` (188 passed acumulados + 2 failed). Al ejecutar aparte los 4 binarios restantes (punto 9, +29 passed), el total observado es **217 passed / 2 failed**. El `209 passed` del journal es un snapshot de otra fecha/composición; no se afirma ni se reescribe ese número. El hecho estable es **idéntico: los mismos 2 tests fallan**.
- Se registró la reconfirmación en `.kaizen/loop/outbox/i5-no-default-features-aun-presentes-2026-11-29.md` (mismo fingerprint, para deduplicación; no es un hallazgo nuevo).

## Gates verdes / ámbar / rojos frente a `docs/audits/PRE_FASE5_RELEASE_GATE.md`

Leyenda: [verde] verificado hoy con comando ejecutado · [ambar] documento dice `pass` pero NO re-ejecutado en esta tarea · [rojo] `pending` documentado (bloquea Phase 5) · [aviso] hallazgo abierto fuera de la configuración de la fila.

| Fila de la puerta | Estado documentado | Verificación de esta tarea | Clasificación |
| --- | --- | --- | --- |
| Build | pass (2026-05-29) | Sin `cargo build` dedicado; los puntos 7-11 compilaron los targets de test (evidencia indirecta) | [ambar] |
| Tests | pass (2026-11-21) | Puntos 10 y 11: ambos rc=0, 0 fallos | [verde] |
| Clippy | pass (2026-05-29) | No ejecutado | [ambar] |
| Docs | pass (2026-05-29) | No ejecutado | [ambar] |
| Audit | pass (2026-11-22) | No ejecutado | [ambar] |
| Deny | pass (2026-11-22) | No ejecutado | [ambar] |
| Fuzz smoke | pass (2026-05-29) | No ejecutado | [ambar] |
| Fuzz 24h | pending (#156) | No ejecutado; sigue pending | [rojo] bloquea Phase 5 |
| Coverage | pass (2026-05-30) | No ejecutado (`KZ_COVERAGE_CMD` está vacío) | [ambar] |
| Benchmarks | pending (#157) | No ejecutado; sigue pending | [rojo] bloquea Phase 5 |
| Examples | pass (2026-05-29) | No ejecutado | [ambar] |
| Security | pass (2026-05-29) | Punto 2 rc=0, pero cubre el índice stageado vacío, no los 10 crates del Stage 8 | [ambar] |
| API/DX | pass (2026-05-29) | No ejecutado | [ambar] |
| Docs honesty | pass (2026-06-11) | No ejecutado | [ambar] |
| Open debt | pending | No ejecutado; sigue pending | [rojo] bloquea Phase 5 |
| (fuera de tabla) variante mínima del CLI | — | Punto 8: 2 fallos preexistentes en `json_output.rs` | [aviso] documentado, no silenciado |

**Conclusión de gate:** las compuertas locales exigidas por el framework y la fila `Tests` están verdes hoy. La puerta de Phase 5 **sigue abierta** por `Fuzz 24h`, `Benchmarks` y `Open debt` (pendientes documentados). No se movió ninguna fila ni se cerró ningún issue.

## No ejecutado / límites

- **No ejecutados:** `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features`, `cargo audit`, `cargo deny check`, targets de fuzz, `cargo tarpaulin`, benchmarks, ejemplos y verificación de documentación. No se afirma que estén verdes hoy: solo se reporta su estado documentado.
- El `kaizen-security check` standalone (punto 2) escaneó **0 commits / ~0 bytes**; no cubre historial. `scripts/kaizen check` (punto 1) sí invoca el rango `origin/main HEAD`.
- Los totales de los puntos 7-11 son los que imprintió cargo; las listas individuales de tests se recortaron para el reporte, sin alterar totales ni líneas de fallo.
- Los `timeout` usados fueron 120/180/420/480 s; **ninguno se agotó ni fue cancelado**.
- Sin push, sin PR, sin gasto, sin `--no-verify`, sin supresiones S-10 y sin edición de rutas protegidas. Solo se escribieron este reporte y el outbox de la reconfirmación.
- No se leyó `.env`, claves, `~/.ssh`, `~/.aws`, `~/.config/gh` ni se imprimieron variables de entorno (S-2). `.kaizen/config.env` se consultó únicamente como configuración versionada del framework (`KZ_LINT_CMD`/`KZ_TEST_CMD`), sin secretos.

## Veredicto QA

**APPROVE (sin veto funcional) para el alcance I5.** Hay evidencia real y reproducible para todas las compuertas requeridas; el único fallo observado es preexistente, ya documentado y ajeno a las configuraciones que sustentan la fila `Tests`. Se mantiene abierto el hallazgo por S-11 y se respeta el estado `pending` de la puerta de Phase 5.
