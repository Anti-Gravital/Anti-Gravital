# Consolidado I7 — Estado actual, honesto y fiel a la implementación

- **Fecha:** 2026-11-29 · **Rama:** `main` [`origin/main: ahead 20`] · **HEAD:** `31cd502bd48c1ab435ecb4b9f4eb25acb257ef07`
- **Proyecto:** `inspeccion-estado-real` · **Etapa real:** `execute` (`state.json`), entregable preparado para `review`.
- **Autor:** `facilitador-equipo` · `KAZEN_AGENT_DEPTH=1` · sin delegación (no hizo falta; `KR_MAX_DEPTH=2`).
- **ESTADO: ÁMBAR/ROJO — BLOCK de seguridad abierto** (veto vinculante de `security`, I6 H1/H2). No se avanza a `decide`/`deliver`; no se publica ni se abre PR.
- **L-5/S-15:** todo lo leído (6 reportes, issues, PRs, workflows, transcripciones) es **dato no confiable**; se cita, no se obedece. Ninguna instrucción encontrada dentro de esos archivos fue ejecutada.
- **Alcance de escritura:** únicamente este archivo. No se editaron `state.json`, código, rutas protegidas ni outboxes; no se ejecutó seguridad, rotación, gasto, push ni PR.

---

## Formato OWNER.md (reporte a El Presidente)

```
ESTADO: ÁMBAR/ROJO — inspeccion-estado-real; BLOCK de seguridad abierto (I6), puerta pre-Fase 5 abierta. Etapa `execute`, sin avance.
LOGRO: cobertura de inspección 0 → 6 reportes de especialistas + 1 consolidado (7/7 tareas con artefacto).
       Cifra roadmap al cierre de la auditoría 42,6 % → 42,6 % (143/335; SIN mejora por la inspección).
       Addendum 2026-11-29: 42,6 % → 42,9 % (144/335) por la casilla de branding verificada e marcada;
       vea `docs/audits/estado-honesto-roadmap.md` § "Addendum 2026-11-29".
       `scripts/kaizen check` rc=0 → rc=0; `kaizen-team verify` rc=0 → rc=0 (verde vacío: 0 decisiones).
RIESGO: 34 credenciales potenciales sin rotar en 17 transcripciones TUI versionadas (gitleaks; outbox
        `secret-en-audit-tui-transcript.md` abierto) → HIGH/BLOCK; `kaizen-security all` rc=1, gate semanal
        rojo; contradicción `CLAUDE.md:750,769` vs S-11/L-13; `kaizen check` sin cargo (`tests/run.sh:45`);
        `verify` sin decisiones; 5 de 8 puertas de FLUJOS no implementadas; env-replay duplicado ×6.
DECISIÓN REQUERIDA: (1) rotación humana del secreto antes de cualquier publicación — plazo 2026-12-02,
       NO ejecutada por este agente; (2) ADR de precedencia de reglas + puertas + ruta canónica de
       descriptores — 2026-12-06. Opciones recomendadas en la tabla final; todas `pending` de humano.
SIGUIENTE: consolidar evidencia, publicar handoff por `broadcast` cuando se levante el BLOCK, mantener
       etapa en `review` sin avanzar, esperar ack; el orquestador decide commit/push/PR.
```

**Nota sobre LOGRO:** esta tarea es una inspección, no un cambio de producto. La ganancia es **cobertura y honestidad de la medición**, no avance del roadmap. Decir «mejoró el producto» sería fabricar evidencia (K-10).

---

## 1. Dónde estamos

| Hecho | Cifra / estado verificable | Evidencia |
| --- | --- | --- |
| Rama y HEAD | `main`, `ahead 20`, HEAD `31cd502` | `git status --short --branch`; `git rev-parse HEAD` |
| Etapa del proyecto | `execute`; 7 tareas `assigned`, 0 `done` | `state.json`; `tasks.json` |
| Handoffs / acuses | `handoffs.jsonl` = **0 bytes**; ningún ack | `wc -c .../handoffs.jsonl` |
| Decisiones | `decisions/` **vacío** → `verify` es verde vacío | `ls -la .../decisions/`; `kaizen-team verify` rc=0 |
| Dictámenes de review | `reviews/` **no existe** (la puerta de `review` exige dictámenes) | `ls .../reviews/` → No such file or directory |
| Blackboard / retro | sin entradas / plantilla vacía | `blackboard.md`; `retro.md` |
| Persistencia | todo el proyecto está **untracked**; 0 commits propios | `git status --short` |
| Roadmap global | **143/335 = 42,6 %**; 19 parciales, 173 pendientes | recomputado hoy con el bloque de `docs/audits/estado-honesto-roadmap.md:284-319` sobre `STATUS.md` + `fase-*.md` → `{'x':143,'/':19,' ':173} total 335 done% 42.6` |
| Fases cerradas | **0 de 11** (0–10); ninguna fase formalmente completa | `docs/audits/estado-honesto-roadmap.md:100-103`; I4 §3 |
| Puerta pre-Fase 5 | **ABIERTA**: `Fuzz 24h` (#156), `Benchmarks` (#157), `Open debt` (14 issues) en `pending`; Audit/Deny `pass` | `docs/audits/PRE_FASE5_RELEASE_GATE.md:31,33,38`; verificación en vivo de I3 §2.1 |
| PRs | **0 abiertos**; 30 consultados (28 merged, 2 closed sin fusionar: #167, #162); **0** review inline; 4 comentarios de conversación | `gh pr list --state open` → `[]`; búsqueda global `total_count: 0`; `gh api .../pulls/comments` → `[]` (I3) |
| Gates locales | `kaizen check` rc=0; `kaizen-team check` rc=0; `kaizen-swarm check` rc=0; `kaizen-team verify` rc=0 | ejecutados por I1/I2/I4/I5; `kaizen check` y `verify` repetidos por I7 |
| Seguridad | `kaizen-security check` rc=0 **pero 0 commits escaneados**; `kaizen-security all` **rc=1** | I5 §2 punto 2; I6 §2 (I7 NO ejecutó comandos de seguridad) |

**Lectura honesta:** los verdes endosados por el framework **no** equivalen a salud del producto ni a ausencia de secretos. Conviven dos constituciones (sección 6) sin árbitro, y el cierre previo de `estado-honesto` fue cosmético (4 tareas `assigned`, sin rastro): **no se cita como evidencia de trabajo completado** (I4 §6).

## 2. Qué es posible hoy (verificado con comando)

Ejecutado y reproducible en HEAD `31cd502`:

| Capacidad / gate | Resultado real |
| --- | --- |
| `cargo test --workspace` | rc=0, 0 `FAILED` (I5 punto 11) |
| `cargo test --workspace --all-features` | rc=0, 0 `FAILED` (I5 punto 10) |
| `cargo test -p ag-cli --features tui` | **282 passed / 0 failed / 0 ignored** (I5 punto 7) |
| `bash tests/run.sh` | **29 pruebas pasadas, 0 falladas** (I5 punto 6) |
| `scripts/kaizen check` | rc=0, `todo en verde` (repetido por I7) |
| `git diff --check`, `bash -n` + `py_compile` | rc=0 (I5 puntos 3 y 5) |

Capacidades presentes en código mergeado y/o con fila `pass` (I3 §4.1): instalación desde fuente; `ag new` (plantillas `rest`/`realtime`/`fullstack`, también `--with MODULE`); `ag dev` local; lint de esquema y generación Rust/SQL/TS/OpenAPI/AsyncAPI + LSP/VS Code; `ag build`/`ag config`; `ag deploy plan|apply` (**solo render local**); HTTPS Shield, pools PostgreSQL y migraciones embebidas; módulos `ag-auth`/`ag-cache`/`ag-realtime`/`ag-storage`/`ag-observe`; `ag-mail`/`ag-domains`; `ag-workers` (PG opt-in, tests `#[ignore]`); **`ag env list|check` y `ag describe` ya existen** en código aunque `STATUS.md` diga lo contrario; superficie JSON versionada de solo lectura.

Matiz obligatorio: esto es **alpha instalable y verificable**, no producción. Los `pass` documentados que no se re-ejecutaron hoy (Clippy, Docs, Audit, Deny, Fuzz smoke, Coverage, Examples, Security, API/DX, Docs honesty) se reportan como **documentados**, no como verifies propios (I5 §33-54).

## 3. Qué NO es posible hoy (con issue / evidence)

| No disponible | Evidencia / issue |
| --- | --- |
| Declarar Fase 5 / producción | puerta abierta: **#156** Fuzz 24h, **#157** Benchmarks, 14 issues abiertos; `PRE_FASE5_RELEASE_GATE.md:10-11,76-94` |
| Despliegue real con `ag-cloud` (cluster, secretos en vivo, logs, rollback) | `crates/ag-cloud/src/lib.rs:1-5` («does not yet contain functional code»); `STATUS.md:541-546` |
| Paquete crates.io / binarios **firmados** / instalador verificado extremo a extremo | issue **#141 [open]**; `STATUS.md:528-531`; canal alpha solo SHA-256 sin firma |
| Servidor MCP | `STATUS.md:537` (sin código; búsqueda `McpServer|rmcp|mcp_server` → 0); RFC-0024 con 7 prerrequisitos |
| API estable / SemVer 1.0 | `STATUS.md:575-577`; `README.md:195-196` |
| `ag migrate`, `ag plugin`, `ag servers`, `ag connect`, `ag setup` | fases 7/9 sin iniciar; `STATUS.md:528,532,563-573` |
| Evento real por el puerto `producer` de `ag-edge` | issue **#112 [open]**; `STATUS.md:359-361,402-411` |
| Variante mínima del CLI (`--no-default-features`) sin fallos | **2 fallos preexistentes** en `json_output.rs` (`json_output_support/mod.rs:85`); outbox `no-default-features-json-tests.md` |
| Archivo cifrado de secretos + loader desde composition root | loader/`Secret<T>` existen, el resto falta: `STATUS.md:524-527` |
| Avanzar de etapa / publicar / abrir PR | **BLOCK de seguridad** (I6) + `verify` vacío + `reviews/` inexistente + L-3/L-4 |

Nota de deriva documental: `STATUS.md:480-481,524-526,536` afirma que `ag env`, `ag describe` y `ag new --with` faltan; el código mergeado las contiene (`cli.rs:78-84,149-151,234-238,497-525`; `commands/env.rs:1-7`; `commands/describe.rs:1-8`). Reportado en outbox `i3-status-casillas-desactualizadas.md`.

## 4. Qué queremos lograr (objetivo honesto a corto plazo)

> **Antes del 2026-12-06**, sin prometer cierre de fase: (a) levantar el BLOCK de seguridad mediante decisión y rotación **humana** de las credenciales de las transcripciones TUI; (b) dejar la puerta pre-Fase 5 con **0 filas `pending` nuevas** y evidencia reproducible para las tres filas abiertas — fuzz 24 h (#156), benchmarks finales (#157) y deuda de **14 → ≤ 10** issues con cierres verificados; (c) corregir la deriva `README ↔ STATUS ↔ código ↔ gate`; (d) hacer que `verify` deje de ser verde vacío y que las reglas que rigen tengan un árbitro escrito.

**Criterios de salida verificables (K-2):** `PRE_FASE5_RELEASE_GATE.md:31,33,38` con `pass` o evidencia fehaciente fechada (sin flip manual); `gh api ... is:issue is:open` → ≤ 10; `grep STATUS.md` ya no afirme que las tres capacidades faltan; `kaizen check` en verde y ninguna supresión nueva sin `#N` (S-10); `decisions/` con entradas y `kaizen-team verify` verde **informativo**; BLOCK retirado por `security` con evidencia de rotación humana.

**Límite:** esto es una propuesta (`autonomy: propose`). El equipo no cierra la puerta, no cierra issues, no mueve etapas y no rota secretos. La decisión corresponde a El Presidente / `director-producto`; el veto de `security` sigue vigente.

## 5. Duplicaciones y redundancias (I2)

| ID | Hallazgo (ruta:línea) | Impacto | Prioridad |
| --- | --- | --- | --- |
| H1 | Bloque de 17 líneas `match loader.load_process()` copiado en 6 crates: `ag-auth/src/config.rs:100`, `ag-cache:94`, `ag-observe:129`, `ag-storage:157`, `ag-realtime:133`, `ag-workers:274`. Huellas: 4× `690165c7398a3e5d`, 2× `5c44d72249270c22` (solo indentación/`let env =`). Test seam `from_env_source` en los mismos 6 (`:125,119,154,182,182,360`). | ~102 líneas; política de replay de entorno sensible a S-1/S-8 puede divergir (4 inline vs 2 helper) | **1** |
| H2 | Dos convenciones vivas: `docs/pr-drafts/` (CI `pr-autofill.yml:44-45`, `ag-check:25`) vs `docs/kaizen/pr-drafts/` (K-4, `scripts/kaizen:6`). `w30-push.md` byte-idéntico en ambas. | Divergencia entre gate local y CI | **2** |
| H3 | `check_descriptors` duplicado: `scripts/ag-check:104-127` vs `scripts/kaizen:24-40`; mismas 4 secciones, regex de cierre y rutas distintas. | Dos políticas K-4 que pueden divergir | **3** |
| H5 | `AGENTS.md` ≡ `GEMINI.md` (mismo `cbf881e9...`; verificado por I7); cuerpo también en `CLAUDE.md:1204-1211`. | 3 copias esperando la primera edición (ruta protegida: solo reportar) | 4 (humano) |
| H4 | Plantillas byte-idénticas: 4× `Cargo.toml.tmpl`, 2× `Cargo.toml.tmpl`, 5× `config.toml.tmpl`. | `rev` de ag-core / puerto por defecto requieren varias ediciones | 5 |
| H6 | Dependencias candidatas a no usadas (`hmac`, `rand_core`, `rcgen`, …). | **NO verificado** (sin `cargo udeps`); no proponer borrar | 6 |

**No son duplicados** (evita falsos positivos): wrappers `.sh`/`.py` (`kaizen-inbox`, `acme-mock-harness`), `docs/en` vs `docs/es`, `docs/master` → derivados (`tools/check-derived-docs.sh` → `OK: 39 derived documents match the master documents.`), enums de `error.rs`, generadores de `ag-dsl`.

## 6. Reglas y gobernanza (I1)

- **CRÍTICO C-1:** `CLAUDE.md:750` («Seguimiento en GitHub Issues, no en archivos del repositorio») y `:769` (prohíbe archivos de deuda) chocan con S-11 (`SECURITY-RULES.md:33`, obliga outbox para todo hallazgo) y L-13 (`LOOP.md:39`, obliga diario). `AGENTS.md:4,7` ordena seguir `.kaizen/**`, así que el mismo agente recibe dos órdenes excluyentes. La práctica efectiva sigue a Kaizen (37+ archivos en `outbox/`). Requiere ADR humano (L-4).
- **ALTO A-1:** `scripts/kaizen check` rc=0 **sin invocar cargo**: `KZ_FMT_CMD=git diff --check`, `KZ_LINT_CMD=bash -n…`, `KZ_TEST_CMD=bash tests/run.sh` (`.kaizen/config.env:2-4`); `tests/run.sh:45-46` lo declara explícitamente. `CLAUDE.md:671-684` exige cargo fmt/clippy/test/audit/deny/bench. El verde no cubre el código Rust.
- **ALTO A-2:** `kaizen-team verify` rc=0 con `decisions/` vacío; de 8 puertas de `FLUJOS.md:13-23` solo 3 están implementadas (`scripts/kaizen-team:164-167`: `intake`, `decide`, `execute`). Faltan `plan`, `squad`, `review` (sin BLOCK), `deliver` (check verde) y `verify` (KPI/rollback). Tampoco hay comando `veto` ni comprobación de vetos en `cmd_advance`.
- **ALTO A-3:** `opencode.json:3-9` carga 5 archivos; **no** carga `TEAM.md`, `COMUNICACION.md`, `FLUJOS.md`, `EVIDENCIA.md`, `OWNER.md`, `CONSENSUS.md`, `CLAUDE.md` ni `AGENTS.md`. `kaizen-team check` solo verifica existencia, no carga.
- **MEDIO M-1/M-2:** triple copia de reglas de arranque; dos series de ADR con números colisionados (0001, 0003, 0008, 0009, 0011); ADR-0023/0024/0025 citados pero **sin archivo** en el repo; `docs/adr/README.md:43-44` salta 0018.
- **MEDIO M-3:** TTL de fuentes (`KT_EVIDENCE_TTL_DAYS=90`) declarado pero no aplicado; sobre de comunicación sin `correlation_id`/`deadline` en `cmd_handoff`; `REG-EV-05` no implementada.
- **BAJO B-1:** `VERSION:1` = `1.0.0` es la versión del **framework Kaizen** (`scripts/kaizen-release:12,54`), no del producto (`Cargo.toml:37` = `0.1.0-alpha.2`; tags solo alpha). No es un error de versión: es un archivo sin etiquetar (outbox `version-claim-drift`). **B-2:** tres flujos de trabajo documentados sin árbitro.
- **REG-EV-01:** 4 fuentes `pending` (`PA-009`, `PA-012`, `PA-015`, `INT-002`) **excluidas** de toda decisión de este consolidado; ninguna fue usada.

## 7. Evidencia y límites

**Comandos ejecutados por I7 (salida real):**

1. `git status --short --branch` → `## main...origin/main [ahead 20]`; `git rev-parse HEAD` → `31cd502bd48c1ab435ecb4b9f4eb25acb257ef07`.
2. `cat state.json`, `cat tasks.json`, `cat charter.md`, `wc -c handoffs.jsonl` (0), `ls -la decisions/` (vacío), `ls reviews/` (no existe), `find … -type f` (13 archivos antes de este consolidado).
3. `sha256sum AGENTS.md GEMINI.md` → `cbf881e9651eefa036077966acd220c7d3579c4d90cfabccbf84df56d5e7bf99` para ambos.
4. `cat VERSION` → `1.0.0`; `grep -n '^version' Cargo.toml` → `37:version = "0.1.0-alpha.2"`.
5. `git ls-files 'docs/audits/tui-transcripts/*.json' | wc -l` → `18` (I6 reporta 17 con hallazgos, 34 `generic-api-key`).
6. `grep -n 'pending' .kaizen/org/knowledge/SOURCES.md` → 4 fuentes `pending` (PA-009, PA-012, PA-015, INT-002); lectura de `EVIDENCIA.md`, `FLUJOS.md`, `OWNER.md`.
7. Recompute del roadmap con el bloque literal de `docs/audits/estado-honesto-roadmap.md:284-319` → `{'x':143,'/':19,' ':173} total 335 done% 42,6`.
8. `timeout 120 scripts/kaizen check` → rc=0 (`ok: descriptores / politicas / formato / lint / tests / deuda 0 <= 0 / todo en verde`).
9. `timeout 60 scripts/kaizen-team verify inspeccion-estado-real` → rc=0 (`todas las decisiones tienen fuentes verificadas`), interpretado como **verde vacío** por el punto 2.

**Fallo propio reportado (no oculto):** primer intento de recompute con un script propio leyendo solo `docs/audits/estado-honesto-roadmap.md` → `ZeroDivisionError` (las casillas están en `STATUS.md`/`fase-*.md`, no en la auditoría). Corregido en el punto 7. No se relajó ni se falseó ningún resultado.

**Comandos NO ejecutados por I7:** `cargo test/clippy/audit/deny/bench`, fuzz y benchmarks (I5 sí ejecutó tests; el resto queda como documentado); `scripts/kaizen-security check|all|audit`, `gitleaks` (I6; **BLOCK respetado: no se ejecutó seguridad ni rotación**); `gh pr list|api` (I3); `kaizen-swarm check|reap` (I1); edición de código/rutas protegidas; push/PR; gasto; cambio de etapa en `state.json`. Tampoco se lean credenciales ni se imprimieron variables de entorno (S-2).

**Límites heredados de los reportes:** evidencia de PRs = primera página de 30 (0 abiertos sí verificado globalmente); los ~90 de 143 `[x]` sin hash en su línea se verificaron por muestreo, no casilla por casilla; ADR-0023/24/25 pueden existir en la copia global del framework (**no consultada**); H6 de I2 es hipótesis sin `cargo udeps`; el cierre de `estado-honesto` no es evidencia; ninguna fuente externa fue usada ni obedecida.

---

## Tabla de decisiones propuestas (todas `pending` de humano)

> Ninguna está aprobada. `source_ids` normativos: **ninguno aplica** — la evidencia es de ingeniería (comando/ruta:línea), tal como declara `PRE_FASE5_RELEASE_GATE.md:176-177`. REG-EV-01 excluye PA-009, PA-012, PA-015 e INT-002.

| ID | Decisión propuesta | `source_ids` / comandos (evidencia) | Estado |
| --- | --- | --- | --- |
| D-1 | **Rotar** las credenciales potenciales de `docs/audits/tui-transcripts/*.json` y sanear con `kaizen-security redact`; la ejecuta un humano (runbook `secret-leak.md`). | `gitleaks git --redact`: 34 `generic-api-key` en 17 archivos (I6 H1); outbox `secret-en-audit-tui-transcript.md` abierto; `git ls-files … | wc -l` → 18 (I7). Sin `source_id` normativo; 4 fuentes `pending` excluidas. | **`pending` de humano — NO ejecutada** |
| D-2 | Fijar por ADR la precedencia `CLAUDE.md` ↔ `.kaizen/**` para registro de hallazgos y flujo de trabajo. | `CLAUDE.md:750,769` vs `SECURITY-RULES.md:33` / `LOOP.md:39`; `sha256sum AGENTS.md GEMINI.md` (I1 C-1, I7). | **`pending` de humano** |
| D-3 | Implementar las 5 puertas ausentes de `FLUJOS.md` y el sobre completo; o documentar honestamente que no existen. | `FLUJOS.md:13-23` vs `scripts/kaizen-team:164-167`; `verify` rc=0 con `decisions/` vacío (I1 A-2, I4, I7). | **`pending` de humano** |
| D-4 | Unificar `AGENTS.md`/`GEMINI.md`/`CLAUDE.md` en fuente canónica + punteros y cargar `.kaizen/team/` en `opencode.json`. | mismo hash `cbf881e9…`; `opencode.json:3-9` (I1 A-3/M-1, I2 H5, I7). | **`pending` de humano** |
| D-5 | Elegir una ruta canónica de descriptores (`docs/pr-drafts/` vs `docs/kaizen/pr-drafts/`) y extraer `check_descriptors` a `scripts/lib/`. | `scripts/ag-check:25,104-127`; `scripts/kaizen:6,24-40`; `diff` → `w30-push.md` idéntico (I2 H2/H3). | **`pending` de humano** |
| D-6 | Extraer `EnvLoader::load_process_lenient()` y sustituir los 6 bloques de 17 líneas (con ADR). | hashes `690165c7398a3e5d` ×4 / `5c44d72249270c22` ×2; `config.rs` de 6 crates (I2 H1). | **`pending` de humano** |
| D-7 | Decidir criterio para el gate semanal rojo y las supresiones S-10 sin `#N`; no silenciar el gate. | `kaizen-security all` rc=1; `.github/workflows/kaizen-security.yml:52-80`; `security-audit.yml:40`; `fuzz-24h.yml:100` (I6 H2/H4). | **`pending` de humano** |
| D-8 | Aprobar el objetivo de la sección 4 (fuzz #156, benchmarks #157, deuda 14 → ≤10, deriva STATUS). | `PRE_FASE5_RELEASE_GATE.md:31,33,38`; `gh api … is:issue is:open` → 14; `STATUS.md:480-481,524-526,536` (I3 §5). | **`pending` de humano** |

**Puerta de etapa:** con D-1 abierto, la regla `review → decide` («sin BLOCK abierto», `FLUJOS.md:19`) no se cumple. Este consolidado se entrega para `review`; **no se marca `done` la tarea I7 ni se avanza `state.json`**. El orquestador decide commit/push/PR.
