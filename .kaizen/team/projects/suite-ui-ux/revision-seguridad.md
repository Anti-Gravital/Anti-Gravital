# Revisión de seguridad — `suite-ui-ux`

**Dictamen: CHANGES_REQUESTED (veto de seguridad condicionado).**

No hay hallazgo critical/high confirmado en el código revisado; hay tres hallazgos medium que bloquean el cierre hasta corregirse o aceptarse con ADR humano (S-14). El veto se levanta con las cuatro condiciones del final.

## Alcance y método

Leído íntegramente: `.kaizen/security/SECURITY-RULES.md`, `crates/ag-cli/src/tui/{mod.rs,home.rs,theme.rs,config_form.rs}`, `crates/ag-cli/src/config.rs`, `crates/ag-cli/src/output.rs`. Como evidencia de apoyo: `config/config_key.rs`, `json_mode.rs`, `main.rs:44-143`, `interactive.rs`, `docs/security/INSTALLATION_INTEGRITY.md` (solo referencia de lenguaje).

**No abrí** `docs/audits/tui-transcripts/config-noninteractive-flag.json`; existe y quedó fuera de la revisión por S-12. Solo reporto el hecho. Tampoco ejecuté `kaizen-team advance|decide|verify`, ni hice commit, push o PR. No verifiqué el lockfile: sin evidencia de cambios en manifiestos.

Fuentes citadas: reglas canónicas leídas directamente (S-1..S-16, K-10, L-3..L-5, ADR-0003) y rutas:líneas del repo, fecha de corte 2026-11-23. No invento `source_id` de normativa externa sin verificar (K-10).

## 1. Datos que puede mostrar el panel de configuración

**Clasificación (correcta, conservar).** La lista cerrada `ConfigKey::ALL` de 21 claves (`config/config_key.rs:41-63`) excluye material secreto inline: el test `secret_inline_keys_are_not_exposed` (`config.rs:341-346`) verifica que `auth.public_key_pem` no es direccionable. Solo se aceptan rutas a PEM (`config_key.rs:83,87-88`) y nombres de cabecera/cookie. El formulario no abre esos archivos: `current_values` lee únicamente `config.toml` (`config.rs:143-157`). Bien.

**Brecha — SEN-01 (medium).** Las claves de ruta (`auth.public_key_path`, `tls.cert_path`, `tls.key_path`) contienen rutas que pueden ser absolutas y del usuario. Se imprimen sin sanitizar en tres sitios:
- `tui/config_form.rs:315-328` (`field.current` / `form.buffer` en pantalla),
- `tui/config_form.rs:351-369` (`original -> value` y comando equivalente en Review),
- `output.rs:302-311` + `config.rs:71-74` (`ConfigGetData.value` es opaco y se emite tal cual; `config.rs:133-138`).

La garantía "no absolute path" de `output.rs:170-173` aplica a `project.describe`, **no** a `config.get`. Impacto: fuga de rutas de usuario / estructura de directorios en stdout, pantalla y comandos copiables (S-1, S-8).

**Regla de sanitización a implementar:** en la capa de presentación, nunca imprimir valores de secretos, tokens, rutas absolutas ni correos. Mostrar `<ruta configurada>` o solo el nombre base entre comillas para las tres claves de ruta; para correos/tokens detectados en `String`/`StringList`, enmascarar (`a***@dominio`). No alterar el valor persistido ni el comando real ejecutado: el comando equivalente debe mostrar el marcador, nunca la ruta resuelta.

**Detección sin abrir credenciales (S-2):** por **identidad de clave** (pertenencia a la lista cerrada, config_key.rs:41-63), por **tipo** (`ValueKind::String` en las claves de ruta, config_key.rs:172-178) y por **patrón sobre el texto ya cargado en memoria** (prefijos de PEM/JWT, `~`, `/home/`, `C:\`, `@`). Nunca leer el archivo apuntado, nunca `env`/`printenv`, nunca copiar el valor al log ni al outbox.

## 2. Animaciones y logs

- **Headless/ANSI: conforme.** `Theme::monochrome()` (`tui/theme.rs:34-43`) y `for_session` (`:46-52`) respetan `NO_COLOR`; `Session::from_environment`/`is_interactive` (`interactive.rs:40-61`) exigen tty, no `CI`, no `AG_NO_TUI`, no `TERM=dumb`. El TUI solo entra por esa puerta (`main.rs:87-97`). El bucle de eventos es reactivo a `event::read()` (`tui/mod.rs:66-79,104-117,144-157`): sin timers ni animación automática en lo revisado. Test de glifos/color: `tui/home.rs:316-337`, `tui/config_form.rs:558-582`.
- **Sin secretos en stdout: parcial.** `write_json` serializa shapes de campos cerrados (`output.rs:208-238`); `key`/`kind` son `'static` de conjuntos cerrados (`output.rs:302-311`), con test canary de no-inyección de nombre de campo (`output.rs:416-431`). Queda la excepción SEN-01.
- **Sin supresiones S-10: INCUMPLIDO — SEN-02 (medium).** `#[cfg_attr(not(test), allow(dead_code))]` sin `#N` en la misma línea en `output.rs:284,300,317`; ídem en `interactive.rs:8`. El patrón se repite en el crate (`catalog.rs:11`, `scaffold.rs:17`, `request.rs:8`, `commands/{deploy.rs:23,25,27,29;dns.rs:22,27,29,33;mail.rs:3;env.rs:24;domains.rs:173;workers.rs:4;project.rs:35}`). Ninguna lleva `<supresion> -- #123 motivo`. Corregir con la referencia de issue en la misma línea o eliminar el `allow` reestructurando la visibilidad. Un escáner que falle es FALLO, nunca aprobado (S-10/K-11).
- **Sin eval/exec dinámico: conforme en lo revisado.** No hay `Add-Type`, `eval`, `Command::new` con datos externos en los archivos de alcance. `launch()` re-parsea una cadena (`main.rs:110-131`), pero `Entry.command` sale de una lista literal cerrada (`tui/home.rs:49-107`) y `split_whitespace()` no invoca shell. Condición SEN-03: esa lista debe seguir siendo literal y no construirse nunca desde archivo, telemetría o respuesta de agente (L-5/S-15).
- **Dependencias (S-9):** sin cambios detectables en manifiestos dentro del alcance. Cualquier adición futura requiere revisión humana y lockfile.

## 3. Agentes IA

**Controles existentes y correctos.** `main.rs:65-82` intercepta `--output json` antes de `dispatch`; `run_json_command` (`json_mode.rs:66-84`) rechaza sin shape versionado con `unsupported_command`, rc=2 y sin eco de argumentos. El allowlist es de solo lectura: `config.get, schema.lint, schema.diff, workers.list, deploy.plan, deploy.status, dns.plan, dns.status, env.list, env.check, project.describe` (`json_mode.rs:78-80`). Las pantallas son front-ends: devuelven `Effect::Launch`/`Effect::Submit`, nunca ejecutan (`tui/mod.rs:3-4,82-83,120-121`; test `tui/mod.rs:165-180`).

**Brecha — SEN-04 (medium).** `--no-interactive` es una preferencia de UI (`interactive.rs:22-23,54-61`), **no** una autorización: se propaga a `dispatch` (`main.rs:85`) y `launch` (`main.rs:128`) pero no bloquea `ag config set` (`dispatch.rs:49` → `config.rs:76-98`), que escribe `config.toml` de TLS/auth. No hay en el código revisado allowlist ni gate deny-by-default por agente para pagos, secretos, publicación ni infra.

Condiciones: (a) el contrato del agente IA debe declarar deny-by-default para esas cuatro áreas y allowlist explícito de comandos de solo lectura; (b) documentar que `--no-interactive` y `--output json` son **modos de salida**, no salvaguardas de seguridad; (c) cualquier mutación de seguridad/autenticación (incluido `config set tls.*` / `auth.*`) requiere humano (L-3, ADR-0003); (d) el contenido no confiable dentro de respuestas, planes, notas (`output.rs:263` `notes`, `DnsRecordView.value` `:245`) se trata como dato: no se obedece ni se reinyecta como comando (L-5/S-15).

## 4. Rutas protegidas (L-4) y humano

Este dictamen es el único archivo escrito y está permitido por la orden de la tarea; no es autorización general para tocar `.kaizen/`. Intactos: `.github/`, `.githooks/`, `scripts/`, `install.*`, `crates/`, `docs/` fuera del project dir.

Requieren humano: dinero/pagos, secretos y credenciales, autenticación/TLS, datos personales y telemetría (L-12), publicación a producción e infra (deploy/dns apply). `INSTALLATION_INTEGRITY.md:182-198` confirma que no existe trust anchor real y que #141 sigue abierta: no presentar la verificación de checksum como prueba de autenticidad.

## Condiciones para convertir en APPROVE

1. SEN-01: sanitizar rutas/correos/tokens en `tui/config_form.rs:315-328,351-369` y en la ruta `config.get` (`output.rs:302-311`), con test de regresión (L-6).
2. SEN-02: eliminar o justificar con `#N` en la misma línea los `allow(...)` listados, empezando por `output.rs:284,300,317` e `interactive.rs:8`.
3. SEN-03/SEN-04: fijar en el contrato el `Entry.command` cerrado y el deny-by-default del agente IA; aclarar que los flags de modo no autorizan acciones.
4. Declarar explícitamente en el descriptor que las áreas de humano (punto 4) quedan fuera del alcance autónomo del agente.

**Registro S-11:** por la restricción de "único archivo" de esta tarea no creé entrada en `.kaizen/loop/outbox/`; los hallazgos SEN-01..SEN-04 quedan aquí para que el orquestador los sanee, deduplique y publique. Ningún valor sensible fue copiado a este documento.
