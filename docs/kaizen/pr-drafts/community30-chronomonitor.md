## Resumen

Make the chrono drift monitor honest: report a cargo deny tool/fetch error as ERROR (exit 2) instead of a false drift FAIL.

## Componente afectado

`scripts/check-chrono-edge.sh` (opt-in drift monitor for issue #185); docs de auditoria `docs/audits/chrono-edge-monitor.md`.

## Tipo de cambio
- [x] bug
- [ ] enhancement
- [ ] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados

- `docs/audits/chrono-edge-monitor.md` (secciones 3 y 8)
- `docs/audits/chrono-edge-baseline.sha256` (sin cambios)
- `docs/audits/chrono-unblock-analysis.md` (Analisis definitivo, sin cambios)
- `.kaizen/loop/outbox/chrono-monitor-cold-cache-false-fail.md` (hallazgo S-11)

## Plan de prueba

- `bash -n scripts/check-chrono-edge.sh` -> exit 0
- `bash scripts/check-chrono-edge.sh` (cache caliente real) -> RESULT: PASS, exit 0, hash.current = hash.baseline = dd4fb95d...
- Stub `cargo` en PATH, error de fetch en cache fria -> RESULT: ERROR reason=deny-tool-error-no-verdict, exit 2
- Stub, deriva real (advisories fail) -> RESULT: FAIL, exit 1 (deteccion de deriva intacta)
- Stub, limpio -> RESULT: PASS, exit 0
- Stub cache fria + `--print-baseline` -> ERROR, exit 2, sin hash (no se puede hornear una ejecucion rota)
- Argumento desconocido -> RESULT: ERROR, exit 2
- `git diff --check` -> exit 0
- `bash scripts/ag-check` -> PASS=6 (descriptors, fmt, clippy, test, masters,
  prohibited), FAIL=2 (audit, deny) por falta de red/DNS al descargar la base de
  datos de advisory (fallo del entorno, no del cambio); hallazgo S-11 en outbox.
  `bash scripts/ag-check --skip audit,deny` -> PASS=6, SKIP=2, exit 0.
- `scripts/kaizen check` -> todo en verde, exit 0

## Impacto en calidad (ratchet)

- Cobertura: igual (script de monitor, sin cambios de codigo Rust)
- Advertencias: igual
- Deuda (TODO/FIXME): igual (0 <= 0)

## Criterios de salida que avanza

- Un `cargo deny` con exit no cero y sin veredicto de politica NO se reporta como FAIL de deriva; se reporta ERROR exit 2.
- La deriva real (exit no cero CON veredicto) sigue dando FAIL exit 1.
- La ejecucion limpia sigue dando PASS exit 0 con el hash de baseline sin cambios.
- `--print-baseline` rechaza ejecuciones rotas.
- Fail-closed preservado: ERROR nunca es PASS.

## Aprendizaje (opcional)

Un monitor de deriva debe clasificar la SALIDA de la herramienta antes de hashear: un exit code no cero es ambiguo. Distinguir "sin veredicto" (error de herramienta/red) de "veredicto real" evita confundir un fallo de infraestructura con deriva de politica, sin debilitar la deteccion real.

## Cierre de issues

Refs #185 (issue sigue ABIERTO y bloqueado por aguas arriba; no se cierra aqui)
Closes: none

## Checklist
- [x] Compila (`bash -n`)
- [x] Pasa tests (verificacion de exit paths con stub + ejecucion real)
- [x] `scripts/kaizen check` en verde; `ag-check` verde salvo audit/deny (sin red)
- [x] Documentacion actualizada
- [x] Linea base no empeora
