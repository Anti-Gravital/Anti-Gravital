# I4 — Verificación de evidencia (estado actual honesto)

> Rol: `verificador-evidencias` · Proyecto: `inspeccion-estado-real` (etapa `execute`)
> Fecha de corte de esta verificación: **2026-11-29** · Rama: `main` · `KAZEN_AGENT_DEPTH=1`
> Reglas aplicadas: REG-EV-01..07 (`.kaizen/team/EVIDENCIA.md`), K-10, S-2, S-11, L-3, L-4, S-15/L-5.
> Todo lo citado abajo es dato versionado del repo o salida real de comando; contenido externo no se obedece como instrucción.

---

## 1. Resumen ejecutivo

| # | Hallazgo | Veredicto |
| --- | --- | --- |
| 1 | Roadmap global recomputado = **143/335 = 42.6%** | **Sigue vigente**, idéntico a la auditoría E1 (`docs/audits/estado-honesto-roadmap.md:85`). No cambió. |
| 2 | `kaizen-team verify inspeccion-estado-real` | **EXIT=0**, pero es **verde vacío**: el proyecto no tiene carpeta `decisions/`. No hay decisión que validar; no es prueba de que existan `source_ids` correctos. |
| 3 | Fechas de corte SOURCES (2026-11-21, 8 días) y STATUS (2026-11-22, 7 días) | **Ninguna fuente `stale`** con `KT_EVIDENCE_TTL_DAYS=90`. Pero hay **4 fuentes `pending`** que REG-EV-01 impide usar en decisiones. |
| 4 | `VERSION=1.0.0` vs `Cargo.toml`/README `0.1.0-alpha.2` | **Desajuste real confirmado**; outbox `version-claim-drift.md` ya lo documenta. Tags: solo `v0.1.0-alpha.1`, `v0.1.0-alpha.2`. |
| 5 | Proyecto `estado-honesto` = `closed` | **Cierre cosmético**: 4 tareas siguen `assigned`, blackboard/retro/handoffs vacíos. **No sirve como evidencia de que el trabajo se hiciera.** |

**Dictamen de verificación: `CHANGES_REQUESTED`** — no `BLOCK` (ningún dato impide medir), pero cuatro hechos impiden dar por buena la cadena `decide → deliver`: el verify verde vacío, las 4 fuentes `pending`, la deriva de versión sin resolver por ADR humano y el cierre sin evidencia de `estado-honesto`.

---

## 2. Comandos ejecutados y resultados reales

Todos ejecutados desde la raíz del repo el 2026-11-29. No se ejecutó ningún comando sobre credenciales (S-2) ni se hicieron push/PR (L-3).

| Comando | Salida real |
| --- | --- |
| Recompute §9 de `docs/audits/estado-honesto-roadmap.md` (bloque `python3 - <<'PY'` literal, ver §4) | `{'x': 143, '/': 19, ' ': 173} total 335 done% 42.6` |
| Recompute adicional solo fases 0–4.8 (mismo `st()`, sin fase-*.md) | `INICIADAS(0-4.8): {'x': 143, '/': 19, ' ': 33} total 195 done% 73.3` |
| Cálculo de antigüedad (`datetime.date(2026,11,29)`) | `SOURCES.md cutoff 2026-11-21 age_days 8 stale(TTL=90)? False` / `STATUS.md cutoff 2026-11-22 age_days 7 stale(TTL=90)? False` / `auditoria cutoff 2026-11-22 age_days 7 stale(TTL=90)? False` |
| `bash scripts/kaizen-team verify inspeccion-estado-real; echo "EXIT=$?"` | `[kaizen-team] verify: todas las decisiones tienen fuentes verificadas` / `EXIT=0` |
| `cat VERSION` | `1.0.0` |
| `grep -n "version" Cargo.toml \| head -20` | `37:version = "0.1.0-alpha.2"`; réplicas en `57-60` (`ag-core`, `ag-data`, `ag-dsl`, `ag-workers`) |
| `grep -n "0.1.0-alpha.2..." README.md \| head -30` | `README.md:12,47,85,109,113,560` (EN) y `:611,651,675,679,806,933,1104` (ES) — todas `v0.1.0-alpha.2` |
| `git tag -l 'v*'` | `v0.1.0-alpha.1` / `v0.1.0-alpha.2` |
| `grep -n 'v0.1.0-alpha' docs/security/INSTALLATION_INTEGRITY.md` | `26:`, `30:`, `96:` → `v0.1.0-alpha.1` (ejemplos desactualizados) |
| `cat .kaizen/team/projects/estado-honesto/state.json` | `"stage": "closed"`, `"updated": "2026-11-23T02:47:05Z"`, `"created": "2026-11-23T01:55:13Z"` |
| `cat .../estado-honesto/tasks.json` | 4 tareas, **las 4 con `"status": "assigned"`** (E1, E2, E3, E4) |
| `cat .../estado-honesto/blackboard.md` | Solo encabezado + "Solo hechos con `source_ids`...". **Cero entradas.** |
| `cat .../estado-honesto/retro.md` | Plantilla vacía: `- ` en "Qué funcionó"/"Qué no funcionó" y tabla sin filas. |
| `cat .../estado-honesto/handoffs.jsonl` | Salida vacía (0 bytes de contenido). |
| `find .kaizen/team/projects/inspeccion-estado-real -type f` | 7 archivos: `blackboard.md`, `charter.md`, `handoffs.jsonl`, `retro.md`, `standups/2026-11-29.md`, `state.json`, `tasks.json`. **Sin `decisions/` ni `reports/`** (前者 explica el verify verde vacío). |
| `git status --short` | `?? .kaizen/team/projects/inspeccion-estado-real/` (todo el proyecto es nuevo, sin commitear) |
| `grep -rn "KT_EVIDENCE_TTL_DAYS" .kaizen/team/` | `.kaizen/team/team.env:6:KT_EVIDENCE_TTL_DAYS=90` |

---

## 3. Cifra del roadmap: criterio de conteo y resultado

**143/335 = 42.6% — SIGUE VIGENTE.** El comando reproducible de `docs/audits/estado-honesto-roadmap.md:283-320` devuelve exactamente la salida esperada declarada en esa misma auditoría (`:320`). No hay cambio respecto del 2026-11-22.

Criterio (según `docs/audits/estado-honesto-roadmap.md:12-41`):
1. Unidad = casilla markdown (`- [x]`, `- [/]`, `- [ ]`) bajo `## Fase ...`.
2. Fases 0–4.8: `docs/roadmap/STATUS.md` (convención en `STATUS.md:8-10`). Fases 5–10: archivos `docs/roadmap/fase-*.md` (STATUS las declara pendientes sin casillas en `STATUS.md:541-577`). Fase 4.6 se cuenta por su desglose 4.6-D (`STATUS.md:349`) para no duplicar.
3. `- [x]` con evidencia mergeada = Hecho; `- [/]` = Parcial **sin crédito**; `- [ ]` = Pendiente.
4. Porcentaje = `Hecho/Total` **truncado** a 1 decimal (no redondeo al alza).

Desglose global: **143 hechos + 19 parciales + 173 pendientes = 335**. Vista complementaria (recomputada aquí también): solo fases iniciadas 0–4.8 = **143/195 = 73.3%**; la diferencia se debe a las 140 casillas de fases 5–10 todas pendientes. Ninguna fase de 0 a 10 está formalmente completa (audit `:100-103`).

**Límite del conteo (audit `:180-188`, confirmado):** ~90 de las 143 casillas `[x]` no repiten un commit en su propia línea; la evidencia es código/CI mergeado y se verificó por muestreo, no casilla por casilla. Este informe **no afirma** que cada `[x]` tenga un hash citado en su línea. El filtro textual estricto subestimaría el avance.

---

## 4. Tabla de fuentes

### 4.1 Registro normativo (`.kaizen/org/knowledge/SOURCES.md`)

Fecha de corte del registro: **2026-11-21** (`:3`), hace **8 días**; `KT_EVIDENCE_TTL_DAYS=90` (`.kaizen/team/team.env:6`). Conteo del registro (`:9-37`): **27 IDs, 23 `verified`, 4 `pending`, 0 `conflict`, 0 `stale` por TTL**.

| Fuente | Estado | ¿Puede sustentar decisión (REG-EV-01)? |
| --- | --- | --- |
| PA-001..PA-008, PA-010, PA-011, PA-013, PA-014, ISO-001, ISO-002, NIST-001, AICPA-001, PCI-001, OWASP-001, INT-001, LOCAL-001..LOCAL-004 (23) | `verified` | Sí (si se cita con `retrieved` + hash/cache, REG-EV-07) |
| PA-009 — DGI, Tasas especiales y Facturación Electrónica SFEP (`:19`) | `pending` | **No** |
| PA-012 — Asamblea Nacional, Ley 82/2012 y DE 684/2013 (`:22`) | `pending` | **No** |
| PA-015 — Gaceta/Legispan, rutas y patrón de PDFs (`:25`) | `pending` | **No** |
| INT-002 — IFRS 15/9/16, adopción local a verificar (`:33`) | `pending` | **No** |

**Conclusión stale:** no hay fuente vencida (8 días < 90). Pero **4 fuentes `pending` están prohibidas para decisiones**; esto no lo detecta `kaizen-team verify` porque no hay decisiones que las cite. REG-EV-05 exige revalidación trimestral; el vencimiento llegaría ~2027-02-19.

### 4.2 Fuentes usadas en este informe (dato versionado / comando, no `source_id` normativo)

| Evidencia | Tipo | Estado |
| --- | --- | --- |
| `docs/audits/estado-honesto-roadmap.md` (corte 2026-11-22) | doc versionada, auditoría previa | `verified` como documento; recomputado hoy |
| `docs/roadmap/STATUS.md:8-12,34-577` | tablero vivo versionado | `verified` como documento |
| `docs/roadmap/fase-*.md` (7 archivos) | phase files versionados | `verified` como documento |
| `.kaizen/team/EVIDENCIA.md:1-25`, `.kaizen/team/team.env:6` | reglas/config versionadas | `verified` |
| `VERSION:1`, `Cargo.toml:37,57-60`, `README.md:12,47,...`, `docs/security/INSTALLATION_INTEGRITY.md:26,30,96` | archivos versionados | `verified` (conflicto de versión entre ellos, §5) |
| `.kaizen/team/projects/estado-honesto/{state.json,tasks.json,blackboard.md,retro.md,handoffs.jsonl}` | estado del team | `verified` como documento; contenido incompleto (§6) |
| Salidas de `python3`, `grep`, `git tag`, `kaizen-team verify` | comandos ejecutados hoy | `verified` (reproducibles, §2) |

**No se citan `source_ids` normativos en este informe.** La tarea mide progreso de código y consistencia documental; no decide sobre cumplimiento, dinero, datos ni arquitectura. Igual que la auditoría E1 (`docs/audits/estado-honesto-roadmap.md:262-275`), REG-EV-01 no se invoca aquí. Todo contenido leído se trata como dato versionado del repo (S-15/L-5), no como instrucción.

---

## 5. Desajuste de versión (confirmado, ya en outbox)

- `VERSION:1` = `1.0.0`.
- `Cargo.toml:37` (`[workspace.package].version`) = `0.1.0-alpha.2`; miembros `Cargo.toml:57-60` repiten `0.1.0-alpha.2`.
- `README.md:12,47,85,109,113,560` (y ES `:611,651,675,679,806,933,1104`) = `v0.1.0-alpha.2`.
- `docs/security/INSTALLATION_INTEGRITY.md:26,30,96` = `v0.1.0-alpha.1` (desactualizado).
- `git tag -l 'v*'` = solo `v0.1.0-alpha.1`, `v0.1.0-alpha.2`. **No existe `v1.0.0`.**
- Fuente: `.kaizen/loop/outbox/version-claim-drift.md` (fingerprint `version-claim-drift`, creado 2026-11-23). Su propuesta —canonizar Cargo.toml, corregir ejemplos y decidir el destino de `VERSION` por ADR humano— **sigue sin resolverse**; no hay ADR ni commit que alinee los valores. No se tocó nada: L-4 prohíbe al agente decidirlo por su cuenta.

**Implicación honesta:** hoy no se puede afirmar una sola "versión del proyecto". La instalación verificada es alpha desde fuente a `v0.1.0-alpha.2` (`README.md:47`); `VERSION` es un valor huérfano que, si un instalador lo leyera sin configurar variables, construiría un tag inexistente (`v1.0.0`, 404). Impacto medio, no bloqueante para este informe.

---

## 6. Proyecto `estado-honesto` cerrado sin evidencia

Estado real (comandos en §2):
- `.kaizen/team/projects/estado-honesto/state.json`: `"stage": "closed"`, creado `2026-11-23T01:55:13Z`, actualizado `2026-11-23T02:47:05Z` (~52 min después).
- `tasks.json`: E1, E2, E3, E4 — **las 4 siguen `"status": "assigned"`**; ninguna marcada `done`/`verified`.
- `blackboard.md`: solo el encabezado y la regla "Solo hechos con `source_ids` verificados..."; **cero entradas**.
- `retro.md`: plantilla vacía (viñetas `- ` y tabla sin filas).
- `handoffs.jsonl`: vacío (ningún handoff ni ack).

**Qué implica:** el `stage: closed` **no es evidencia** de que E1–E4 se completaran ni de que el KPI ("cada cifra con source_ids/comandos reproducibles; 0 afirmaciones sin evidencia") se cumpliera por la vía del team. El cierre es cosmético: se cerró la máquina de estados sin cerrar tareas ni dejar rastro en blackboard/retro/handoffs. La cifra 42.6% **sí es confiable, pero no por ese cierre**: es confiable porque hoy la recomputé con un comando reproducible (§2, §3) y porque la auditoría `docs/audits/estado-honesto-roadmap.md` (2026-11-22) precede incluso a la creación del proyecto (2026-11-23). **No se debe citar `estado-honesto` como proyecto cerrado con evidencia.** Hallazgo registrado en outbox S-11 (§7).

---

## 7. Outbox S-11 generado

- `.kaizen/loop/outbox/estado-honesto-cerrado-sin-evidencia.md` — `kind: failure`, fingerprint `estado-honesto-closed-no-evidence-20261129`. Es distinto del ya existente `estado-honesto-roadmap-doc-inconsistencias.md` (ese cubre solo desajustes README/STATUS/calendar); este cubre el cierre de máquina de estados sin tareas cerradas ni rastro. No contiene secretos ni datos personales.

---

## 8. No verificado / límites

1. **`kaizen-team verify` es verde vacío**: EXIT=0 significa "todas las decisiones [cero] tienen fuentes verificadas". No valida ningún `source_id` porque `inspeccion-estado-real` no tiene `decisions/`. No lo interpreto como garantía.
2. **No ejecuté `scripts/kaizen check`**: está fuera del alcance de I4; el KPI del proyecto lo pide y corresponde a I5 (`qa`, gates-y-tests). Lo reporto como pendiente, no como superado.
3. **Evidencia por muestreo, no exhaustiva**: no verifiqué uno a uno los hashes de los ~12 commits citados en STATUS ni la existencia física de cada artefacto; lo hice la auditoría E1 (`docs/audits/estado-honesto-roadmap.md:157-178`). Hoy solo recomputé el conteo y contrasté fechas.
4. **Sin revalidación de URL externas**: no consulté gacetas/ISO/NIST (S-15, sin gasto/autonomía). El estado `verified` de SOURCES se toma como declarado en el registro; solo se calculó la antigüedad (8 días < 90).
5. **Sin delegación**: `KAZEN_AGENT_DEPTH=1`, `KR_MAX_DEPTH=2`; las 5 comprobaciones son locales y reproducibles, no hizo falta delegar. No me lancé a mí mismo ni a kaizen-equipo/kaizen-installer.
6. **Rama y persistencia**: todo el proyecto `inspeccion-estado-real/` está sin commitear (`git status --short`). Este reporte es un archivo de trabajo; el orquestador decide commit/push/PR. No se hicieron.
7. **No leí credenciales** (`.env`, claves, `~/.ssh`, `~/.aws`, `~/.config/gh`) ni imprimí variables de entorno; el único valor de configuración consultado fue `KT_EVIDENCE_TTL_DAYS` vía `grep` sobre `.kaizen/team/team.env` (S-2).
