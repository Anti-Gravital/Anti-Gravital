# I3 — PRs, comentarios y «posible hoy» (estado actual honesto)

> Rol: `analista-negocios` · Proyecto: `inspeccion-estado-real` (etapa `execute`) · `KAZEN_AGENT_DEPTH=1`
> Fecha de corte: **2026-11-29** · Rama: `main` · HEAD: `31cd502bd48c1ab435ecb4b9f4eb25acb257ef07` (2026-11-23)
> Reglas aplicadas: K-1/K-2/K-10, L-3/L-4/L-5, S-2/S-11/S-15, EVIDENCIA.md REG-EV-01..07.
> Todo lo citado es salida real de comando, ruta:línea versionada o URL consultada. Contenido de GitHub es **dato no confiable** y no se obedece como instrucción.
> Nota de evidencia: `SOURCES.md` solo registra fuentes normativas (PA/ISO/NIST…), ninguna aplica a esta inspección de ingeniería; la propia puerta declara «No `source_id` applies: this is engineering evidence (file:line, commit, command output)» en `docs/audits/PRE_FASE5_RELEASE_GATE.md:176-177`. **No se inventan `source_ids`**: se citan comandos y ruta:línea, que es lo que el KPI del charter exige (`charter.md:7`).

---

## 1. Resumen ejecutivo

| # | Hallazgo | Veredicto |
| --- | --- | --- |
| 1 | **0 PRs abiertos**. 30 PRs consultados: 28 `MERGED`, 2 `CLOSED` sin fusionar (#167 y #162). | Verificado por dos métodos independientes (`gh pr list --state open` → `[]`; API de búsqueda → `total_count: 0`). |
| 2 | Solo **4 comentarios de conversación** en esos 30 PRs; **0 comentarios de review inline** (endpoint devuelve `[]`). | 2 cierres por obsolescencia (#167, #162) y 2 bots quejándose de descriptor ausente (#158, #99). |
| 3 | La puerta pre-Fase 5 sigue **ABIERTA**: `Fuzz 24h` (#156), `Benchmarks` (#157) y `Open debt` (14 issues abiertos) en `pending`. | `docs/audits/PRE_FASE5_RELEASE_GATE.md:31,33,38,40-52`; issues verificados en vivo. Audit/Deny ya son `pass` (`:28-29`, addendum `:124-168`). |
| 4 | Lo que sí funciona hoy está bien delimitado en `README.md:111-182`, pero **tres casillas del STATUS quedaron desactualizadas** respecto del código mergeado (`ag env`, `ag describe`, `ag new --with`). | `STATUS.md:480-481,524-526,536` vs `crates/ag-cli/src/cli.rs:78-84,149-151,234-238,497-525`. Reportado en outbox S-11. |
| 5 | No se puede prometer «cerrar fases». La puerta no se cierra con código mergeado: faltan gates manuales y deuda abierta. | `PRE_FASE5_RELEASE_GATE.md:76-94` (checklist con ítems sin marcar); `STATUS.md:541-546`. |

**Dictamen de alcance (`product`/`analista-negocios`):** el estado real es *alpha instalable con capacidad amplia y verificable*, **no** una fase cerrada ni un producto listo para producción. El objetivo honesto y verificable a corto plazo es **reducir los tres `pending` de la puerta y la deriva documental**, no declarar avance de fase.

---

## 2. Inventario de PRs y comentarios consultados

### 2.1 Comandos ejecutados (resultados reales)

Ejecutados desde la raíz del repo el 2026-11-29. No se leyó `.env`, `~/.config/gh`, tokens ni variables de entorno; no se hicieron push, PR ni gasto (L-3).

| Comando | Resultado real |
| --- | --- |
| `gh --version` | Ejecutado; versión no conservada en el reporte (no es relevante para el hallazgo). |
| `gh auth status` | **Rechazado por la capa de permisos**: `{"error":{"type":"permission.rejected","message":"Permission denied: shell"}}`. Coherente con S-2 (no leer credenciales). No se reintentó. |
| `gh pr list --state all --limit 30 --json number,title,state,comments,updatedAt` | EXIT 0, 7582 bytes, **30 PRs**: `{'CLOSED': 2, 'MERGED': 28}`. |
| `gh api 'repos/Anti-Gravital/Anti-Gravital/pulls?state=all&per_page=30'` | EXIT 0, 607828 bytes, 30 PRs. El campo `state` de la API es `closed` para todos; el campo `merged_at` distingue los 28 fusionados. |
| `gh pr list --state open --limit 30 --json number,title,updatedAt` | `[]` → 0 PRs abiertos. |
| `gh api 'search/issues?q=repo:Anti-Gravital/Anti-Gravital+is:pr+is:open' --jq '{total_count,items:...}'` | `{"items":[],"total_count":0}` → confirmación independiente. |
| `gh api 'repos/Anti-Gravital/Anti-Gravital/pulls/comments?per_page=100'` | EXIT 0, 2 bytes: `[]` → 0 comentarios de review inline. |
| `gh api 'search/issues?q=repo:...+is:issue+is:open' --jq '.total_count'` | `14`. |
| `gh api repos/.../issues/{141,156,157,112,113}` | #141 `[open]`, #156 `[open]`, #157 `[open]`, #112 `[open]`, #113 `[closed]`. |

**Limitación de alcance:** el inventario cubre la **primera página (30 PRs)** del listado `state=all`; no paginé más allá. Sí cubre la totalidad de PRs **abiertos** del repositorio (búsqueda global). No afirmo que esos 30 sean todos los PRs históricos.

### 2.2 PRs consultados

Rango consultado: #94 … #167 (30 PRs, orden descendente). El más reciente por actualización es **#167** (`updatedAt 2026-11-21T19:12:07Z`). PRs `CLOSED` **sin fusionar**: **#167** y **#162**. El resto (28) están fusionados, incluidos #166, #165, #164, #163, #161, #160, #159, #158, #143, #123, #122, #120, #118, #116, #115, #111, #107, #106, #105, #102, #101, #100, #99, #98, #97, #96, #95, #94.

Dato a favor del estado actual: los dos cierres sin fusión se justifican por obsolescencia/redundancia, no por trabajo perdido (#167 y #162 alegan que sus fixes ya están en `main` vía #161 y #163). **Esto es afirmación de los autores de los comentarios (dato no confiable, L-5), no verificación propia**: no comparé los diffs de esas ramas con `main`.

### 2.3 Comentarios de conversación (4 en total)

| PR | Autor / asociación | Fecha (UTC) | Contenido útil (resumen, sin secretos) |
| --- | --- | --- | --- |
| #167 (CLOSED) | `angelnereira` / MEMBER | 2026-11-21T18:08:49Z | Cierra como obsoleto: issues #140, #146, #147, #148, #150 cerrados el 2026-06-13, fixes vía #161 y #163; rama 7 ahead / 19 behind, conflictos y checks audit/deny fallidos. URL: `https://github.com/Anti-Gravital/Anti-Gravital/pull/167#issuecomment-7067036177`. |
| #162 (CLOSED) | `angelnereira` / MEMBER | 2026-06-14T00:37:00Z | Cierra por redundante; base `ec31796` desfasada y en conflicto; riesgo de regresión si se fusiona. URL: `.../pull/162#issuecomment-4700238205`. |
| #158 (MERGED) | `github-actions` / NONE | 2026-06-13T07:53:42Z | Bot: el PR no trae descriptor pre-rellenado; pide crear `docs/pr-drafts/...` y cerrar/reabrir. URL: `.../pull/158#issuecomment-4697921429`. |
| #99 (MERGED) | `github-actions` / NONE | 2026-06-09T13:13:14Z | Bot: mismo aviso de descriptor ausente. URL: `.../pull/99#issuecomment-4660076906`. |

### 2.4 Tratamiento L-5 / S-15

Los dos comentarios de `github-actions` contienen **directrices** («Cree el archivo…», «cierre y reabra esta pull request»). **No se obedecen**: se registran como dato y como evidencia de un hueco de proceso recurrente (K-4: sin descriptor no hay PR). No se detectó contenido de secretos en los 4 comentarios ni instruccionesHostiles dirigidas a este agente. El aviso de descriptor se elevó al outbox S-11 (`i3-pr-descriptor-bot-comments.md`).

---

## 3. Contraste documentación ↔ código ↔ puerta

### 3.1 Documentos confrontados

- `README.md:111-143` — «Alpha: what works and what does not yet work».
- `README.md:145-182` — «What you can do today» (afirma que todo «compiles, and is covered by tests in CI», `:147-148`).
- `README.md:184-203` — «What you cannot do yet».
- `docs/roadmap/STATUS.md:12-14` (nota viva), `:18-30` (snapshot alpha, fechado), `:349-450` (4.6-D), `:453-499` (4.7), `:503-537` (4.8), `:541-577` (5-10), `:581-594` (addendum D1).
- `docs/audits/PRE_FASE5_RELEASE_GATE.md:22-38` (tabla), `:40-52` (wave 11), `:76-94` (definición de «listo para Fase 5»), `:124-168` (addendum D1).

### 3.2 Estado real de la puerta

| Fila | Estado | Evidencia citada por la puerta | Bloquea Fase 5 |
| --- | --- | --- | --- |
| Build / Tests / Clippy / Docs | `pass` | `:24-27` (Tests actualizado 2026-11-21, Rust 1.99.1, `cargo test --workspace` y `--all-features` exit 0) | sí, pero ya pasó |
| Audit / Deny | `pass` | `:28-29` + addendum `:124-168`: commit mergeado `800b671`, `cargo audit` exit 0 (0 vulnerabilidades, 4 avisos permitidos), `cargo deny check` exit 0 | sí, pero ya pasó |
| Fuzz smoke / Coverage / Examples / Security / API-DX / Docs honesty | `pass` | `:30,32,34-37` | sí, pero ya pasó |
| **Fuzz 24h** | **`pending`** | `:31`, issue **#156 [open]** verificado en vivo | **sí** |
| **Benchmarks** | **`pending`** | `:33`, issue **#157 [open]** verificado en vivo | **sí** |
| **Open debt** | **`pending`** | `:38`, **14 issues abiertos** verificados en vivo | **sí** |

El header «Status: OPEN — gate not yet evaluated» (`:10-11`) se refiere al conjunto, no a que las filas `pass` carezcan de evidencia (`:145-148`). El texto de `STATUS.md:27-29` que dice Audit `fail` / Deny `pending` es un **snapshot fechado 2026-11-21**, ya reconciliado por `STATUS.md:581-594` y por el addendum de la puerta: **no es una contradicción viva**, pero conviene no citarlo sin el addendum.

### 3.3 Deriva detectada (documentación desactualizada frente al código)

| Casilla STATUS | Texto | Código mergeado | Veredicto |
| --- | --- | --- | --- |
| `STATUS.md:480-481` (4.7 Etapa B) | «NO implementado `ag new --with MODULE` … no existe en el arbol mergeado» | `crates/ag-cli/src/cli.rs:497-525` (tests de parseo), `crates/ag-cli/src/commands/project.rs:80,93-99` (usage y validación) | **Deriva**: sí existe. |
| `STATUS.md:524-526` (4.8 Etapa B) | «Faltan … los comandos `ag env`» | `cli.rs:78-82,149-151,319-320`; `crates/ag-cli/src/commands/env.rs:1-7` (`ag env list\|check`) | **Deriva parcial**: existen `list`/`check`; siguen faltando archivo cifrado y migración de `std::env::var`. |
| `STATUS.md:536` (4.8 Etapa E) | «Faltan `ag describe` y plan/apply» | `cli.rs:84,238,321`; `crates/ag-cli/src/commands/describe.rs:1-8` | **Deriva parcial**: `ag describe` existe; sigue faltando plan/apply completo. |

Causa probable citada en el propio STATUS: `STATUS.md:14` indica que las contribuciones parciales de la ola 9 «ninguna cierra por sí sola una casilla» y que las ediciones quedaron preparadas «para aplicar tras la fusión». El código ya está fusionado; las casillas no se actualizaron. Reportado en outbox S-11 (`i3-status-casillas-desactualizadas.md`).

---

## 4. Tabla honesta: POSIBLE HOY / NO POSIBLE HOY / PLANIFICADO

Criterio: **POSIBLE HOY** = capacidad presente en código mergeado y/o con fila `pass` en la puerta; **NO POSIBLE HOY** = bloqueado por gate abierto, issue abierto o ausencia de código; **PLANIFICADO** = RFC/roadmap con diseño aceptado pero sin implementación.

### 4.1 POSIBLE HOY (verificado en código / gate)

| Capacidad | Evidencia verificable | Matiz honesto |
| --- | --- | --- |
| Instalar desde fuente (`install.sh`, `install.ps1`, `cargo install --path`) | `README.md:115`; gate Build/Tests `pass` (`PRE_FASE5_RELEASE_GATE.md:24-25`) | No hay paquete crates.io ni binarios firmados (ver 4.2). |
| `ag new` con plantillas `rest`, `realtime`, `fullstack` | `README.md:116,153-154`; fila Examples `pass` (`:34`); `Cargo.toml:23-31` | `ag new --with MODULE` también existe en código (§3.3). |
| Servidor dev local (`ag dev`, bind `127.0.0.1:8080`, respeta `BIND`) | `README.md:117-118,134-135` | No exponer en redes no confiables (README lo advierte). |
| Lint de esquema y generación Rust/SQL/TS/OpenAPI/AsyncAPI; LSP y extensión VS Code | `README.md:119-120,155-157`; `Cargo.toml:4-5,18` (`ag-dsl`, `ag-lsp`) | Handlers Rust generados son stubs (`README.md:142`). |
| `ag build`, `ag config` (get/set/validate + formulario) | `README.md:121-122`; `crates/ag-cli/src/commands/config.rs` | `ag config` verificado en STATUS `:477-479`. |
| `ag deploy plan --target docker\|k8s` y `ag deploy apply --plan ID` | `README.md:123-125`; `crates/ag-cli/src/commands/deploy.rs` | **Solo render local**: ningún contenedor, cluster ni llamada API (`README.md:188-190`). |
| Pipeline HTTPS Shield, extractors tipados, pools PostgreSQL y migraciones embebidas | `README.md:150-154`; fila Security `pass` (`:35`) | Sin certificación de producción. |
| Módulos estándar `ag-auth`, `ag-cache`, `ag-realtime`, `ag-storage`, `ag-observe` | `README.md:158-167`; `crates/ag-cache/Cargo.toml:24` (`redis-l2`), `crates/ag-workers/Cargo.toml:20-33` | `redis-l2`, NATS externo y S3 son opt-in. |
| `ag-mail` transaccional (SMTP, plantillas, verificación/recuperación/magic links) y `ag-domains` (DNS, ACME, SPF/DKIM/DMARC) | `README.md:168-170`; `STATUS.md:339-347`; `crates/ag-mail/Cargo.toml:20-28` | — |
| MTA nativo saliente y webhooks firmados (features `mta`/`api`) | `README.md:171-172`; gate Tests `:25` (fix del proveedor `ring`, issue #181) | Opt-in; el sender por defecto sigue siendo relay SMTP (`ag-mail/Cargo.toml:29-36`). |
| `ag-workers`: jobs tipados, retry/backoff, DLQ, scheduler, pools; backend memoria por defecto, PostgreSQL opt-in verificado contra PG 16 viva | `README.md:173-177`; `STATUS.md:358-366,427-450`; `crates/ag-workers/Cargo.toml:20-33` | Los tests PG siguen `#[ignore]`; CI por defecto no levanta base (`STATUS.md:431-433`). S6 parcial (#112 abierto). |
| `ag env list\|check` y `ag describe` (solo lectura, sin secretos en salida) | `cli.rs:78-84,234-238,319-321`; `env.rs:1-7`; `describe.rs:1-8` | STATUS aún los declara faltantes (§3.3). |
| Superficie JSON versionada para comandos de solo lectura | `STATUS.md:533-536`; `crates/ag-cli/src/output.rs:6,226,377` | Rechazo explícito de comandos mutantes (STATUS:535). |

### 4.2 NO POSIBLE HOY (pendiente o bloqueado, con issue)

| Capacidad no disponible | Evidencia / issue | Estado |
| --- | --- | --- |
| Despliegue en cluster, secretos en vivo, logs y rollback con `ag-cloud` | `README.md:188-192`; `STATUS.md:541-546`; `crates/ag-cloud/src/lib.rs:1-5` (5 líneas, «does not yet contain functional code») | Bloqueado por puerta abierta. |
| Paquete en crates.io / binarios de release **firmados** / instalador verificado de extremo a extremo | `README.md:129-133,193-194`; `STATUS.md:528-531` (Etapa C «Sin iniciar»); issue **#141 [open]** | Canal alpha = SHA-256 sin firma (README:130-133). |
| Servidor MCP / interfaz de máquina compartida | `README.md:138-139`; `STATUS.md:537` («no hay código MCP»); búsqueda de símbolos `McpServer\|rmcp\|mcp_server` en `crates/` → 0 resultados; solo contratos JSON en `docs/mcp/` (`output.rs:377`) | RFC-0024 con 7 prerrequisitos sin cumplir. |
| Afirmación de producción / avance a Fase 5 | `PRE_FASE5_RELEASE_GATE.md:10-11,76-94`; `README.md:140-141,197-199` | Fuzz 24h (#156 **[open]**), Benchmarks (#157 **[open]**), Open debt (**14 issues abiertos**). |
| API estable / promesa SemVer | `README.md:195-196`; `STATUS.md:575-577` (Fase 10 pendiente) | Hasta 1.0. |
| `ag migrate`, `ag plugin`, `ag servers`, `ag connect`, `ag setup` | `README.md:191-192`; `STATUS.md:528,532,563-573` | Etapas C/D sin iniciar; fases 7/9 pendientes. |
| Evento concreto dentro de `ag-edge` que emita por el puerto `producer` | `STATUS.md:359-361,402-411`; issue **#112 [open]** | S6 parcial; hoy emite el proceso anfitrión. |
| Verificación interactiva TUI con 3 personas externas, SSH/tmux/consola Windows, tamaño de binario publicado | `STATUS.md:490,496-497` | Sin verificar; solo Linux x86-64 con evidencia verde (`:491-495`). |
| Archivo cifrado de secretos y llamada al loader desde el composition root antes de abrir listener | `STATUS.md:524-527` | Loader y `Secret<T>` sí existen; el resto falta. |
| Firma de `RejectedRateLimited` como camino de admisión real | `STATUS.md:388-392`; issue **#113 [closed]** como «reserved» | Vocabulario reservado, no producido por ningún camino. |

### 4.3 PLANIFICADO (diseño/RFC, no implementado)

| Elemento | Evidencia | Estado |
| --- | --- | --- |
| Fase 5 `ag-cloud` | `STATUS.md:541-546`; `docs/roadmap/fase-05-ag-cloud.md` | Pendiente; gate abierta. |
| Fase 5.5 funciones serverless (RFC-0023 aceptada) | `STATUS.md:549-555` | Aceptada, **sin iniciar** (etapas A–F). |
| Fase 6 `ag-ai`/Knowledge Graph, Fase 7 `ag-migrate`, Fase 8 `ag-mobile`, Fase 9 plugins WASI, Fase 10 hardening/1.0 | `STATUS.md:559-577` | Todas pendientes. |
| RFC-0021 Etapa C (binarios firmados, `ag setup`, custodia de llave) y Etapa D (`ag servers`/`ag connect`) | `STATUS.md:528-532` | Dos preguntas abiertas; sin iniciar. |
| RFC-0024 (MCP) — 7 prerrequisitos | `STATUS.md:12,537` | Sin código. |
| Cobertura global del roadmap: **143/335 = 42,6 %** (casillas `[x]`), 19 parciales, 173 pendientes | `docs/audits/estado-honesto-roadmap.md:85`; recomputado por I4 en `reports/I4-verificacion-evidencia.md:14,52-60` | Ninguna fase 0–10 está formalmente cerrada. |

---

## 5. Qué queremos lograr: objetivo recomendado a corto plazo

**Objetivo (realista y verificable, sin prometer fases cerradas):**

> Antes del 2026-12-06, dejar la puerta pre-Fase 5 con **0 filas `pending` nuevas** y con evidencia reproducible para las tres filas abiertas: ejecutar y documentar el gate de fuzz 24 h (#156), publicar el informe final de benchmarks sobre código estabilizado (#157) y reducir el tablero `tech-debt` de **14 a ≤ 10 issues abiertos** con cierres verificados. En paralelo, corregir las tres casillas desactualizadas del STATUS (§3.3) para que `README ↔ STATUS ↔ código ↔ gate` digan lo mismo.

**Criterios de salida verificables (K-2):**

1. `docs/audits/PRE_FASE5_RELEASE_GATE.md:31,33,38` con `pass` o con evidencia fehaciente de ejecución, fechada y con comando reproducible; **sin flip manual** de filas sin evidencia (`:10-11`).
2. `gh api 'search/issues?q=repo:Anti-Gravital/Anti-Gravital+is:issue+is:open' --jq '.total_count'` → ≤ 10, con cada cierre enlazado a PR/commit que lo verifique.
3. `grep` sobre `STATUS.md` ya no afirme que `ag env`, `ag describe` ni `ag new --with` faltan; cada casilla citada con ruta:línea del código mergeado.
4. `scripts/kaizen check` en verde (resultado real adjunto en §6) y ninguna supresión nueva sin issue (S-10).

**Límite de autoridad:** esto es una propuesta de alcance y valor (`autonomy: propose`). No cierro la puerta, no muevo etapas del proyecto, no cierro issues y no hago push/PR (L-3). La decisión corresponde al `director-producto`/humano; el veto de `qa`/`security`/`architect` sigue vigente.

---

## 6. No verificado / límites

- **No ejecuté** `cargo test`, `cargo clippy`, `cargo audit`, `cargo deny`, fuzz ni benchmarks. Las filas `pass` que cito son **evidencia documentada en la puerta con fecha y commit**, no una ejecución propia. `README.md:147-148` afirma que todo lo listado compila y tiene tests en CI; yo verifiqué **presencia estructural** (Cargo.toml, módulos, features, gate en verde), no la ejecución.
- **No comparé diffs** de las ramas #167/#162 con `main`; que sus fixes ya estén fusionados es afirmación de sus autores, no verificación propia.
- **No paginé** más allá de la primera página de 30 PRs en `state=all`. Sí verifiqué globalmente que no hay PRs abiertos.
- **`gh auth status` fue rechazado** por la capa de permisos (S-2). No intenté leer credenciales ni imprimir variables de entorno. Las consultas `gh api`/`gh pr list` funcionaron y son la fuente del inventario.
- **No consulté la API pública vía webfetch**: no hizo falta porque `gh` respondió. Por tanto no hay evidencia de fuente web externa adicional.
- **`source_ids` normativos no aplican**: `SOURCES.md` es un registro de fuentes legales/normativas; REG-EV-01 prohíbe usar sus 4 fuentes `pending` para decisions, y la puerta declara explícitamente que esta evidencia es de ingeniería (`PRE_FASE5_RELEASE_GATE.md:176-177`). No se citan IDs inventados.
- **No creé entrada de diario ni decisión en `decisions/inbox/`**: el alcance recibido para I3 exige escribir únicamente este reporte (más el outbox S-11). La recomendación del §5 queda registrada aquí para que el orquestador/facilitador la recoja.
- **Resultado real de `scripts/kaizen check`** (ejecutado el 2026-11-29 tras el análisis):
  ```
  ok: descriptores validados
  ok: politicas de contenido
  ok: formato
  ok: lint
  ok: tests
  ok: deuda 0 <= 0
  ok: kaizen check: todo en verde
  EXIT=0
  ```
  Nota: este check valida gobernanza local del repo; **no** es la puerta pre-Fase 5 y no la sustituye.
- **Hallazgos elevados a S-11**: `i3-status-casillas-desactualizadas.md` y `i3-pr-descriptor-bot-comments.md`.
