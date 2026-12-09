# I1 — Reglas y gobernanza: estado real verificado

- Proyecto: `inspeccion-estado-real` — etapa `execute` (`.kaizen/team/projects/inspeccion-estado-real/state.json:17`).
- Tarea / rol: `I1-reglas-y-gobernanza` / `architect`. Fecha: 2026-11-29.
- Profundidad de recursión: `KAZEN_AGENT_DEPTH=1`; no se delegó (no era necesario; `KR_MAX_DEPTH=2`).
- Naturaleza de la evidencia: **comandos locales reproducibles y `ruta:línea`**. No se consultaron fuentes externas (L-5/S-15). El informe no emite afirmaciones normativas externas, por lo que no se alegan `source_ids` de `SOURCES.md`; cuando se menciona un `source_id` es solo para describir el mecanismo documentado.
- Límites de autoridad: solo lectura + este informe + outboxes S-11. Sin push, PR, gasto, ni edición de código o de rutas de otros roles (L-3/L-4).

## 0. Comandos ejecutados (salida real)

| Comando | Salida relevante | rc |
| --- | --- | --- |
| `sha256sum AGENTS.md GEMINI.md` | `cbf881e9651eefa036077966acd220c7d3579c4d90cfabccbf84df56d5e7bf99` para ambos | 0 |
| `diff -u AGENTS.md GEMINI.md` | sin salida | 0 |
| `diff -u AGENTS.md <(sed -n '1204,1211p' CLAUDE.md)` | única diferencia: falta el título `# Agentes del repositorio`; el cuerpo reglamentario es idéntico | 1 |
| `python3` leyendo `opencode.json` | 5/5 rutas declaradas existen; `TEAM.md`, `COMUNICACION.md`, `FLUJOS.md`, `EVIDENCIA.md`, `OWNER.md`, `CONSENSUS.md`, `CLAUDE.md`, `AGENTS.md` existen pero **no están en `instructions`** | 0 |
| `bash scripts/kaizen check` | `ok: descriptores / politicas de contenido / formato / lint / tests / deuda 0 <= 0 / kaizen check: todo en verde` | 0 |
| `bash scripts/kaizen check --quiet` | sin salida | 0 |
| `bash scripts/kaizen-team check` | `[kaizen-team] kaizen-team check: todo en verde (23 fuentes verificadas)` | 0 |
| `bash scripts/kaizen-swarm check` | `[kaizen-swarm] kaizen-swarm check: todo en verde` | 0 |
| `bash scripts/kaizen-team verify inspeccion-estado-real` | `[kaizen-team] verify: todas las decisiones tienen fuentes verificadas` | 0 |
| `ls .kaizen/team/projects/inspeccion-estado-real/decisions` | directorio **vacío** (0 decisiones) | 0 |
| `cat VERSION`; `grep -n '^version' Cargo.toml` | `1.0.0` / `version = "0.1.0-alpha.2"` (Cargo.toml:37) | 0 |
| `grep -n '0018' docs/adr/README.md` | sin salida; `ls docs/adr/0018*` → `docs/adr/0018-reqwest-013-ring-provider.md` | 0/1 |
| `grep -rn 'ADR-002[345]' --include='*.md' --include='*.json' .` | solo 2 menciones en `instalacion-rapida-releases/*.md`; **ningún archivo ADR-0023/0024/0025** | 0 |
| `grep -c '\| pending \|' .kaizen/org/knowledge/SOURCES.md` | `4` fuentes en `pending` | 0 |

## 1. Resumen ejecutivo

**Dónde estamos (estado honesto).** El proyecto está en `execute`: 7 tareas `assigned`, ninguna marcada `done`, `handoffs.jsonl` vacío y `decisions/` vacío. Los gates locales están en verde (`kaizen check`, `kaizen-team check`, `kaizen-swarm check`, `kaizen-team verify`), pero **dos de esos verdes son vacíos o no cubren lo que su nombre sugiere**: `verify` no evaluó ninguna decisión y `kaizen check` no ejecuta compilación ni tests de Rust.

**Qué es posible hoy (verificado).** Ejecutar la gobernanza local y reproducir sus gates; leer reglas canónicas; producir informes con evidencia; verificar duplicatez y contradicciones con `diff`/`sha256sum`/`grep`; bloquear decisiones sin `source_ids` (`scripts/kaizen-team:136-158`).

**Qué NO es posible hoy sin humano.** Corregir cualquiera de las causas raíz: `AGENTS.md`, `GEMINI.md`, `CLAUDE.md`, `opencode.json`, `.kaizen/**` y `scripts/kaizen*` son rutas protegidas (L-4); tampoco push/PR (L-3), cambio de autonomía (ADR-0001 kaizenista) ni declarar vendido un producto `1.0.0` cuando el crate es `0.1.0-alpha.2`.

**Diagnóstico de gobernanza.** Conviven dos constituciones con autoridad solapada: la constitución técnica del producto (`CLAUDE.md`, 1.211 líneas / 32.292 bytes) y el framework Kaizen (`.kaizen/**`, `AGENTS.md`/`GEMINI.md`). No hay un árbitro escrito para cuando chocan. La consecuencia observable no es teórica: las reglas difieren sobre **dónde se registra un hallazgo**, sobre **qué flujo de trabajo manda** y sobre **qué significa "check en verde"**.

## 2. Hallazgos priorizados

### CRÍTICO C-1 — Dos reglas incompatibles sobre dónde se documentan bugs/deuda

- `CLAUDE.md:750` «Seguimiento en GitHub Issues (no en archivos del repositorio)»; `CLAUDE.md:769` prohíbe «crear nuevos archivos cuyo proposito sea documentar deuda, fallos, auditorias de problemas o "pendientes"».
- `.kaizen/security/SECURITY-RULES.md:33` (S-11) obliga a crear `.kaizen/loop/outbox/<nombre>.md` para **todo** hallazgo, «aunque lo corrijas tú». `.kaizen/loop/LOOP.md:39` (L-13) obliga a crear `docs/kaizen/journal/*.md`. `.kaizen/swarm/PROTOCOL.md:5-11` define `.kaizen/swarm/issues/<N>/` como sala de trabajo.
- `AGENTS.md:4,7` (idéntico en `GEMINI.md:4,7` y `CLAUDE.md:1205,1207`) ordena «seguir estrictamente» `.kaizen/RULES.md` y S-11. Resultado: el mismo agente recibe dos órdenes mutuamente excluyentes en el contexto de arranque.
- **Impacto:** riesgo real de que un hallazgo se silencie por elegir la constitución equivocada (S-10/S-11/K-11). Además, el repositorio ya contiene decenas de archivos en `.kaizen/loop/outbox/`, es decir, la práctica efectiva sigue a Kaizen, no a `CLAUDE.md`.
- **Acción (humano):** ADR de precedencia o eliminar una de las dos reglas. Requiere tocar rutas protegidas; bajo L-4 no lo hago yo.

### ALTO A-1 — `scripts/kaizen check` en verde no implica que el producto compile ni pase tests

- `CLAUDE.md:671-684` exige, antes de finalizar, `cargo fmt`, `cargo clippy`, `cargo test`, `cargo audit`, `cargo deny`, `cargo bench`.
- `.kaizen/config.env:2-4` configura `KZ_FMT_CMD="git diff --check"`, `KZ_LINT_CMD="bash -n ... && python3 -m py_compile ..."`, `KZ_TEST_CMD="bash tests/run.sh"`. `scripts/kaizen:72-78` solo ejecuta esas tres variables.
- `tests/run.sh:45-46` declara explícitamente que los checks se fuerzan con `AG_TEST_CMD` «para no depender de cargo, red ni del estado del repositorio».
- Ejecutado: `bash scripts/kaizen check` → `ok: formato / ok: lint / ok: tests / ... todo en verde`, rc=0, **sin invocar cargo**.
- **Impacto:** K-2 («no cerrar sin test/CI verde») y la frase de `AGENTS.md:4` («reporta el resultado real») pueden satisfacerse con un gate que no verifica el código Rust. El outbox `kaizen-test-cmd-inexistente.md` ya reportó la configuración rota en su momento; el desajuste de alcance entre la afirmación y el gate permanece.
- **Acción (humano):** declarar en el descriptor/charter qué cubre `kaizen check` y ejecutar la verificación Rust por separado; o reconfigurar `KZ_*_CMD` (ruta protegida, L-4).

### ALTO A-2 — `kaizen-team verify` en verde con 0 decisiones; 5 de 8 puertas de `FLUJOS.md` no implementadas

- Ejecutado: `bash scripts/kaizen-team verify inspeccion-estado-real` → verde, rc=0; `ls .../decisions/` → directorio vacío. `scripts/kaizen-team:143-151` itera sobre `DEC-*.md`; si no hay ninguno, no hay nada que validar.
- `.kaizen/team/FLUJOS.md:13-23` define 8 puertas (`intake`, `plan`, `squad`, `execute`, `review`, `decide`, `deliver`, `verify`). `scripts/kaizen-team:164-167` implementa solo 3 (`intake`, `decide`, `execute`). Las puertas de `plan` (contratos), `squad` (miembros activos), `review` (sin BLOCK), `deliver` (`kaizen check` verde) y `verify` (KPI mejoró/rollback) **no existen en el código**.
- **Impacto:** el KPI del charter («kaizen-team verify en verde») puede cumplirse sin evidencia; avanzar de etapa no comprueba vetos ni calidad.
- **Acción (humano):** pedir al orquestador/responsable que implemente las puertas en `scripts/kaizen-team` (L-4) o rebajar transparentemente la documentación a lo implementado.

### ALTO A-3 — `opencode.json` no carga las reglas de equipo que `RULES.md` declara canónicas

- `opencode.json:3-9` carga solo 5 archivos: `.kaizen/RULES.md`, `SECURITY-RULES.md`, `LOOP.md`, `swarm/ROLES.md`, `swarm/PROTOCOL.md`.
- `.kaizen/RULES.md:59` (K-14) manda regirse por `.kaizen/team/TEAM.md`, `COMUNICACION.md` y `FLUJOS.md`, y por `.kaizen/team/EVIDENCIA.md` vía `kaizen-team verify`. Los cuatro existen en disco pero **no están en la lista de instrucciones**; tampoco lo están `OWNER.md`, `.kaizen/org/CONSENSUS.md`, `CLAUDE.md` ni `AGENTS.md`.
- **Impacto:** un agente OpenCode que solo lee su configuración de arranque desconoce el protocolo de canales, acuses, vetos y evidencia. La comprobación `kaizen-team check` solo verifica que los archivos **existan** (`scripts/kaizen-team:203-213`), no que estén cargados.
- **Acción (humano):** añadir las rutas a `opencode.json` (L-4) o convertir `AGENTS.md` en puntero único.

### MEDIO M-1 — Duplicación literal de reglas de arranque

- `AGENTS.md:1-10` y `GEMINI.md:1-10` son byte-idénticos (`sha256sum` y `diff` rc=0). El mismo bloque se repite en `CLAUDE.md:1206-1211` (solo falta el encabezado `# Agentes del repositorio`).
- **Impacto:** tres copias divergentes esperando la primera edición; `CLAUDE.md` es 32 KB y carga reglas distintas (§4, §27, §29) que las copias cortas no mencionan.
- **Acción (humano):** una fuente canónica y dos archivos puntero; requiere L-4.

### MEDIO M-2 — Colisión de numeración de ADR y ADR citados que no existen en el repo

- Dos series independientes: `docs/adr/0001..0021` y `docs/kaizen/adr/0001..0010,0015`. Los números 0001, 0003, 0008, 0009 y 0011 existen en **ambas** con significados distintos (p. ej. `docs/adr/0003-bdfl-governance.md` vs `docs/kaizen/adr/0003-modelo-de-equipo-proactivo.md`; `docs/adr/0008-politica-de-idioma.md` vs `docs/kaizen/adr/0008-gobernanza-semantica-de-roles.md`).
- Referencias ambiguas/erróneas: `.kaizen/loop/LOOP.md:10` atribuye la autonomía 3 a ADR-0001 (kaizenista, correcto); `.kaizen/RULES.md:59` atribuye el límite humano de autonomía a ADR-0003, pero ese texto está en `docs/kaizen/adr/0001-autonomia-nivel-3.md:37-41` y en `0003-modelo-de-equipo-proactivo.md:37`; `.kaizen/swarm/ROSTER.md:3` atribuye el roster de 17 roles a «ADR-0001», que no existe con ese contenido en ninguna serie.
- La definición del rol `architect` cita ADR-0023 (gates de fusión), ADR-0024 (comunidad fuera del repo) y ADR-0025 (WhatsApp). `grep -rn 'ADR-002[345]'` encuentra solo dos menciones en documentos de proyecto, **ningún archivo ADR**; `docs/adr` llega a 0021 y `docs/kaizen/adr` a 0015.
- `docs/adr/README.md:43-44` salta de 0017 a 0019: omite `docs/adr/0018-reqwest-013-ring-provider.md`, que sí existe. La serie kaizenista salta de 0010 a 0015.
- **Impacto:** un ADR citado no puede verificarse en el repo; se incumple K-1 («nada de decisiones de arquitectura sin ADR») en la forma, aunque el contenido pueda vivir en la copia global de la comunidad (**no verificada**, ver §5).

### MEDIO M-3 — Reglas documentadas sin implementación equivalente

| Regla documentada | Implementación observada |
| --- | --- |
| `EVIDENCIA.md:26` REG-EV-05: revalidar fuentes trimestralmente; `EVIDENCIA.md:17` contempla estado `stale`. | `scripts/kaizen-team:14` (`source_ok`) solo busca la fila `| <id> |` y comprueba que contenga `| verified |`. No lee `retrieved`, no aplica `KT_EVIDENCE_TTL_DAYS=90` (declarado en `scripts/kaizen-team:8`) y no detecta `stale`. |
| `EVIDENCIA.md:32`: `verify` comprueba que el archivo/URL esté declarado y que el estado sea `verified`. | `scripts/kaizen-team:136-158` solo valida el `source_id` contra `SOURCES.md`; no valida URL, hash ni fecha de corte. |
| `COMUNICACION.md:9-24`: sobre con `correlation_id`, `channel`, `deadline`, `source_ids`, `reply_to`; `COMUNICACION.md:29-34`: canales `broadcast`/`direct`/`review`/`decision`/`alert`. | `scripts/kaizen-team:72,82` crea handoffs con `channel:"direct"` fijo y sin `correlation_id`/`deadline`/`reply_to`. El outbox `handoffs-sin-sobre.md` ya documentó el parche manual; el código sigue igual. |
| `COMUNICACION.md:41`: vetos `security`, `architecture`, `qa`, `compliance`, `scope`, `resource` bloquean el avance. | `scripts/kaizen-team` no tiene comando `veto`; `cmd_advance` (líneas 161-172) no comprueba vetos (ver A-2). |

### BAJO B-1 — `VERSION=1.0.0` vs producto `0.1.0-alpha.2`

- `VERSION:1` = `1.0.0`; `Cargo.toml:37` = `0.1.0-alpha.2`; `README.md:12,47,85,109` anuncian alpha.2.
- Contexto honesto: `scripts/kaizen-release:12,54` y `docs/kaizen/adr/0010-versionado-y-propagacion.md:11` muestran que `VERSION` es la versión de la **comunidad Kaizen**, no del producto; `docs/kaizen/journal/2026-11-22-kaizen-install-1720.md:7` registra que el framework se instaló desde otro repo con `VERSION 1.0.0`.
- No es, por tanto, una simple equivocación de versión: es **un archivo con dos significados posibles sin etiquetar en la raíz**. Ya está reportado en `.kaizen/loop/outbox/version-claim-drift.md` (`fingerprint: version-claim-drift`) y sigue abierto. No se duplica el hallazgo.

### BAJO B-2 — Tres flujos de trabajo documentados sin árbitro

- `CLAUDE.md:612-698` (6 etapas: comprensión → alcance → diseño → implementación → verificación → documentación); `.kaizen/RULES.md:27-31` (K-4: planear/hacer/verificar/actuar); `.kaizen/team/FLUJOS.md:7-23` (9 estados). Ningún documento dice cuál gobierna cuando un proyecto Kaizen y una change de producto se solapan. Consecuencia concreta: `CLAUDE.md:671-684` pide `cargo bench` antes de finalizar y `scripts/kaizen check` no lo ejecuta (A-1).

## 3. Afirmación documental vs realidad

| Afirmación documental | Fuente (ruta:línea) | Realidad verificada (comando) | Veredicto |
| --- | --- | --- | --- |
| «AGENTS.md y GEMINI.md son las instrucciones del repo» | `AGENTS.md:1-10`, `GEMINI.md:1-10` | `sha256sum`: mismo hash; `diff` rc=0 | Duplicado literal |
| «El cuerpo de reglas también vive en CLAUDE.md» | `CLAUDE.md:1204-1211` | `diff` contra `AGENTS.md`: solo falta el título | Duplicado parcial |
| «`opencode.json` carga la gobernanza aplicable» | `opencode.json:3-9` | 5 archivos cargados; faltan 4 documentos de `.kaizen/team/` + `CONSENSUS.md` | Incompleto |
| «Decisiones sin `source_ids` verificados están bloqueadas» | `EVIDENCIA.md:22,32`; `RULES.md:59` | Implementado para decisiones existentes (`scripts/kaizen-team:136-158`), pero hay 0 decisiones en este proyecto | Implementado, gate vacío |
| «`verify` en verde» (KPI del charter) | `FLUJOS.md:20`; `charter.md:5` | `verify rc=0` con `decisions/` vacío | Verde no informativo |
| «Sin BLOCK abierto se avanza de `review`» | `FLUJOS.md:19` | `cmd_advance` no comprueba BLOCK (`scripts/kaizen-team:164-167`) | No implementado |
| «Revalidar fuentes trimestralmente / estado `stale`» | `EVIDENCIA.md:17,26` | `source_ok` compara solo `| verified |`; TTL declarado pero no usado | No implementado |
| «Todo handoff lleva sobre y ack» | `COMUNICACION.md:9-23,39` | `cmd_handoff` fija `channel:"direct"`, omite `correlation_id`/`deadline`; ack sí existe (`cmd_ack:85-92`) | Parcialmente implementado |
| «Antes de finalizar ejecuta `scripts/kaizen check` y reporta el resultado real» | `AGENTS.md:4`, `RULES.md:30` | Ejecutado: rc=0; cubre `git diff --check`, `bash -n`, `tests/run.sh` (sin cargo) | Ejecutado; alcance limitado |
| «Antes de finalizar: cargo fmt/clippy/test/audit/deny/bench» | `CLAUDE.md:671-684` | Ninguno de esos comandos se ejecutó (no se invocó cargo en esta auditoría) | No verificado aquí |
| «Los bugs/deuda van a GitHub Issues, no a archivos del repo» | `CLAUDE.md:750,769` | S-11 (`SECURITY-RULES.md:33`) y L-13 (`LOOP.md:39`) exigen archivos; el repo tiene 37+ archivos en `.kaizen/loop/outbox/` | Contradicción |
| «ADR-0023/0024/0025 rigen fuses, instalación y WhatsApp» | definición del rol `architect`; menciones en `instalacion-rapida-releases/*.md` | No hay archivos ADR con esos números en `docs/adr/` ni en `docs/kaizen/adr/` | Citados sin archivo en repo |
| «Versión publicada alpha `0.1.0-alpha.2`» | `README.md:12,47`; `Cargo.toml:37` | Coincide; `VERSION:1` es la versión del framework Kaizen | Coherentemente distinto, sin etiquetar |

## 4. Qué hacer (propuestas, no ejecutadas)

1. **Decisión humana (bloqueante):** fijar precedencia entre `CLAUDE.md` y `.kaizen/**` para el registro de hallazgos (C-1) y para el flujo de trabajo (B-2). Vía ADR; toca rutas protegidas.
2. **Decisión humana:** consolidar `AGENTS.md`/`GEMINI.md`/`CLAUDE.md:1204-1211` en una fuente canónica y archivos puntero, y añadir a `opencode.json` los documentos de `.kaizen/team/` (M-1, A-3).
3. **Decisión humana:** implementar en `scripts/kaizen-team` las puertas ausentes, el TTL de fuentes y el sobre completo de comunicación (A-2, M-3); o documentar honestamente que no existen.
4. **Decisión humana:** nombrar los ADR con prefijo de serie (`PROD-000n` / `KZN-000n`) o crear los ADR-0023/24/25 citados; corregir el índice `docs/adr/README.md:43-44` (M-2).
5. **Sin humano no se puede:** tocar `.kaizen/**`, `scripts/kaizen*`, `AGENTS.md`, `GEMINI.md`, `CLAUDE.md`, `opencode.json` (L-4); push/PR (L-3); cambiar `KL_AUTONOMY` (ADR-0001 kaizenista); presentar el producto como 1.0.0.

## 5. No verificado / límites

- **PRs y comentarios:** no inspeccionados; competencia de la tarea `I3-prs-y-comentarios` (`analista-negocios`). No se usó `gh` (L-3).
- **Código duplicado:** no auditado; competencia de `I2-codigo-duplicado` (`maintainer-proactivo`).
- **Rust:** no se ejecutó `cargo fmt/clippy/test/audit/deny/bench`. Afirmar salud del código Rust estaría fuera de la evidencia recogida; el `ok: tests` de `kaizen check` se refiere a `tests/run.sh`, no a la suite Rust.
- **Copia global del framework** (`~/.local/share/kaizen-swarm/framework/`) y su definición de `architect`: **no consultada**. Los ADR-0023/24/25 podrían existir allí; en este repositorio no existen. No se instaló ni se escribió nada allí (ADR-0024 según la definición del rol, no verificada en repo).
- **Fuentes externas:** ninguna. `SOURCES.md` contiene 4 entradas en `pending` (PA-009, PA-012, PA-015, INT-002); ninguna se usó para esta auditoría.
- **Estado concurrente:** `state.json` se leyó al inicio de la sesión; otro agente puede haberlo actualizado después. `handoffs.jsonl` estaba vacío y la tarea figura como `assigned`, no `done`: este informe **no** marca la tarea como completada ni cambia de etapa (L-17).
- **Modificaciones realizadas:** solo este informe y dos outboxes S-11 nuevos (`i1-gates-verdes-sin-verificar-hechos.md`, `i1-gobernanza-duplicada-y-adrs-hueros.md`). No se editaron reglas, scripts ni código.
- **Nota de versionado:** los outboxes están excluidos por `.gitignore:52` (diseño S-11: el orquestador los sanea y publica). `git status --short` muestra únicamente `?? .kaizen/team/projects/inspeccion-estado-real/`; los hallazgos no se pierden, pero no entrarán en un commit directo.
