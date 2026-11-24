## Resumen
Remove the unsupported --all-features flag from the weekly cargo deny audit so the security tracking issue can close (Closes #215).

## Componente afectado
CI/CD semanal: `.github/workflows/security-audit.yml` (linea 44) y `tools/security-report.sh` (linea 67, etiqueta del cuerpo del issue). Documentacion de guardrails: `CONTRIBUTING.md` (lineas 214 y 246, EN/ES).

## Tipo de cambio
- [x] bug
- [ ] enhancement
- [ ] tech-debt
- [x] documentation
- [ ] refactor

## Documentos relacionados
- `docs/audits/issue-215-security-audit-verification.md` (verificacion QA, 2026-11-23).
- RFC-0022 seccion 4.2 (guardrail de auditoria semanal).
- `deny.toml:5` (`all-features = false`, mecanismo soportado; SIN cambios).
- `tools/test-guardrails.sh` (cobertura del reporte del issue).

## Plan de prueba
Ejecutado en el worktree `denyflag`, branch `community30/denyflag`, cargo-deny 0.20.2 / cargo 1.99.1:
- `cargo deny check --all-features` -> exit 2, `error: unexpected argument '--all-features' found` (bug reproducido).
- `cargo deny check` -> exit 0, `advisories ok, bans ok, licenses ok, sources ok`.
- `cargo deny --offline check` -> exit 0 (mismo resultado sin red).
- `cargo deny --all-features check` -> exit 0 (flag en posicion global; opcion documentada, NO aplicada).
- `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/security-audit.yml'))"` -> YAML OK (exit 0).
- `bash -n tools/security-report.sh` -> exit 0, sin salida.
- `bash tools/test-guardrails.sh` -> `OK: all guardrail script tests passed.` (exit 0), incluido `PASS: issue body includes the deny failure`.
- `git diff --check` -> exit 0, sin salida.
- `git grep -n -- 'cargo deny check --all-features' -- .github tools scripts CONTRIBUTING.md deny.toml` -> sin coincidencias (solo permanece en CHANGELOG y audits historicos).
- `bash scripts/ag-check` -> `Summary: PASS=8 FAIL=0 SKIP=0` / `ag-check: all selected checks passed.` (exit 0).
- `scripts/kaizen check` -> `ok: kaizen check: todo en verde` (exit 0).

Nota honesta: GitHub Actions no se puede ejecutar localmente. El run semanal real se valida en CI tras la fusion; el cierre efectivo del issue #215 depende de ese run verde.

## Impacto en calidad (ratchet)
- Cobertura: igual (sin cambios de codigo Rust).
- Advertencias: igual; el `warning[advisory-not-detected]` ya existia y no se silencia (S-10).
- Deuda (TODO/FIXME): igual.

## Criterios de salida que avanza
- El workflow usa `cargo deny check` sin el flag invalido; desaparece el exit 2 determinista.
- El cuerpo del issue etiqueta la salida como `cargo deny check`, coherente con el comando real.
- Integridad de la auditoria preservada: no se anaden supresiones ni se desactiva comprobacion alguna (S-10).
- `deny.toml` no cambia. Se documenta la opcion de auditar todas las features (`all-features = true` o `cargo deny --all-features check`, ambos verificados exit 0) sin aplicarla, para no alterar un comportamiento que el proyecto no pidio.

## Aprendizaje (opcional)
Un flag de CLI invalido puede disfrazarse de fallo de seguridad recurrente y mantener abierto un issue para siempre. cargo-deny 0.20.2 acepta `--all-features` como flag global (antes del subcomando) pero no despues de `check`; no se debe asumir que opciones de `cargo test`/`clippy` aplican a `cargo deny`.

## Cierre de issues
Closes #215

## Checklist
- [x] Compila (no aplica: sin codigo Rust)
- [x] Pasa tests (`bash tools/test-guardrails.sh`)
- [x] `scripts/kaizen check` en verde (`ok: kaizen check: todo en verde`)
- [x] Documentacion actualizada (CONTRIBUTING.md, CHANGELOG.md)
- [x] Linea base no empeora
