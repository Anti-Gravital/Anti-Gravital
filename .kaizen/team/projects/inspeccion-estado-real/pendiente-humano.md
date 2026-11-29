# Pendiente de humano — inspeccion-estado-real

- Fecha: 2026-11-29. Autor: kaizen-equipo. Ninguna de estas acciones se ejecutó.
- Motivo común: rutas protegidas (L-4), falta de credenciales (S-2/S-12) o
  evidencia imposible en este entorno (hardware de referencia / 24 h).

| ID | Acción propuesta | Por qué no la ejecuto | Entregable para el humano |
|---|---|---|---|
| D-1 | Rotar credenciales de `docs/audits/tui-transcripts/*.json` y sanear con `kaizen-security redact` | S-12: el agente no lee ni escribe secretos; requiere gestor y firma humana (runbook `secret-leak.md`) | 34 `generic-api-key` en 17 archivos; outbox `secret-en-audit-tui-transcript.md` abierto. **BLOCK vigente** |
| D-3 | Implementar las 5 puertas ausentes de `FLUJOS.md` en `scripts/kaizen-team` y el sobre completo (`correlation_id`, `deadline`) | `scripts/kaizen*` es ruta protegida (L-4) | Faltan `plan`, `squad`, `review` (sin BLOCK), `deliver` (check verde) y `verify` (KPI/rollback); hoy solo 3 de 8 en `cmd_advance` (`:164-167`). Además `assign`/`handoff` no escriben handoffs: `now` numérico en `gsub` (outbox `kaizen-team-assign-handoff-id-numerico.md`) |
| D-4 | Unificar `AGENTS.md`/`GEMINI.md`/`CLAUDE.md` en fuente canónica + punteros; cargar `.kaizen/team/` en `opencode.json` | Archivos de instrucciones de agentes son ruta protegida (L-4) | Mismo sha256 `cbf881e9…` para AGENTS/GEMINI; `opencode.json:3-9` omite TEAM/COMUNICACION/FLUJOS/EVIDENCIA/OWNER. ADR-0022 fija precedencia sin editarlos |
| D-5 | Elegir ruta canónica de descriptores y extraer `check_descriptors` a `scripts/lib/` | `scripts/kaizen*`, `scripts/ag-check` son ruta protegida (L-4) | `docs/pr-drafts/` (CI `pr-autofill.yml:44-45`, `ag-check:25`) vs `docs/kaizen/pr-drafts/` (K-4, `kaizen:6`); `w30-push.md` byte-idéntico en ambas |
| D-6 | Extraer `EnvLoader::load_process_lenient()` en `ag-core` y sustituir 6 bloques de 17 líneas | Requiere ADR de API pública y regresión completa multi-crate; coste de test superior al valor mientras el gate de seguridad está abierto | 6 `config.rs` (`ag-auth:100`, `ag-cache:94`, `ag-observe:129`, `ag-storage:157`, `ag-realtime:133`, `ag-workers:274`); hashes `690165c7…` ×4 y `5c44d722…` ×2 |
| D-7 | Corregir gate semanal rojo y supresiones S-10 sin `#N` | `.github/workflows/` es ruta protegida (L-4) | `kaizen-security all` rc=1; `set +e` en `security-audit.yml:40` deja el job verde; `fuzz-24h.yml:100` y `kaizen-loop.yml:45` (`\|\| :` + YAML inválido) |
| D-8 | Ejecutar fuzz 24 h (#156) y benchmarks en hardware de referencia (#157) | Requiere 24 h de ejecución y hardware de referencia; no disponibles aquí | `PRE_FASE5_RELEASE_GATE.md:31,33`; no se pueden marcar `pass` sin evidencia real |

## Criterio de test aplicado en esta sesión

No se repitieron pruebas ya ejecutadas por los especialistas. Se ejecutó una
sola vez `scripts/kaizen check` tras el último cambio (obligación de AGENTS.md)
y `git diff --check`. No se re-ejecutó `cargo test`, clippy, audit ni fuzz: sus
resultados de hoy ya están en `reports/I5-gates-y-tests.md` y volver a correrlos
no aportaría información nueva (L-10 / criterio coste-valor del usuario).
