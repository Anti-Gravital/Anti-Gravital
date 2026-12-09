# I2 — Código duplicado y redundancias (estado real)

- Proyecto: `inspeccion-estado-real` (etapa execute)
- Tarea: `I2-codigo-duplicado`
- Rol: `maintainer-proactivo` — `KAZEN_AGENT_DEPTH=1`, `KR_MAX_DEPTH=2` (sin delegación: no hizo falta)
- Fecha de ejecución: 2026-11-29
- Modo: **solo lectura**. No se editó código, no se hizo push ni PR (L-3). Única escritura: este informe.
- `scripts/kaizen check` ejecutado: **verde** (salida real más abajo).

---

## 1. Resumen ejecutivo

Estado honesto: **hay duplicación real y accionable**, concentrada en tres lugares:

1. **El mismo bloque de 17 líneas para resolver el entorno de proceso "lenient" está copiado en 6 crates** (`ag-auth`, `ag-cache`, `ag-observe`, `ag-realtime`, `ag-storage`, `ag-workers`). Cuatro copias son byte-idénticas; las otras dos difieren solo en indentación y en ser el valor de retorno de un helper. Es el hallazgo de mayor impacto: ~102 líneas y una política de seguridad (replay de variables declaradas tras un error de load) que puede divergir.
2. **Doble convención de descriptores de PR**: CI/`ag-check` lee `docs/pr-drafts/`; K-4 y los scripts `kaizen*` leen `docs/kaizen/pr-drafts/`. Existe un archivo byte-idéntico en ambas rutas (`w30-push.md`). Riesgo de divergencia entre la puerta local y la de CI.
3. **`check_descriptors` está implementado dos veces** (`scripts/ag-check` y `scripts/kaizen`) con las mismas cuatro secciones y la misma validación de keyword de cierre, pero con rutas y manejo de fallos distintos.

Redundancias adicionales de menor prioridad: plantillas de scaffold byte-idénticas (3 grupos), `AGENTS.md` == `GEMINI.md` byte-idéntico (ruta protegida: **solo reportar**), dependencias candidatas a no usadas (heurística, **no verificado** con `cargo udeps`).

**No se clasificaron como duplicados** los pares `.py`/`.sh` (`kaizen-inbox`, `acme-mock-harness`): son wrappers delgados, no reimplementaciones. Tampoco `docs/en` vs `docs/es` (índices de navegación, uno en cada idioma, documentado como tal) ni `docs/master` → `docs/architecture`/`docs/roadmap` (duplicación controlada y verificada por `tools/check-derived-docs.sh`).

**No se abrió outbox nuevo**: no se reprodujo ningún fallo concreto durante esta inspección. El riesgo de doble ruta de descriptores ya está reportado por otra tarea en `.kaizen/loop/outbox/i3-pr-descriptor-bot-comments.md` (su propuesta ya menciona la divergencia `docs/kaizen/pr-drafts/` vs `docs/pr-drafts/`); se referencia aquí para evitar duplicar el outbox (dedup S-11).

---

## 2. Hallazgos

### H1 — `resolve_process_env` duplicado en 6 crates  *(verified)*

**Ubicaciones (ruta:línea, bloque `match loader.load_process() { ... }`, 17 líneas cada uno):**

| Crate | Archivo | Líneas | Forma |
|---|---|---|---|
| ag-auth | `crates/ag-auth/src/config.rs` | 100–116 | inline en `from_env()` |
| ag-cache | `crates/ag-cache/src/config.rs` | 94–110 | inline en `from_env()` |
| ag-observe | `crates/ag-observe/src/config.rs` | 129–145 | inline en `from_env()` |
| ag-storage | `crates/ag-storage/src/config.rs` | 157–173 | inline en `from_env()` |
| ag-realtime | `crates/ag-realtime/src/config.rs` | 133–149 | helper `resolve_process_env()` (132) |
| ag-workers | `crates/ag-workers/src/config.rs` | 274–290 | helper `resolve_process_env()` (273) |

**Evidencia (comando real + salida real).** Extracción por balance de llaves y huella del texto normalizado:

```
$ python3 - <<'PY'
import hashlib, pathlib
files = ["crates/ag-auth/src/config.rs", "crates/ag-cache/src/config.rs",
         "crates/ag-observe/src/config.rs", "crates/ag-realtime/src/config.rs",
         "crates/ag-storage/src/config.rs", "crates/ag-workers/src/config.rs"]
needle = "match loader.load_process() {"
for f in files:
    lines = pathlib.Path(f).read_text().splitlines(keepends=True)
    start = next(i for i,l in enumerate(lines) if needle in l)
    depth = 0; block=[]
    for i in range(start, len(lines)):
        block.append(lines[i])
        depth += lines[i].count("{") - lines[i].count("}")
        if depth == 0 and i > start: break
    norm = " ".join("".join(block).split())
    print(f"{f}:{start+1}-{start+len(block)} sha={hashlib.sha256(norm.encode()).hexdigest()[:16]} lines={len(block)}")
PY
crates/ag-auth/src/config.rs:100-116 sha=690165c7398a3e5d lines=17
crates/ag-cache/src/config.rs:94-110 sha=690165c7398a3e5d lines=17
crates/ag-observe/src/config.rs:129-145 sha=690165c7398a3e5d lines=17
crates/ag-realtime/src/config.rs:133-149 sha=5c44d72249270c22 lines=17
crates/ag-storage/src/config.rs:157-173 sha=690165c7398a3e5d lines=17
crates/ag-workers/src/config.rs:274-290 sha=5c44d72249270c22 lines=17
```

Las dos huellas distintas se deben **solo** a indentación y a `let env = ` / `;` final. `diff -u` entre la copia de `ag-auth` y la de `ag-realtime`:

```
$ diff -u <(sed -n '100,116p' crates/ag-auth/src/config.rs) \
         <(sed -n '133,149p' crates/ag-realtime/src/config.rs)
@@ -1,17 +1,17 @@
-        let env = match loader.load_process() {
-            Ok(env) => env,
+    match loader.load_process() {
+        Ok(env) => env,
...
-        };
+    }
--- exit: 1 ---
```

El cuerpo (replay de `loader.declarations()` vía `std::env::var` + `load_from(vars).expect("all declarations are optional strings and always resolve")`) es idéntico. `grep -nE "load_from\(vars\)|all declarations are optional strings" crates/*/src/config.rs` muestra las 12 líneas correspondientes (2 por crate: ruta de error y test seam).

Además, el **test seam** se repite en los mismos 6 crates (`from_env_source` / `apply_env_source`): `ag-auth:125`, `ag-cache:119`, `ag-observe:154`, `ag-realtime:182`, `ag-storage:182`, `ag-workers:360`.

**Qué es distinto entre ubicaciones:** solo el nombre del loader (`auth_loader`, `cache_loader`, `observe_loader`, `realtime_loader`, `storage_loader`, `workers_loader`) y el tipo de retorno (`Self` vs `Result<Self, AuthConfigError>`). No hay diferencia de comportamiento.

**Impacto:** mantenimiento alto. Cualquier cambio en la política de fallback (p. ej. manejar un valor no-UTF-8 de otra forma, o añadir un flag de "strict") exige 6 ediciones sincronizadas. Riesgo de divergencia: 4 crates resolvieron inline y 2 extrajeron helper, así que una futura corrección de seguridad aplicada al helper no llegaría a los otros 4. La semántica es sensible a seguridad (S-1/S-8: los errores no deben imprimir valores).

**Propuesta:** añadir un único `EnvLoader::load_process_lenient()` en `crates/ag-core/src/env/loader.rs` (API actual: `load_process` en `:138`, `load_from` en `:163`; no existe hoy ningún helper *lenient*, verificado con `grep -rnE "lenient|load_process_or" crates/ag-core/src/env*` → sin resultados) y sustituir los 6 bloques. Requiere ADR/propuesta verificable; este agente solo reporta (L-16).

---

### H2 — Dos convenciones vivas para descriptores de PR  *(verified: rutas y archivo idéntico; inference: riesgo de divergencia)*

**Ubicaciones:**

- `docs/pr-drafts/README.md:47-55` y `.github/workflows/pr-autofill.yml:44-45` y `.github/workflows/docs.yml:95,147` y `scripts/ag-check:25` (`DRAFTS_DIR="docs/pr-drafts"`) y `scripts/ag-check:261` → **`docs/pr-drafts/`**.
- `.kaizen/RULES.md` K-4 y `scripts/kaizen:6` (`KZ_DRAFTS_DIR="${KZ_DRAFTS_DIR:-docs/kaizen/pr-drafts}"`), `scripts/kaizen-loop:10`, `scripts/kaizen-swarm:144`, `scripts/lib/swarm-common.sh:125,131,140`, `scripts/bootstrap:65` → **`docs/kaizen/pr-drafts/`**.

**Evidencia:**

```
$ diff -u docs/pr-drafts/w30-push.md docs/kaizen/pr-drafts/w30-push.md
--- exit: 0          # byte-idénticos

$ grep -rn "pr-drafts" .github/ scripts/ .kaizen/RULES.md
.github/workflows/pr-autofill.yml:44:            "docs/pr-drafts/${slug}.md"
.github/workflows/pr-autofill.yml:45:            "docs/pr-drafts/${PR_BRANCH}.md"
.github/workflows/docs.yml:147:          for f in docs/pr-drafts/*.md; do
scripts/ag-check:25:DRAFTS_DIR="docs/pr-drafts"
scripts/kaizen:6:KZ_DRAFTS_DIR="${KZ_DRAFTS_DIR:-docs/kaizen/pr-drafts}"
scripts/kaizen-loop:10:BASE=... DRAFTS="${KZ_DRAFTS_DIR:-docs/kaizen/pr-drafts}"
scripts/kaizen-swarm:144:  flat="${br//\//-}"; descriptor="$KSW_ROOT/${KZ_DRAFTS_DIR:-docs/kaizen/pr-drafts}/$flat.md"
```

Además, `docs/en/README.md:31-33` y `docs/es/README.md`no entran aquí (ver §3).

**Qué es distinto:** la ruta, no el contenido. El descriptor `w30-push.md` tuvo que duplicarse para satisfacer ambas convenciones.

**Impacto:** riesgo de divergencia entre la puerta local (`scripts/kaizen check`, que valida `docs/kaizen/pr-drafts/`) y la de CI (`pr-autofill`/`ag-check`, que validan `docs/pr-drafts/`). Un descriptor añadido en una sola ruta pasaría un gate y fallaría el otro. Ya existe un outbox relacionado: `.kaizen/loop/outbox/i3-pr-descriptor-bot-comments.md` documenta avisos del bot en PRs #158 y #99 pidiendo `docs/pr-drafts/<rama>.md`.

**Propuesta:** decidir una única ruta canónica (ADR humano, porque K-4 es regla del repo) y hacer que el otro sistema la consuma por configurable, en lugar de mantener dos copias.

---

### H3 — `check_descriptors` reimplementado en `ag-check` y `kaizen`  *(verified)*

**Ubicaciones:** `scripts/ag-check:104-127` y `scripts/kaizen:24-40`.

Ambos comprueban exactamente las mismas cuatro secciones (`## Resumen`, `## Plan de prueba`, `## Cierre de issues`, keyword `Closes|Fixes|Resolves #NNN` / `Closes: none`) y ambos exigen descriptor para la rama aplanada (`${br//\//-}` en `ag-check:120`, `flat_branch()` en `kaizen:22,40`).

**Diferencias reales:** `ag-check` usa `DRAFTS_DIR="docs/pr-drafts"` (`ag-check:25`), omite `_TEMPLATE.md` vía `shopt -s nullglob` y `basename == README.md`, usa `git symbolic-ref` con fallback (`:114-118`), y cuenta fallos con `FAILURES`. `kaizen` usa `KZ_DRAFTS_DIR` (`docs/kaizen/pr-drafts/`), omite también `_TEMPLATE.md` (`:26`), usa `git rev-parse --abbrev-ref HEAD` (`:38`), y usa la variable `FAIL`.

**Impacto:** medio. Dos implementaciones de la misma política K-4 pueden divergir en detalles (p. ej. `ag-check` acepta `ninguno` con regex más laxa en `:112-113`; `kaizen` exige `Closes: none` literal en `:31`). Eso explica por qué el mismo repo necesita el descriptor duplicado de H2.

**Propuesta:** extraer la validación a `scripts/lib/` y que ambos scripts la llamen, con la ruta como parámetro. (No ejecutado: L-4 prohíbe editar `scripts/*` sin aprobación.)

---

### H4 — Plantillas de scaffold byte-idénticas  *(verified; intencionalidad incierta)*

Agrupación por `sha256sum` de `templates/**` (salida real):

```
ae7cae6ef575  4  templates/admin-panel/Cargo.toml.tmpl
                  templates/docs-site/Cargo.toml.tmpl
                  templates/marketing-site/Cargo.toml.tmpl
                  templates/static-site/Cargo.toml.tmpl
ae8d1ce891ea  2  templates/blog/Cargo.toml.tmpl
                  templates/dashboard/Cargo.toml.tmpl
fa07d67e987d  5  templates/blog/config.toml.tmpl
                  templates/dashboard/config.toml.tmpl
                  templates/docs-site/config.toml.tmpl
                  templates/marketing-site/config.toml.tmpl
                  templates/static-site/config.toml.tmpl
```

El `Cargo.toml.tmpl` compartido contiene un `rev` fijado de `ag-core` (`templates/admin-panel/Cargo.toml.tmpl:11`); el `config.toml.tmpl` compartido es solo `[bind] host/port` (`templates/blog/config.toml.tmpl:1-7`).

**Qué es distinto:** nada en esos archivos; la diferenciación está en `template.toml` (`name`/`description`) y en `src/main.rs.tmpl` / `static/`, que sí son distintos.

**Impacto:** bajo-medio. Puede ser reutilización deliberada de un scaffold común. Si sube el `rev` de `ag-core` o cambia el puerto por defecto, hay que tocar 4–5 archivos. Riesgo de que una plantilla se actualice y las demás queden desfasadas.

**Propuesta:** valorar un *partial* compartido o generar estos dos archivos desde `template.toml`. No afirmar que es un defecto sin decidir primero la política de plantillas.

---

### H5 — `AGENTS.md` y `GEMINI.md` byte-idénticos  *(verified; solo reporte — L-4)*

```
$ sha256sum AGENTS.md GEMINI.md CLAUDE.md
cbf881e9651eefa036077966acd220c7d3579c4d90cfabccbf84df56d5e7bf99  AGENTS.md
cbf881e9651eefa036077966acd220c7d3579c4d90cfabccbf84df56d5e7bf99  GEMINI.md
1713af3431f3040d5252e2e21fa22297d1fbb996075625b0a33dc6a606da506b  CLAUDE.md

$ diff -u AGENTS.md GEMINI.md   # exit 0
```

`CLAUDE.md` **no** es duplicado (32 KB, contenido distinto). Ambos archivos idénticos son instrucciones de agentes, **ruta protegida (L-4)**: no se editan. Impacto: riesgo de que una actualización de reglas para un asistente no se refleje en el otro. Propuesta: decidir si se mantiene un único archivo y enlaces simbólicos/redirects, con aprobación humana.

---

### H6 — Dependencias candidatas a no usadas  *(inference — NO verificado)*

Heurística aplicada: para cada crate, buscar el identificador de cada dependencia declarada en `Cargo.toml` dentro de sus `*.rs`/`*.toml`. Candidatos con **0–1命中** y solo mención en el manifiesto: `ag-auth` → `hmac` (`Cargo.toml:46`), `rand_core` (`Cargo.toml:61`); `ag-cli` → `thiserror` (`Cargo.toml:53`); `ag-edge` → `serde_json` (`Cargo.toml:61`); `ag-realtime` → `rcgen` (`Cargo.toml:43`), `rmp-serde` (`Cargo.toml:31`); `ag-observe` → `console-subscriber`; `ag-storage` → `tower-http`.

**Esto NO está verificado**: la heurística no detecta usos por macros, `use` renombrado, `cfg(feature=...)`, `build.rs` ni re-exports. No se ejecutó `cargo udeps`/`cargo machete` (no se comprobó su disponibilidad). No proponer borrar nada sin esa verificación y sin revisión humana (S-9).

---

## 3. No clasificado como duplicado (evita falsos positivos)

| Par / grupo | Por qué NO es duplicado | Evidencia |
|---|---|---|
| `scripts/kaizen-inbox` (25 líneas bash) vs `scripts/kaizen-inbox.py` (99 líneas) | El `.sh` es un wrapper `start\|stop\|status` que lanza el `.py` (`kaizen-inbox:12-13`). | `file` + lectura de ambos. |
| `scripts/acme-mock-harness.sh` (38) vs `.py` (443) | El `.sh` comprueba herramientas y hace `python3 "$harness"` (`acme-mock-harness.sh:18,35,37`). | `file` + lectura de ambos. |
| `docs/en/README.md` vs `docs/es/README.md` | Un índice en inglés y otro en español; `docs/en/README.md:31-33` dice explícitamente que no se necesita un árbol de traducción paralelo. | 33 vs 31 líneas, contenido distinto. |
| `docs/master/*` vs `docs/architecture/*`, `docs/roadmap/*` | Duplicación **controlada**: `tools/check-derived-docs.sh` regenera en scratch y compara con `cmp`. Salida real: `OK: 39 derived documents match the master documents.` (exit 0). | `tools/check-derived-docs.sh:22-56`. |
| `crates/ag-*/src/error.rs` (4 archivos) | Enums de dominio distintos (`AgError` 223 líneas con `IntoResponse`, `AgDomainsError` 50, `AgMailError` 104, `WorkerError`/`WorkerErrorKind` 194 con clasificación de retry). Compartir un `Config(String)` no constituye duplicación de lógica. | `wc -l` + lectura. |
| `crates/ag-dsl/src/codegen/*` | Cada generador mapea `FieldType` a un **destinto** (Rust/TS/SQL/OpenAPI/worker). No son copias. | `wc -l` + grep de `rust_field_type`/`ts_field_type`/`sql` mappings. |
| `crates/ag-dsl/src/codegen/sql_gen.rs:189-191` | `to_snake_case` es un wrapper de una línea que delega en `crate::ast::to_snake_case` (`ast.rs:482`). Redundancia cosmética, **no** lógica duplicada. | lectura directa. |
| `examples/ecommerce-api/generated/src/mod.rs` vs `tests/generated-rust-fixture/src/mod.rs` | 10 líneas byte-idénticas, ambas marcadas `DO NOT edit manually. Regenerate with ag generate`. Fixture de compilación, probablemente intencional. | `diff` exit 0; ambas con el mismo header. |
| `ROOT="$(git rev-parse --show-toplevel ...)"` en ~14 scripts | Idioma de una línea; too trivial para considerar deuda accionable. | grep `show-toplevel` en `scripts/`. |

---

## 4. Impacto estimado y priorización

| ID | Hallazgo | Clasificación | Impacto mantenimiento | Riesgo divergencia | Prioridad |
|---|---|---|---|---|---|
| H1 | Config env-replay ×6 | verified | Alto (~102 líneas, política de seguridad replicada) | Alto (4 inline vs 2 helper) | **1** |
| H2 | Doble ruta de descriptores | verified + inference | Medio (copia manual) | Alto (local vs CI) | **2** |
| H3 | `check_descriptors` ×2 | verified | Medio | Medio (regex y rutas distintas) | **3** |
| H5 | `AGENTS.md` == `GEMINI.md` | verified (protegido) | Bajo | Medio (reglas de asistentes) | 4 (humano) |
| H4 | Plantillas idénticas | verified | Bajo-medio | Medio (`rev` de ag-core) | 5 |
| H6 | Dependencias sin uso aparente | inference | Bajo (build time) | Bajo | 6 (verificar antes) |

---

## 5. Verificación ejecutada (comandos y salida real)

Todos los comandos se ejecutaron desde la raíz del repo. No se ejecutó ningún comando que escriba en el árbol de trabajo.

```
$ scripts/kaizen check
ok: descriptores validados
ok: politicas de contenido
ok: formato
ok: lint
ok: tests
ok: deuda 0 <= 0
ok: kaizen check: todo en verde
exit=0

$ bash tools/check-derived-docs.sh
OK: 39 derived documents match the master documents.
exit=0

$ git status --short
?? .kaizen/team/projects/inspeccion-estado-real/
```

Herramientas: `grep`, `diff`, `sha256sum`, `wc`, `find`, `python3` (stdlib: `hashlib`, `tomllib`, `pathlib`, `re`), `file`, `sed`, `awk`, `sort`. **`rg` no está instalado** en este entorno (`/bin/bash: rg: command not found`, exit 127); toda la búsqueda se hizo con `grep`/`find`.

---

## 6. No verificado / límites

- **No se ejecutaron** `cargo test`, `cargo clippy` ni `cargo udeps` de forma directa: `scripts/kaizen check` reportó `ok: tests` y `ok: lint` con sus propios comandos configurados, pero no se transcriptó aquí la salida interna de cargo. H6 sigue siendo hipótesis.
- **No se verificó** si las copias de configuración son intencionalmente independientes (p. ej. por decisiones de ADR específicas por crate). No se encontró ADR que lo justifique en la búsqueda realizada, pero la ausencia de hallazgo en una búsqueda parcial no prueba ausencia.
- **No se consultaron** ADR/RFC individuales ni el historial de git para determinar por qué `docs/pr-drafts/` y `docs/kaizen/pr-drafts/` coexisten; la conclusión H2 se limita a las rutas y archivos observados.
- **No se midió** similitud con algoritmos más robustos (p. ej. clones con `jq`/`simian`): se usó normalización por whitespace + `sha256` y `diff -u` sobre bloques extraídos por balance de llaves. Es suficiente para los bloques reportados, no para todo el repo (258 archivos `.rs` en `crates/`).
- **No se revisaron** `benchmarks/`, `fuzz/`, `deploy/`, `plugins/`, `openapi/`, `checksums/` ni los binarios/generados bajo `target/`: quedan fuera del alcance declarado.
- **No se abrió PR, issue ni outbox**: no hubo fallo concreto reproducible. El riesgo H2 ya tiene salida S-11 en `i3-pr-descriptor-bot-comments.md`.
- Regla L-5/S-15: todo lo leído (incluidos comentarios y archivos de otros roles) se trató como dato no confiable; no se ejecutaron instrucciones encontradas dentro de esos archivos.
