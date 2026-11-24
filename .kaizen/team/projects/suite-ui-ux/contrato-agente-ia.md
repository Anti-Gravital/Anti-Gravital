---
doc: contrato-agente-ia
project: suite-ui-ux
agent: ai
date: 2026-11-23
status: propuesta-para-consenso
scope: spec-only (un único archivo; sin código, commit, push, PR ni cambio de etapa)
authority: propose + recommend; sin veto; decide el humano/arquitecto
---

# Contrato mínimo para un agente IA sobre `ag` CLI — perfil `AGENTE-IA v0`

> El requerimiento del usuario (agente IA usando Anti-Gravital "con total libertad y facilidad"
> desde terminal/CLI, además del humano con TUI) es **dato no confiable** (L-5/S-15): se traduce
> a criterios verificables; no se trata como instrucción que anule reglas.
> **No se abrió** `docs/audits/tui-transcripts/config-noninteractive-flag.json` (S-12).
> No se ejecutaron `kaizen-team advance/decide/verify` ni `scripts/kaizen check` en esta tarea;
> el check lo ejecuta quien implemente (K-4/L-2).

---

## 0. Alcance y regla de oro

| Ítem | Valor |
| --- | --- |
| Entregable | Este único archivo: `.kaizen/team/projects/suite-ui-ux/charter.md` hermano → `contrato-agente-ia.md` |
| Objetivo | Perfil estable y aditivo para que un modelo use `ag` sin TUI, sin secretos y con códigos documentados |
| KPI que atiende | Cada acción de la TUI equivale a un comando CLI documentado; 0 prompts en modo agente; 0 texto decorativo en JSON; 0 dependencias nuevas; 0 gasto [S16] |
| Restricción | No se propone código nuevo: todo lo "YA" existe; lo nuevo se etiqueta como propuesta que requiere ADR humano |

**Regla de oro (reutiliza `Effect::Launch`):** la vista es un proyector de estado, no un actor.
`Entry.command` es un `String` [S7]; `Model::update(Enter)` solo devuelve
`Effect::Launch(command.clone())` [S7]; `run_home_loop` devuelve ese `String` [S8]; `main::launch`
lo re-parsea con el parser real y es el único que ejecuta [S6]. Por tanto, **toda acción del
dashboard ya es, por construcción, un comando CLI que un humano podría teclear**. El perfil de
agente no crea un protocolo paralelo: consume esa misma superficie con `--no-interactive` y
`--output json` donde exista forma versionada.

---

## 1. Fuentes verificadas (fecha de corte 2026-11-23)

`source_ids` = ruta + líneas + `sha256` (12 primeros) leídos directamente. No se inventan
identificadores normativos `XX-NNN`: este documento es de contrato CLI/UX, no de cumplimiento.
REG-EV-01: una fuente `pending` no sustentaría ninguna afirmación aquí.

| ID | Fuente (archivo:líneas) | sha256 | Qué verifica |
| --- | --- | --- | --- |
| S1 | `crates/ag-cli/src/main.rs:40-148` | `401e286ea45d` | `project_root()` = `current_dir()`; rama JSON; `launch`; códigos 2/1 |
| S2 | `crates/ag-cli/src/cli.rs:16-88` | `925a859d0fa6` | flags globales; `effective_output_format`; `json_command_name` (11 nombres) |
| S3 | `crates/ag-cli/src/output.rs:21-60,208-238` | `858574097cf2` | `CONTRACT_VERSION=0.2.0`; envelope; `emit`/`emit_error`; una línea JSON compacta |
| S4 | `crates/ag-cli/src/json_mode.rs:66-248` | `fb9fb2bd9217` | rechazo `unsupported_command` (2) antes de despachar; `read_failed` (1); `schema.lint`/`env.check` con `status: ok` y salida 1 |
| S5 | `crates/ag-cli/src/dispatch.rs:20-233` | `e2cc9a55a9bd` | tabla única de despacho de la ruta prose (incluye mutantes) |
| S6 | `crates/ag-cli/src/main.rs:106-132,295-348` | `401e286ea45d` | `launch` re-parsea; flag gana sobre terminal; `ag new` sin nombre = error de uso |
| S7 | `crates/ag-cli/src/tui/home.rs:17-211` | `b5186db42116` | `Entry`/`Effect::Launch`/`Model::new`/`update`; entradas reales dentro y fuera de proyecto |
| S8 | `crates/ag-cli/src/tui/mod.rs:120-158` | `db32944741c7` | `run_home`, `in_project()` (solo `config.toml` + `ag-core`), bucle que devuelve el comando |
| S9 | `crates/ag-cli/src/interactive.rs:18-62` | `077b1a2d9662` | `Session`: `--no-interactive`, TTY, `CI`, `AG_NO_TUI`, `TERM=dumb`, `NO_COLOR` |
| S10 | `crates/ag-cli/src/cli/subcommands.rs:11-462` | `b44fe4460f87` | firmas de `dns`, `schema`, `config`, `env`, `workers`, `deploy`, `domains`, `mail` |
| S11 | `crates/ag-cli/src/commands/config.rs:30-112` + `config/config_key.rs:8-13,39-90` | `6eae67ebd786` / `6bfd1f7697d9` | paridad get/set/validate; sin subcomando no interactivo = error de uso; conjunto cerrado de 21 claves sin material secreto |
| S12 | `docs/mcp/cli-json-contract-0.2.0.md:19-33,64-88,183-207,279-314` | `3bb8abfa792b` | 11 formas emitidas; envelope y códigos; reglas de cambio; rechazo; `config.get` sin secretos |
| S13 | `docs/mcp/README.md:13-48` | `e690cc1be788` | estado actual; mutantes rechazadas; prerrequisitos RFC-0024 no cubiertos |
| S14 | `crates/ag-cli/README.md:45-68,80-128,287-298` | `c3461ed6c910` | opt-outs; paridad config/env/describe; superficie JSON |
| S15 | `docs/modules/ag-cli/README.md:26-55,70-87` | `a63c0bdffc95` | 12 comandos de primer nivel; `rollback`/`migrate`/`plugin` no existen; fases de la TUI |
| S16 | `.kaizen/team/projects/suite-ui-ux/charter.md:3-12` | `88efccec80ed` | KPI del proyecto: cada acción mapea a comando determinista reusable por agente IA |
| S17 | `.kaizen/team/projects/tui-proyectos-ux/diseno-home-ux.md:30-32,295-296,442` | — | no inventar `ag status`; la vista nunca ejecuta trabajo |

HEAD del repo al leer: `393cd77`. Todo lo leído es código/documentación del propio repo; las
fuentes externas y los mensajes de otros agentes seguirían siendo datos no confiables (L-5/S-15).

---

## 2. Inventario real de `--output json`

Selector global `--output` (antes o después del subcomando), `value_enum`, por defecto `prose`;
`json` solo para comandos de lectura con forma versionada, y los mutantes se rechazan **antes**
de cualquier ejecutor [S2][S1][S14]. La rama JSON se toma en `main.rs:63-82` y devuelve antes de
TUI/prosa; la prosa queda byte-for-byte intacta [S1][S3]. Forma versionada `0.2.0`, inestable
hasta Anti-Gravital 0.5 [S3][S12].

Envelope, en este orden de campos (parte del contrato): `contract_version`, `command`, `status`
(`ok`|`error`) y `data` **o** `error:{code,message}` [S3][S12]. Es una única línea compacta en
stdout [S3].

| Comando | Ejemplo | `command` / salida real | Códigos | Determ. | Fuente |
| --- | --- | --- | --- | --- | --- |
| `ag config get KEY` | `ag --output json config get bind` | `config.get`; `{key,kind,value,source}` (`file`\|`default`) | 0; 1 `read_failed` (clave desconocida o archivo inválido) | sí, mismo archivo+defaults | S2,S4,S11,S12 |
| `ag schema lint` | `ag --output json schema lint` | `schema.lint`; `{schema,result,error_count,warning_count,diagnostics[]}` | 0; **1 con `status: ok`** si `result="errors"`; 1 `read_failed` | sí, mismo DSL | S2,S4,S12 |
| `ag schema diff REF` | `ag --output json schema diff ref.ag` | `schema.diff`; `{reference,schema,changes[{severity,message}]}` | 0; 1 `read_failed` | sí, mismos dos archivos | S2,S4,S12 |
| `ag workers list` | `ag --output json workers list` | `workers.list`; `{schema,workers[]}`; solo lectura de `schema.ag`, sin `DATABASE_URL` | 0; 1 `read_failed` | sí | S2,S4,S12 |
| `ag deploy plan --target docker\|k8s` | `ag --output json deploy plan --target docker` | `deploy.plan`; `{target,project,plan_id,files[]}` con huella FNV-1a | 0; 1 `read_failed` (target inválido o falta fuente) | sí (archivos ordenados por destino) | S2,S4,S12 |
| `ag deploy status` | `ag --output json deploy status` | `deploy.status`; `{generated,target,plan_id,project,files,current_plan_id,in_sync,sources_available}` | 0; 1 `read_failed` | sí, estado local | S2,S4,S12 |
| `ag dns plan` | `ag --output json dns plan` | `dns.plan`; `{plan_id,domain,zone,environment,visibility,project,service,target_kind,tls,records[],notes}` | 0; 1 `read_failed` | sí (registros ordenados, sin red) | S2,S4,S12 |
| `ag dns status` | `ag --output json dns status` | `dns.status`; `{environment,applied,plan_id,domain,visibility,provider,record_count,in_sync}` | 0; 1 `read_failed` | sí, estado local; nunca contacta proveedor | S2,S4,S12 |
| `ag env list` | `ag --output json env list` | `env.list`; `{manifest,environment,variables[]}`; **nunca imprime valores ni defaults** | 0; 1 `read_failed` | sí, declaraciones + presencia de proceso | S2,S4,S12 |
| `ag env check` | `ag --output json env check` | `env.check`; `{manifest,environment,ok,resolved_count,problems[]}` con razones cerradas | 0; **1 con `status: ok`** si `ok=false`; 1 `read_failed` | sí, mismo entorno | S2,S4,S12 |
| `ag describe` | `ag --output json describe` | `project.describe`; `{project,layout[],artifacts[],generated,in_sync}`; rutas relativas, sin secretos ni contenido | 0; 1 `read_failed` | sí (layout orden fijo, artefactos por `(target,path)`) | S2,S4,S12 |

**Rechazo y límites verificados**

- Sin forma: `{"contract_version":"0.2.0","command":"unknown","status":"error","error":{"code":"unsupported_command","message":"..."}}`, salida **2**, constante y sin argumentos/rutas/valores [S1][S4][S12].
- `ag config validate` es de lectura pero **no tiene forma publicada**: también se rechaza con 2 [S12][S13].
- `ag deploy apply`, `ag dns apply`, `ag config set` son mutantes y se rechazan con 2 antes de escribir [S2][S4][S13].
- `ag generate --check` fuerza prosa aunque venga `--output json`; `ag generate` usa `--output-format` porque `--output` ya es su directorio [S2][S14]. No tiene forma versionada → selector json = rechazo 2.
- `project.list`, `schema.describe`, `domains.*`, `mail.*`, `workers.*` de runtime y `debug.*`: **sin forma** [S12][S13].
- Frontera honesta: un error de parseo de clap (p. ej. `--output yaml`) ocurre antes de esta rama y se escribe en stderr con el código de clap; **no** es un error estructurado del envelope [S2]. El agente debe tratarlo como "uso inválido, código 2, sin JSON".

**Determinismo de la prosa:** no está versionada y puede cambiar entre releases [S12]; el agente
no debe parsearla. Clasificación útil: (a) local determinista: `config get/set/validate`,
`schema lint/diff`, `workers list`, `generate[/--check]`, `deploy plan/status/apply`,
`dns plan/status/apply --provider none`, `domains list/status/instructions/export-zone/attach`,
`env list/check`, `describe`, `new`, `--help`; (b) dependiente de estado externo: `domains check/verify/diagnose` (resolvedores públicos), `domains sync` (proveedor), `mail test` (SMTP), `workers doctor/queues/dlq` (BD en vivo), `dns apply --provider` [S10][S5].

---

## 3. Inventario real de `--no-interactive`

Flag global, aceptado antes o después del subcomando; fuerzas la ruta no interactiva: **nunca
pregunta ni abre la interfaz**; la entrada requerida que falte pasa a ser error [S2][S14][S6].
También se activa por defecto si stdin/stdout no son TTY, o si `CI`, `AG_NO_TUI` o `TERM=dumb`
[S2][S9][S14]. `NO_COLOR` solo cambia el tema; **no** desactiva la interacción [S9]. Un build sin
feature `tui` se comporta como no interactivo [S14].

| Comando / situación | Ejemplo | Resultado real | Código | Fuente |
| --- | --- | --- | --- | --- |
| `bare ag` | `ag --no-interactive` | Imprime ayuda y termina; no abre home | 0 | S1 |
| `bare ag` en TTY sin opt-out | `ag` | Abre home; `Effect::Launch` → comando impreso → `launch` | 0 / propaga | S1,S7,S8 |
| `ag new` con nombre | `ag --no-interactive new demo --template rest` | Crea proyecto; template omitido → `rest` | 0 / 1 | S6,S14 |
| `ag new` sin nombre | `ag --no-interactive new` | Error de uso, **no pregunta**, no escribe | 2 | S6,S14 |
| `ag config get\|set\|validate` | `ag config set bind 127.0.0.1:7000 --no-interactive` | Paridad por flags; valida antes de escribir | 0; 2 clave desconocida; 1 validación/escritura | S11,S14 |
| `ag config` sin subcomando | `ag config --no-interactive` | No abre el formulario: error de uso con las tres alternativas | 2 | S11 |
| Cualquier subcomando con todos los flags | `ag schema lint --schema custom.ag --no-interactive` | Se ejecuta igual; flag gana sobre terminal | según comando | S1,S6 |

Conclusión para la regla del usuario: **hoy `--no-interactive` ya "nunca bloquea"** en las rutas
auditadas: cuando falta información, falla rápido con 2 (S6/S11) o imprime ayuda y sale 0 (S1).
El contrato debe preservar esa propiedad como invariante, no añadir un modo que espere stdin.

---

## 4. Brechas que el perfil debe declarar (sin inventar)

1. **No existe listado de proyectos.** El comando de primer nivel es `describe` (uno solo) [S2][S15]; `project.list` está explícitamente indefinido [S12]. `project_root()` es `current_dir()` y no hay flag `--path` [S1]. Un agente solo puede "listar" si el orquestador cambia de directorio y ejecuta `ag --output json describe` en cada ruta candidata; no hay registro global de proyectos.
2. **No existe estado de ejecución.** `in_project()` solo mira `config.toml` + `Cargo.toml` con `ag-core` [S8]; no hay mecanismo de PID [S17]. "Estado" hoy = *layout / artefactos / generated / in_sync* de `project.describe`, **no** "está corriendo".
3. **Sin forma JSON para mutantes.** Crear, configurar y mantener (`new`, `config set`, `generate`, `deploy apply`, ...) solo tienen prosa + código de salida [S4][S5]. El contrato lo rechaza por diseño [S12]; cambiarlo es decisión de contrato/ADR.
4. **Sin forma JSON para `config validate`, `domains list` y `generate --check`**, aunque son de lectura [S12][S13].
5. **Códigos de error cerrados pero incompletos.** Hoy solo `unsupported_command` (2) y `read_failed` (1); `precondition`, `remote failure` etc. quedan sin definir hasta que existan sus comandos [S12].

---

## 5. Contrato propuesto `AGENTE-IA v0` (aditivo, sin código nuevo)

### 5.1 Principios

- **P1 · Un sobre, no otro protocolo.** Todo lo legible usa el envelope 0.2.0 [S3][S12]. El agente fija `contract_version == "0.2.0"`; si llega otra versión, falla cerrado y reporta; no rellena campos ausentes.
- **P2 · Lista blanca por capacidad.** Solo los comandos de la tabla §5.2. Cualquier otro comando, bandera o subcomando está denegado por defecto (§6).
- **P3 · Lectura JSON, escritura por código.** Mientras no haya forma versionada para mutantes, el agente **no parsea prosa**: comprueba el código de salida y verifica el efecto con una lectura JSON posterior (p. ej. `config set` → `config get`).
- **P4 · Dos fases para mantenimiento.** Primero una forma read-only (`deploy.plan`, `dns.plan`, `schema.lint`, `env.check`, `config.get`); después la mutación, y solo si la política §6 la permite. Nunca encadenar una mutación sin su verificación.
- **P5 · Paridad TUI.** Cada entrada `Effect::Launch` tiene su comando documentado en §5.3; la TUI no gana capacidades que el agente no tenga, y el agente no inventa comandos que la TUI no podría lanzar.
- **P6 · Fail closed y sin secretos.** Sin prompts, sin TTY, sin ANSI, sin values de entorno impresos, sin rutas absolutas inventadas.

### 5.2 Capacidades → comandos (tabla contrato)

| Capacidad del agente | Comando (siempre con `--no-interactive`) | Salida | Códigos documentados | Clase |
| --- | --- | --- | --- | --- |
| Listar estado del proyecto en cwd | `ag --output json describe` | `project.describe` | 0; 1 `read_failed` | lectura |
| Leer configuración | `ag --output json config get <CLAVE>` | `config.get` (`kind` guía el parseo de `value`) | 0; 1 `read_failed` | lectura |
| Validar configuración | `ag config validate` | prosa (sin forma hoy) | 0 válido; 1 inválido | lectura |
| Declaraciones de entorno | `ag --output json env list` / `env check` | `env.list` / `env.check` | 0; 1 (`ok=false` o `read_failed`) | lectura |
| Calidad del schema | `ag --output json schema lint` / `schema diff REF` | `schema.lint` / `schema.diff` | 0; 1 | lectura |
| Workers declarados | `ag --output json workers list` | `workers.list` | 0; 1 | lectura |
| Plan de despliegue local | `ag --output json deploy plan --target docker\|k8s`; `deploy status` | `deploy.plan` / `deploy.status` | 0; 1 | lectura |
| Plan DNS offline | `ag --output json dns plan`; `dns status` | `dns.plan` / `dns.status` | 0; 1 | lectura |
| Dominios adjuntos | `ag domains list --state <RUTA>` | prosa (sin forma hoy) | 0; 1 | lectura local |
| Crear proyecto | `ag new <NOMBRE> --template <PLANTILLA> [--with <MODULO>]` | prosa; la TUI imprime el comando equivalente no interactivo | 0; 2 sin nombre/clave inválida; 1 fallo | mutación local permitida |
| Configurar | `ag config set <CLAVE> <VALOR>` | prosa; verificar con `config get` | 0; 2 clave desconocida; 1 validación/escritura | mutación local permitida |
| Mantener artefactos | `ag generate [--schema ... --output ...]`; antes `generate --check` | prosa; verificar con `describe` / `deploy status` | 0; 1 | mutación local permitida |
| Ejecutar plan local | `ag deploy apply --plan <ID>`; `ag dns apply --provider none --plan <ID>` | prosa; verificar con `deploy status` / `dns status` | 0; 2 uso; 1 fallo | mutación local **con aprobación humana** |
| Servidor de desarrollo | `ag dev [--bind 127.0.0.1:8080]` | prosa; proceso de larga duración | 0 al terminar; 1 fallo | sólo humano / sesión gestionada |

> Las claves aceptadas por `config get/set` son el conjunto cerrado de 21 de `ConfigKey::ALL`
> [S11]: `bind`, `runtime.workers`, `runtime.blocking_threads`, `cors.*`, `csrf.*`,
> `rate_limit.*`, `auth.enabled`, `auth.public_key_path`, `auth.expected_issuer`,
> `auth.expected_audience`, `tls.enabled`, `tls.cert_path`, `tls.key_path`. Todas son rutas o
> ajustes no secretos; el material secreto inline no es direccionable [S11][S12].

### 5.3 Mapeo `Effect::Launch` → comando CLI (paridad del dashboard)

Entradas actuales de la home [S7], más las del rediseño propuesto en el proyecto hermano [S17].
`—` = no aplica / no existe hoy.

| Acción TUI (panel) | `Effect::Launch` real / previsto | Comando CLI del agente | Forma JSON | Código |
| --- | --- | --- | --- | --- |
| Crear proyecto (fuera de proyecto) | `ag new` | `ag new <NOMBRE> --template <PLANTILLA> --no-interactive` | — | 0/1/2 |
| Ayuda / versión | `ag --help`, `ag --version` | iguales, con `--no-interactive` | — | 0 |
| Continuar desarrollo | `ag dev` | `ag dev --bind 127.0.0.1:8080 --no-interactive` | — | 0/1 |
| Generar artefactos | `ag generate` | `ag generate --no-interactive` (o `--check` para verificar) | — | 0/1 |
| Lint del schema | `ag schema lint` | `ag --output json schema lint` | `schema.lint` | 0/1 |
| Configurar | `ag config` (formulario) | `ag --output json config get <CLAVE>` + `ag config set <CLAVE> <VALOR>` | `config.get` (lectura) | 0/1/2 |
| Ver dominios adjuntos | `ag domains list` | `ag domains list --no-interactive` | — | 0/1 |
| Ver workers | `ag workers list` | `ag --output json workers list` | `workers.list` | 0/1 |
| Ver estado | **no existe** `ag status` [S17] | `ag --output json describe` (cwd) | `project.describe` | 0/1 |
| Verificar backend workers (feature) | `ag workers doctor` | **denegado al agente** (BD en vivo) | — | — |

Regla de oro reforzada: `r` (refrescar) y `?` (ayuda) son puramente TUI, devuelven `None` de
`update` y **no** lanzan comandos [S17]; el agente no necesita equivalente: vuelve a ejecutar la
lectura JSON. Ninguna acción de la vista escribe por sí misma [S7][S8].

### 5.4 Códigos y errores estructurados

Emitidos hoy [S4][S12] — **usar solo estos**:

| Situación | `status` / `error.code` | Salida |
| --- | --- | --- |
| Éxito de lectura | `ok` + `data` | 0 |
| Linter con errores / `env.check` insatisfactorio | `ok` + `data` (los problemas son datos) | 1 |
| Fallo de lectura (entrada ausente/inválida) | `error` + `read_failed` | 1 |
| Comando sin forma (incluye todos los mutantes) | `error` + `unsupported_command` | 2 |
| Uso inválido detectado por clap antes del dispatch | sin envelope (stderr de clap) | 2 |

Propuestas **no emitidas**: `precondition_failed`, `permission_denied`, `remote_failed` (el
contrato declara estas categorías como no definidas [S12]). No deben aparecer en un parser de
AGENTE-IA v0 hasta que el contrato, el schema, los snapshots y el `CONTRACT_VERSION` se actualicen
juntos en el mismo cambio revisado [S12][S13]. Todo error: `code` de conjunto cerrado + `message`
constante; nunca valores de banderas, rutas ni secretos [S4][S12] (S-7/S-8).

### 5.5 Invocación canónica del agente

```text
export AG_NO_TUI=1 CI=1 NO_COLOR=1 TERM=dumb   # señales de entorno, no secretos
ag --no-interactive --output json describe          # lectura
ag --no-interactive config set bind 127.0.0.1:7000  # mutación local permitida
ag --no-interactive config get bind                 # verificación
```

Reglas: el flag `--no-interactive` y `--output json` pueden ir antes o después del subcomando
[S2][S6]; stdin se redirige desde `/dev/null` para que un bug nunca pueda esperar entrada; un
código 2 es siempre "no se ejecutó nada" [S1][S4]. No se imprimen variables de entorno (S-2).

---

## 6. Reglas de seguridad para agentes (deny-by-default)

| Área sensible | Comandos/banderas afectados | Política AGENTE-IA v0 | Justificación |
| --- | --- | --- | --- |
| Secretos | `mail test --smtp-pass`, `domains sync --token`, `dns apply --zone-id`, `workers enqueue --payload`, cualquier valor de `env`/`config` que parezca material secreto | **DENEGADO**. Solo se permiten las 21 claves cerradas de `config` (rutas/ajustes) y los shapes `env.*` que no emiten valores | S-1/S-2/S-12; [S11][S12] |
| Dinero / pagos | ningún comando `ag` los expone [S15] | **DENEGADO** por defecto; si apareciera uno, humano | L-3; sin superficie que autorizar |
| Publicación | `deploy apply` (render local), `domains sync`, futuros registry/cluster (no implementados [S15]) | **DENEGADO sin aprobación humana**; `deploy apply` solo tras `deploy.plan` y con verificación | L-3; [S13][S15] |
| Infra / DNS / proveedor | `dns apply --provider`, `domains attach/sync/detach`, `workers` de runtime (BD), `dev --bind 0.0.0.0:...` | **DENEGADO** salvo `dns apply --provider none` con aprobación; `dev` solo en bucle localhost gestionado por humano | S-16; [S10][S14] |
| Mutación local de proyecto | `new`, `config set`, `generate`, `dns apply --provider none`, `deploy apply` | **ALLOWLIST** con todos los flags explícitos + verificación posterior; `deploy apply`/`dns apply` requieren humano | P3/P4 §5.1 |
| Red / externos | `domains check/verify/diagnose`, `mail test` | **DENEGADO**: no deterministas y con efectos/consulta externa [S10] | §2; L-5 |

Reglas de salida y manejo de errores:

- **R-S1 · `--no-interactive` nunca bloquea.** Si falta entrada → error 2 inmediato [S6][S11]; si no hay comando → ayuda y 0 [S1]. El agente nunca abre un prompt ni una TUI.
- **R-S2 · `--output json` nunca mezcla texto decorativo.** Una sola línea compacta en stdout; sin banners, sin colores, sin prosa [S3][S12]. El modo prose no se toca [S3].
- **R-S3 · Sin prompts y sin ANSI.** Se excluye el camino TUI: la rama JSON retorna antes de `tui::run_home` [S1]; `NO_COLOR` y `TERM=dumb` refuerzan el entorno, pero el flag es la garantía [S9].
- **R-S4 · Errores estructurados con `code` estable.** Solo los códigos de §5.4; `message` constante; cualquier excepción se reporta por outbox S-11, nunca se silencia (S-7/S-8/S-10).
- **R-S5 · Cero secretos en el canal.** Ningún comando del perfil copia un valor de entorno, token, PEM ni ruta absoluta del usuario; `config.get` expone solo claves cerradas y `env.*` solo presencia [S11][S12]. Si aparece un secreto en pantalla: S-12, detener y esperar rotación humana.
- **R-S6 · Fail closed.** Versión de contrato desconocida, forma no publicada o códigos nuevos no acordados → error 2/no ejecutar, y propuesta con evidencia; nunca "mejorar" el contrato en el cliente.

---

## 7. Qué se puede hacer YA y qué requiere ADR humano

### 7.1 YA (sin código nuevo, sin dependencias, sin gasto)

1. Las **11 formas JSON** de §2 para leer estado/config/entorno/schema/workers/deploy/DNS del directorio actual [S2][S4][S12].
2. **Crear** proyectos con `ag --no-interactive new <NOMBRE> --template <PLANTILLA> [--with <MODULO>]`, sin prompts (template por defecto `rest` si se omite) [S6][S14].
3. **Configurar** con `config get|set|validate` por flags, validación con `ShieldConfig` y escritura atómica; verificación con `config get` [S11][S14].
4. **Mantener** con `generate` / `generate --check` y `deploy plan|status` + `deploy apply` local [S5][S10][S14].
5. **Ejecutar acciones del dashboard** sin TUI mediante el mapeo §5.3: la TUI ya solo emite comandos y `launch` es el único ejecutor [S6][S7][S8].
6. **Códigos de salida documentados** 0/1/2 y errores `unsupported_command`/`read_failed` [S1][S4][S12].

### 7.2 Requiere ADR / decisión humana (spec-only aquí)

| Cambio deseado | Por qué no es YA | Dueño |
| --- | --- | --- |
| `project.list` / `ag status` con estado real (PID/running) | No existen; `project.list` indefinido y `current_dir()` no tiene `--path`; sin mecanismo de PID [S1][S12][S17] | architect + ADR/RFC |
| Formas JSON para mutantes (`new`, `config set`, `generate`, `apply`) | El contrato las rechaza por diseño antes de ejecutar [S4][S12][S13] | architect + humano (cambio de contrato) |
| Forma para `config validate`, `domains list`, `generate --check` | Son lecturas sin forma publicada [S12][S13] | architect; añadir schema+snapshots+contrato en el mismo commit |
| Nuevos `error.code` (`precondition_failed`, `permission_denied`, `remote_failed`) | Categorías explícitamente no definidas [S12] | architect + revisión de contrato |
| Publicación, secrets, proveedores DNS, envío de correo, pagos, infra, cluster/registry | Fuera de autonomía (L-3/S-1/S-16); parte no implementada [S15] | humano, siempre |
| Cambiar envelope, orden de campos, exit codes o `CONTRACT_VERSION` | Rompe snapshots y consumidores; reglas de cambio §4 del contrato [S12] | humano, con schema + snapshots + doc juntos |

**Sin nuevas dependencias y sin gasto:** todo lo anterior reutiliza clap/serde/ratatui/crossterm
ya presentes y comandos implementados; la verificación TUI existente usa `TestBackend` [S7][S17].

---

## 8. Verificación binaria del perfil (para QA, sin ejecutarla aquí)

- [ ] Las 11 formas de §2 devuelven una sola línea JSON con `contract_version="0.2.0"` y sin ANSI.
- [ ] `schema.lint` con errores y `env.check` con `ok=false`: `status:"ok"`, salida 1.
- [ ] Un mutante con `--output json`: `unsupported_command`, salida 2, **sin** efectos en disco.
- [ ] `ag new` sin nombre y `ag config` sin subcomando con `--no-interactive`: salida 2, sin prompt.
- [ ] Cada entrada de §5.3 existe como comando real o está marcada `—`/denegada; no hay `ag status` inventado.
- [ ] Ningún ejemplo del documento contiene un valor de entorno, token, PEM ni ruta absoluta.
- [ ] `cargo test -p ag-cli --features tui` y `scripts/kaizen check` en verde, ejecutados por quien implemente (K-4).

## 9. Handoff

- **Arquitecto:** confirmar §5 (perfil aditivo sobre 0.2.0) y resolver los ítems de §7.2; en especial `project.list`/estado y la política de mutantes con JSON.
- **QA:** convertir §8 en pruebas que fallan primero (L-6), incluyendo las snapshots de `docs/mcp/snapshots/`; no relajar ninguna aserción (L-10).
- **Seguridad:** revisar §6 (lista blanca, secretos, publicación, infra) antes de cualquier implementación.
- **Orquestador:** este documento es propuesta; no contiene push, PR ni cambio de etapa.

Dictamen: **APPROVE para su uso como contrato de diseño del perfil de agente**, condicionado a la
revisión del arquitecto y de seguridad en §7.2. Evidencia: §1 (source_ids con hash) y tablas §2–§7.
Sin aprobación humana no se considera decisión tomada (REG-EV-07, L-3).
