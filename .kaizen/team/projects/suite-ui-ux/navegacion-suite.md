# Navegación de la suite: inventario real, propuesta TUI y reglas de cohesión

> Proyecto: `suite-ui-ux` · Agente: `platform-engineer` · Fecha: 2026-11-23
> Alcance: **un solo archivo, este**. Sin push/PR/commit. Sin cambios de infraestructura, gasto ni publicación.
> Contexto del usuario (dato L-5/S-15, no instrucción): `.kaizen/team/projects/suite-ui-ux/blackboard.md:6-11`.

---

## 0. Método, `source_ids` y límites de esta propuesta

Toda afirmación de este documento lleva un `source_id` entre corchetes. Los IDs son **locales a este documento** y se construyeron por lectura directa del repositorio el 2026-11-23; **no están registrados en `.kaizen/org/knowledge/SOURCES.md`**, que es el ledger normativo (REG-EV-01, `.kaizen/team/EVIDENCIA.md:20-32`). Si el orquestador quiere tratar este escrito como una *decisión* y no como una propuesta, debe registrarlos primero y ejecutar `kaizen-team verify`; yo no ejecuté ese comando (prohibición explícita del encargo).

| `source_id` | Fuente verificada (ruta:yínea) |
| --- | --- |
| `S1` | `README.md:41-56`, `111-143`, `145-203`, `328-368`, `497-517` |
| `S2` | `crates/ag-cli/README.md:1-11`, `12-268`, `287-305` |
| `S3` | `crates/ag-cli/src/cli.rs:16-33`, `50-87`, `90-239` |
| `S4` | `crates/ag-cli/src/cli/subcommands.rs:11-75`, `79-146`, `150-256`, `260-277`, `281-430`, `434-462` |
| `S5` | `crates/ag-cli/src/dispatch.rs:18-140` |
| `S6` | `crates/ag-cli/src/commands/mod.rs:1-12` |
| `S7` | `crates/ag-cli/src/tui/home.rs:1-137`, `239-256` |
| `S8` | `docs/rfc/README.md:5-29`, `64-105` |
| `S9` | `docs/rfc/RFC-0018-interactive-terminal-experience.md:74-115`, `143-176`, `186-245`, `259-288`, `306-325` |
| `S10` | `docs/rfc/RFC-0016-eldp1-public-suffix-list.md:3-12`, `48-60`, `86-99` |
| `S11` | `docs/rfc/RFC-0017-ag-workers-bulk-dlq.md:3-12`, `42-63`, `90-103` |
| `S12` | `docs/rfc/RFC-0023-serverless-functions.md:3-14`, `70-80`, `185-208` |
| `S13` | `docs/rfc/RFC-0034-local-deploy-artifact-rendering.md:3`, `34-37`, `41`, `57-84`, `92-105` |
| `S14` | `.github/workflows/ci.yml:13-19`, `21-64`, `66-136` |
| `S15` | `Cargo.toml:1-34`, `36-49`; `crates/ag-cloud/src/lib.rs:1-5` |
| `S16` | `.kaizen/team/projects/suite-ui-ux/charter.md:1-12`; `blackboard.md:6-11` |
| `S17` | `.kaizen/RULES.md` (K-1, K-2, K-4, K-5, K-10, K-12); `.kaizen/loop/LOOP.md` (L-3, L-4, L-12); `.kaizen/security/SECURITY-RULES.md` (S-1, S-2, S-9, S-10, S-15, S-16) |

**No leídos por prohibición o por diseño:** `docs/audits/tui-transcripts/config-noninteractive-flag.json` (S-12), `.kaizen/team/runtime.env` (permiso denegado: no se insistió), credenciales, `.env`, variables de entorno. **No se ejecutó** `kaizen-team advance|decide|verify`. [S17]

**Recursión:** se intentó una verificación independiente con `verificador-evidencias`; la herramienta respondió `Subagent depth limit reached (1)`. Se consolidó en este agente, sin delegación adicional, conforme a "al `KR_MAX_DEPTH` consolida". `KR_MAX_DEPTH` no pudo leerse (permiso denegado en `runtime.env`), por lo que el tope efectivo observado es 1.

---

## 1. Inventario honesto: qué existe HOY

### 1.1 Comandos reales en el árbol de clap y con executor en `dispatch`

Estado del binario: alpha `v0.1.0-alpha.2`, fases 0-4.6 implementadas, puerta pre-Fase 5 **abierta**. [S1]

| Grupo | Comando real | Estado | Fuente |
| --- | --- | --- | --- |
| Proyecto | `ag new [NAME] [--template T] [--with MODULE]...` (wizard interactivo; `--no-interactive`) | implementado | `cli.rs:96-114`; `subcommands.rs` n/a; `dispatch.rs:22-31` [S3][S5] |
| Proyecto | `ag dev [--bind ADDR]` (default `127.0.0.1:8080`) | implementado | `cli.rs:120-125`; `dispatch.rs:54` [S3][S5] |
| Proyecto | `ag build [--target TRIPLE]` | implementado | `cli.rs:128-132`; `dispatch.rs:55` [S3][S5] |
| Proyecto | `ag config` + `get\|set\|validate` (formulario TUI + paridad no interactiva) | implementado | `cli.rs:138-141`; `subcommands.rs:98-113`; `dispatch.rs:48-53` [S3][S4][S5] |
| Proyecto | `ag env list\|check [--manifest] [--env]` (solo declaraciones; **nunca imprime valores**) | implementado (etapa B) | `cli.rs:149-152`; `subcommands.rs:117-146`; `dispatch.rs:32-47` [S3][S4][S5] |
| Proyecto | `ag describe` (solo lectura; sin rutas absolutas ni secretos) | implementado | `cli.rs:234-238`; `dispatch.rs` vía `commands/describe` [S3][S6] |
| Artefactos | `ag generate [--schema] [--output DIR] [--output-format] [--check]` | implementado; `--check` es guardia CI de solo lectura | `cli.rs:159-192`; `dispatch.rs:56-67` [S3][S5] |
| Artefactos | `ag schema lint\|diff REFERENCE` | implementado | `cli.rs:195-198`; `subcommands.rs:79-94`; `dispatch.rs:82-87` [S3][S4][S5] |
| Artefactos | `ag deploy plan --target docker\|k8s`, `apply --plan ID`, `status` | implementado **solo como render local** de archivos autorizados | `cli.rs:225-232`; `subcommands.rs:260-277`; `S13:57-84` [S3][S4][S13] |
| Datos | `ag workers list [--schema]` (lee DSL, sin infraestructura) | implementado | `subcommands.rs:150-156`; `dispatch.rs:69` [S4][S5] |
| Datos | `ag workers enqueue`, `queues`, `dlq list\|inspect\|retry\|purge`, `doctor` | implementado tras feature `workers-runtime` (default ON); backend durable requiere `DATABASE_URL` | `subcommands.rs:166-194`, `200-256`; `dispatch.rs:70-80` [S4][S5] |
| Operaciones | `ag workers run` (el worker lo hospeda el binario de la aplicación) | implementado tras feature | `subcommands.rs:158-160`; `dispatch.rs:70-72` [S4][S5] |
| Operaciones | `ag dns plan\|apply\|status` (bucle dominio→deploy; `apply` sin `--provider` es offline) | implementado | `cli.rs:200-205`; `subcommands.rs:11-75`; `dispatch.rs:88-120` [S3][S4][S5] |
| Operaciones | `ag domains check\|sync\|attach\|instructions\|export-zone\|status\|list\|verify\|detach\|diagnose` | implementado; `sync` usa token de proveedor | `cli.rs:208-211`; `subcommands.rs:281-430`; `dispatch.rs:121+` [S3][S4][S5] |
| Operaciones | `ag mail test --to ADDR` (SMTP) | implementado | `cli.rs:213-217`; `subcommands.rs:434-462` [S3][S4] |
| Seguridad | `ag config validate`, `ag env check`, `ag generate --check`, `ag domains verify\|diagnose`, plan-id obligatorio en `deploy apply` | son **barreras de seguridad de comandos existentes**, no un comando `ag security` | `cli.rs:52-87`, `138-152`, `184-191`; `subcommands.rs:270-274`, `391-429` [S3][S4] |

Módulos de implementación presentes: `config`, `deploy`, `describe`, `dns`, `domains`, `env`, `mail`, `project`, `schema`, `workers` [S6]. Subdirectorios reales: `commands/deploy/`, `commands/dns/`, `cli/`, `config/`, `tui/` [S6][S7].

**Contrato de máquina:** `--output json` solo para comandos de lectura con forma versionada `0.2.0`: `config.get`, `schema.lint`, `schema.diff`, `workers.list`, `deploy.plan`, `deploy.status`, `dns.plan`, `dns.status`, `env.list`, `env.check`, `project.describe`. Los mutantes lo rechazan antes de trabajar. [S3] `ag generate` expone el selector como `--output-format` y no tiene forma versionada. [S3]

### 1.2 Lo que NO existe (no se debe fingir en la UI)

| Capacidad soñada | Realidad verificada | Fuente |
| --- | --- | --- |
| Deploy en cluster / K8s / Docker runtime / rollback / secretos remotos / logs | `ag-cloud` es **placeholder**: "does not yet contain functional code". `ag deploy` solo copia artefactos a `deploy/generated/`; no ejecuta contenedores ni llama a API | `crates/ag-cloud/src/lib.rs:1-5`; `README.md:136-137`, `188-192`, `760-764`; `S13:71` [S1][S13][S15] |
| `ag migrate`, `ag plugin` | Comandos futuros (Fases 7 y 9). El CLI **no expone comandos placeholder** | `crates/ag-cli/README.md:7-8`, `300-305`; `README.md:191-192` [S1][S2] |
| `ag functions` / serverless | RFC-0023 **aceptada**, fase 5.5 "Accepted, not started"; **sin código**. Afectará a `ag-wasm-host`, `ag-dsl`, `ag-core`, `ag-workers`, `ag-cli`, `ag-cloud`, `ag-observe` | `README.md:512`; `S12:3-14` [S1][S12] |
| IA / Knowledge Graph / MCP server | `ag-ai` placeholder (Fase 6, pendiente); no hay servidor MCP: prerrequisitos de RFC-0024 sin cumplir | `README.md:200-203`, `513`, `138-139`; `Cargo.toml:14` [S1][S15] |
| Motores/SDK de UI, móvil, WASI plugins | `ag-mobile`, `ag-wasm-host` placeholders; `ag-ui` retirado por RFC-0019 | `README.md:200-203`, `779-788`; `Cargo.toml:14-17` [S1][S15] |
| "Serverless con estado persistente" | **Conflicto con la RFC aceptada**: RFC-0023 §4.10 excluye expresamente estado en memoria entre invocaciones, conexiones persistentes y trabajo más allá del timeout; el estado vive en módulos concedidos (DB, caché, storage) | `S12:78-80`, `202-205` [S12] |

RFCs **solo diseño** que mencionan capacidades vecinas y que no autorizan entradas ejecutables: RFC-0016 (eTLD+1 vía PSL, feature `psl` opt-in, corrección en `ag-domains`), RFC-0017 (DLQ masiva con `--queue/--kind/--limit/--dry-run`, ya implementada en el árbol de clap), RFC-0034 (render local), RFC-0023 (serverless), RFC-0024 (MCP). [S10][S11][S12][S13][S8]

**Pantalla de inicio actual:** solo 6 entradas dentro de proyecto (`ag dev`, `ag generate`, `ag schema lint`, `ag config`, `ag domains list`, `ag workers list` + `ag workers doctor` si `workers-runtime`) y 3 fuera (`ag new`, `ag --help`, `ag --version`). No hay agrupación por capacidades ni entradas `planned`. [S7]

---

## 2. Propuesta de navegación del dashboard

### 2.1 Contrato de la navegación (normativo para esta propuesta)

1. **El panel no ejecuta.** Igual que la pantalla de inicio actual, produce una línea de comando que `main` re-parsea por la CLI real [S7][S9]. `view()` solo lee el modelo; `update()` solo devuelve un `Effect` [S9].
2. **Dos estados de entrada, sin zonas grises:** `real` → emite una línea literal presente en el árbol de clap [S3][S4]; `planned` → **no emite comando**, muestra distintivo `PLANIFICADA`, la RFC/ADR de origen y el motivo. Nunca se inventa un flag, un submando ni un `ag functions` para "que se vea bonito". [S2][S8]
3. **Toda entrada `real` tiene equivalente no interactivo** y el comando impreso es reproducible; las mutantes pasan por revisión/confirmación y rechazan `--output json`. [S9][S3]
4. **Paridad verificable:** prueba de que cada comando `real` parsea con `Cli::try_parse_from` y existe rama en `dispatch`; prueba de que cada entrada `planned` tiene `command` vacío y muestra el distintivo. Esto extiende las pruebas de paridad existentes de RFC-0018 §4.9 sin añadir dependencias. [S9][S5][S16]
5. **Cero secretos en el panel:** se muestran nombres de clave, rutas relativas y presencia (`sí/no`), nunca valores; el origen de presencia es `ag env list --output json` (`env.list`), no lectura directa del entorno. [S1][S3][S17]

### 2.2 Estructura propuesta: seis capacidades

Un panel lateral de capacidades y un panel de detalle. `j/k` navega, `Enter` lanza o abre el detalle de `planned`, `Tab` cambia de panel, `q/Esc/Ctrl-C` sale. Mismos gestos que hoy. [S7]

| Capacidad | Entrada de la UI | Estado | Comando/línea que emite (o aviso) | Restricción visible | Fuente |
| --- | --- | --- | --- | --- | --- |
| **Proyecto** | Crear proyecto | real | `ag new` | Wizard; equivalente `ag new NAME --template T --no-interactive` | [S3][S9] |
| Proyecto | Servidor de desarrollo | real | `ag dev` | Loopback por defecto; `--bind 0.0.0.0` es opt-in explícito | [S3][S1] |
| Proyecto | Build release | real | `ag build` | `--target` opcional | [S3] |
| Proyecto | Configurar | real | `ag config` | Secretos nunca editables como valor; `get/set/validate` | [S9][S2] |
| Proyecto | Entorno declarado | real | `ag env list --output json` | Presencia, nunca valores; `check` sale 1 con problemas | [S3][S4] |
| Proyecto | Describir proyecto | real | `ag describe --output json` | Solo lectura; sin rutas absolutas | [S3][S2] |
| **Artefactos** | Generar desde `schema.ag` | real | `ag generate` | Escribe `generated/` | [S3] |
| Artefactos | Comprobar deriva | real | `ag generate --check` | Solo lectura, reporte prose, sale != 0 ante drift | [S3][S1] |
| Artefactos | Validar / comparar DSL | real | `ag schema lint --output json` · `ag schema diff REF --output json` | Ambos con forma versionada | [S3][S4] |
| Artefactos | Plan de despliegue (local) | real | `ag deploy plan --target docker` · `--target k8s` | "Artefactos autorizados", **no** cluster | [S3][S13] |
| Artefactos | Aplicar / estado del plan local | real | `ag deploy apply --plan ID` · `ag deploy status --output json` | `apply` exige id exacto, rechaza `--output json`, muta `deploy/generated/` | [S4][S13] |
| Artefactos | **Deploy cloud / rollback / secretos / logs** | `planned` | **ninguno** — aviso: Fase 5, `ag-cloud` placeholder, sin humano no se autoriza | Requiere ADR + humano (infra) | [S1][S15] |
| **Datos** | Workers declarados | real | `ag workers list --output json` | Lee DSL, sin infraestructura | [S4][S3] |
| Datos | Colas / DLQ / doctor | real | `ag workers queues` · `ag workers dlq list` · `ag workers doctor` | Requieren `DATABASE_URL`; avisar "backend durable no conectado" si no hay presencia | [S4][S2] |
| Datos | Encolar / re-drive / purga | real | `ag workers enqueue KIND --payload FILE` · `ag workers dlq retry\|purge --queue ... --dry-run` | Mutantes; `--dry-run` antes de purga/re-drive masiva (RFC-0017) | [S4][S11] |
| Datos | Estado de dominio local | real | `ag domains list` · `ag domains status HOST` | Store local `.ag/domains.json`, sin credenciales | [S2][S4] |
| Datos | **Consultas/ORM/RLS generados** | `planned` | **ninguno** — RFC-0025, diseño aceptado, implementación diferida a Fase 5 | No existe comando | [S8] |
| **Operaciones** | Ejecutar worker | real | `ag workers run` | El worker lo hospeda la app; feature `workers-runtime` | [S4][S2] |
| Operaciones | Bucle DNS local | real | `ag dns plan\|status --output json` · `ag dns apply --plan ID` | Sin `--provider` no hay red | [S4][S2] |
| Operaciones | Dominios (attach/verify/diagnose) | real | `ag domains attach\|verify\|diagnose ...` | `verify/diagnose` consultan resolvers; `sync` requiere token de proveedor | [S4][S2] |
| Operaciones | Probar SMTP | real | `ag mail test --to ADDR` | Envía correo real: confirma antes de lanzar | [S4][S2] |
| Operaciones | **Funciones serverless (HTTP/schedule/queue/event)** | `planned` | **ninguno** — RFC-0023 §Status; sin `ag functions` en clap | Aviso explícito: sin estado en memoria entre invocaciones [S12] | [S12][S1] |
| **Seguridad** | Validar configuración | real | `ag config validate` | Sale != 0 si inválido; apto para CI | [S4][S14] |
| Seguridad | Comprobar entorno sin exponer valores | real | `ag env check --output json` | Nunca imprime valores; reporta todos los problemas | [S3][S4] |
| Seguridad | Propiedad / registros DNS | real | `ag domains verify HOST` · `ag domains diagnose HOST --edge-host H` | Solo lectura, sin credenciales | [S4][S2] |
| Seguridad | Barrera de drift y de plan | real | `ag generate --check` · `ag deploy apply --plan ID` | Revisión obligatoria; no son un escáner de seguridad | [S3][S4] |
| Seguridad | **Escaneo de secretos / auditoría `ag security`** | `planned` | **ninguno** — no existe en el árbol de clap; vive en CI (`RUSTFLAGS=-D warnings`, etc.) | No prometer "security scan" en la TUI | [S3][S14] |
| **IA** | Proveedores / RAG / Knowledge Graph | `planned` | **ninguno** — `ag-ai` placeholder, Fase 6 pendiente | Sin comando, sin gasto, sin proveedor externo | [S1][S15] |
| IA | Interfaz MCP compartida | `planned` | **ninguno** — RFC-0024 aceptada, prerrequisitos sin cumplir | El contrato `0.2.0` de `--output json` **no es** un servidor MCP | [S1][S8][S3] |

> Nota de honestidad: "Seguridad" y "IA" son **puntos de vista sobre comandos existentes o inexistentes**, no grupos con módulos propios. La UI debe decirlo así: p. ej. `Seguridad — barreras disponibles (sin comando propio)`.

### 2.3 Panel de estado: local/self-hosted sin promesas falsas

| Campo del panel | Valor a mostrar | Fuente |
| --- | --- | --- |
| Identidad | `Anti-Gravital · ag v0.1.0-alpha.2 · local / self-hosted` | [S1] |
| Contexto | "Proyecto detectado" solo si `config.toml` + `Cargo.toml` con `ag-core`; si no, "Fuera de proyecto" | [S9][S2] |
| Red | `sin red por defecto` para `describe`, `schema lint`, `deploy plan`, `dns plan`, `env list`; `requiere credenciales` para `domains sync`, `mail test`; `consulta resolvers` para `domains check/verify/diagnose` | [S2][S4][S13] |
| Backend durable | `presencia de DATABASE_URL: sí/no` (sin valor); `no conectado` hasta que `workers doctor` lo confirme | [S3][S4] |
| Despliegue | `artefactos en deploy/generated/ — cluster: NO CONECTADO` | [S1][S13] |
| Madurez | `alpha · puerta pre-Fase 5 ABIERTA · APIs sin promesa SemVer` | [S1] |
| Modo de interacción | `TUI activa` / `no interactivo` (`--no-interactive`, `CI`, `AG_NO_TUI`, `TERM=dumb`, sin terminal) | [S9][S3] |
| Contrato de máquina | `json 0.2.0 (inestable hasta 0.5) — solo lectura versionada` | [S2][S3] |

**Vocabulario prohibido en el panel:** "desplegado", "cluster conectado", "serverless activo", "IA disponible", "secretos gestionados", "producción", "seguro/auditado". Se sustituye por "artefactos renderizados", "sin cluster", "planificado (RFC)", "pendiente", "alpha". [S1][S12][S15][S17]

---

## 3. Reglas para el futuro: añadir una capacidad sin romper la cohesión

### 3.1 Puerta de entrada (antes de escribir código)

| Paso | Qué exige | Fuente |
| --- | --- | --- |
| 1. RFC aceptada | Todo crate nuevo, cambio de límites entre crates, gramática DSL, **comando nuevo de CLI**, CI, IA o documento maestro requiere RFC; mínimo 7 días de comentarios salvo dispensa del BDFL | [S8] |
| 2. ADR | Ninguna decisión de arquitectura sin ADR; la documentación manda sobre el código | [S17] |
| 3. Fase y puerta | La fase se abre solo cuando cierra la anterior; la capacidad se implementa en su fase, nunca antes | [S1][S8] |
| 4. Humano | Infraestructura, K8s/Docker, gasto, publicación, secretos, autenticación, pagos, rutas protegidas: ADR/issue `needs-human`. El agente propone, no decide | [S17][S16] |

### 3.2 Checklist de implementación (módulo Rust + comando + entrada TUI + contrato json)

| # | Artefacto | Regla verificable | Fuente |
| --- | --- | --- | --- |
| 1 | Módulo Rust | Dentro de un crate existente salvo RFC que cree uno nuevo; `commands/mod.rs` declara el grupo; `[modules]` de `ag.toml` si es opcional | [S8][S6][S9] |
| 2 | Request + executor | La pantalla y los flags construyen el **mismo** tipo de petición; un único executor. Sin lógica de negocio en la vista | [S9] |
| 3 | Clap | Añadir variante en `cli.rs` y subcomandos en `cli/subcommands.rs`; registrar rama en `dispatch.rs`. Sin comandos placeholder | [S3][S4][S5][S2] |
| 4 | TUI | La entrada nace `planned` y cambia a `real` **en el mismo commit** en que el comando existe y despacha; probar `try_parse_from` + rama de dispatch; imprimir el comando equivalente | [S7][S9][S3] |
| 5 | JSON | Solo si es de lectura: añadir nombre a `json_command_name`, un builder en `output.rs` compartido con prose, shape en `docs/mcp/`, versión `0.2.0`. Si muta, rechazar `--output json` antes de trabajar | [S3][S2] |
| 6 | Seguridad | Sin secretos en valores, flags ni logs; presence-only; sin `latest`, sin root, imágenes fijadas si hay contenedores; sin supresiones S-10 sin issue | [S17] |
| 7 | Documentación | `README.md` EN+ES, `crates/ag-cli/README.md`, `docs/modules/ag-cli/README.md`, manual y `docs/graph/knowledge-graph.json`, en el mismo PR | [S9][S17] |
| 8 | Pruebas y ratchet | `TestBackend` 80x24 y 120x40, color y `NO_COLOR`, pruebas de paridad y de restauración; `scripts/kaizen check` en verde; sin bajar la línea base ni añadir dependencias sin RFC | [S9][S14][S16][S17] |
| 9 | Reversibilidad | Feature flag (kill switch de `tui` en una línea), plan/apply para mutaciones, rollback documentado en el descriptor K-4 | [S9][S13][S17] |

### 3.3 Qué exige ADR y qué es humano

- **ADR obligatorio:** nuevo crate o cambio de dependencia entre crates, nueva gramática DSL, cambio de target de rendimiento, cambio de CI, modelo de plugins, incorporación de IA, cambio de arquitectura de la TUI. [S8][S17]
- **Humano, sin excepción (autonomía 3 no lo elimina):** contratar o apuntar un clúster/K8s, ejecutar Docker/kubectl, desplegar en remoto, publicar en crates.io, gastar en proveedores de IA o nube, rotar secretos, tocar `.github/`, `scripts/`, `Cargo.toml`, `install.*`, autenticación, pagos o migraciones destructivas. [S17][S16][S1]
- **Fuera de este contrato:** decisiones regulatorias, de dinero o de infraestructura → `kaizen-org outsource` / issue `needs-human`, nunca una entrada en el dashboard que las ejecute. [S17]

---

## 4. Consecuencias para UX/DX

| Tema | Consecuencia concreta | Fuente |
| --- | --- | --- |
| Vocabulario | `function` ≠ `worker`: el worker se compila en la app y ya existe; la función es WASM, aislada y **planificada**. `deploy plan/apply` = render local; deploy cloud = Fase 5. `dns` = bucle local plan-first; `domains` = attach/verificación. Un mismo término, una misma acción en EN/ES | [S12][S13][S2][S1] |
| Atajos | `j/k` y `Up/Down` navegan, `Enter` lanza/abre detalle, `q`/`Esc`/`Ctrl-C`/`Ctrl-D` salen, `Tab` cambia de panel. `r` para revisar en `config`. `NO_COLOR` y <80x24 degradan a prompts de línea, sin color como único indicador | [S7][S9] |
| Humanos y agentes | Cada entrada imprime su comando exacto antes de ejecutarlo; los agentes usan `--no-interactive --output json` sobre las formas versionadas. La UI nunca tiene una capacidad que el flag path no tenga | [S9][S3] |
| Éxito visible | After-action: "comando lanzado" vs "planificado, sin comando"; diffs de configuración en pantalla de revisión antes de escribir | [S9][S2] |
| Estado honesto | Mostrar `alpha` y puerta abierta; state "sin cluster" aunque exista `deploy plan --target k8s`; backend durable "no conectado" hasta verificación | [S1][S13][S4] |
| Coste cero | Cero dependencias nuevas: se reutiliza `ratatui`/`crossterm` ya presentes bajo el feature `tui`; cero secretos, cero red por defecto, sin requerir Windows para validar (TestBackend en Linux) | [S9][S16][S14] |

---

## 5. Hallazgos para el orquestador (no resueltos aquí)

1. **Conflicto de visión (documental, no de código):** el contexto del usuario pide "serverless con estados efímeros y persistentes", pero RFC-0023 §4.10 excluye estado entre invocaciones y conexiones persistentes [S12:78-80, 202-205]. La UI propuesta marca serverless como `planned` y no promete persistencia. Si el usuario quiere revertir esa decisión de diseño, hace falta una RFC sucesora que enmiende RFC-0023 (`.kaizen/org/knowledge/SOURCES.md` no aplica: es ledger normativo) [S8]. Requiere decisión humana.
2. **Restricción S-11 vs. encargo:** este hallazgo y el difícil cierre de recursión normalmente se registrarían en `.kaizen/loop/outbox/` y en el diario L-13. El encargo limita la escritura a **este único archivo**, así que **no** creé esos registros. Se solicita al orquestador que los cree si lo considera procedente. No hay secreto implicado (no se abrió el archivo S-12).
3. **Verificación no ejecutada:** no corrí `kaizen-team verify` (prohibido) ni registré los `source_ids` locales en `SOURCES.md` (fuera de alcance). `scripts/kaizen check` sí se ejecutó; resultado en el informe final al orquestador.
4. **Línea base de la TUI actual:** la pantalla de inicio ya cumple el KPI de ">=4 acciones" del charter [S16], pero no agrupa por capacidades ni distingue `planned`; el cambio propuesto es aditivo y no elimina entradas existentes [S7].

---

**Fin del documento.** Toda entrada `planned` de la sección 2 permanece sin comando hasta que exista RFC+ADR+código+executor+paridad, conforme a la sección 3.
