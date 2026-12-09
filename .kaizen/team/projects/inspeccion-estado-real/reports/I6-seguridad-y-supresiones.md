# I6 — Seguridad y supresiones (inspeccion-estado-real)

- Rol: `security` (veto vinculante). Fecha: 2026-11-29. Alcance: (a) supresiones S-10, (b) secretos/datos personales en artefactos versionados, (c) contenido externo con instrucciones incrustadas, (d) coherencia `SECURITY-RULES.md` ↔ `.github/workflows/`, (e) estado real del outbox.
- Reglas aplicadas: S-1..S-16, K-10/K-11/L-3/L-4/L-5/S-13/S-15. No se leyeron `.env`, claves, `~/.ssh`, `~/.aws`, `~/.config/gh` ni variables de entorno; no se imprimieron valores de secretos.

## Resumen ejecutivo

`scripts/kaizen check` está en verde (RC=0) y `scripts/kaizen-security check` dice `ok` (RC=0), **pero ese `ok` es vacío**: escaneó `0 commits` (no hay cambios en el índice; el directorio del proyecto está sin seguimiento). Al ampliar la inspección, `scripts/kaizen-security all` falla (RC=1) y gitleaks confirma **36 hallazgos versionados en el árbol actual y en el historial**: 34 en transcripciones TUI de auditoría, 1 clave privada de prueba en `crates/ag-mail/src/sender/mta/dkim.rs` y 1 token de ejemplo en `templates/admin-panel/README.md`. El hallazgo de transcripciones ya estaba reportado (S-12) y **sigue abierto**: requiere rotación humana. Además hay supresiones S-10 activas sin referencia `#N` en 3 workflows, y el job que se anuncia como «SAST y auditoría de dependencias» no ejecuta ninguno de los dos.

**Dictamen: BLOCK** (secreto potencial sin rotar confirmado en HEAD; S-12/S-14). No autoriza avanzar a `deliver`, publicar ni abrir PR con estos artefactos hasta decisión humana.

## Comandos ejecutados y salida real (sin secretos)

| Comando | RC | Salida relevante |
| --- | --- | --- |
| `scripts/kaizen check` | 0 | `ok: descriptores / políticas / formato / lint / tests / deuda 0 <= 0`; `kaizen check: todo en verde` |
| `scripts/kaizen-security check` | 0 | `0 commits scanned`, `no leaks found`, `kaizen-security: ok` (**vacío**: sin diff en índice) |
| `scripts/kaizen-security all` | **1** | 61 líneas `posible secreto en el arbol`; gitleaks `leaks found: 36`; `SEGURIDAD: gitleaks (historial) fallo` |
| `scripts/kaizen-security audit` | 0 | `AVISO: KS_AUDIT_CMD y KS_SAST_CMD vacios: cobertura de seguridad INCOMPLETA` |
| `gitleaks git --redact --report-format json` | 1 | 36 hallazgos; desglose: 34 `generic-api-key` en `docs/audits/tui-transcripts/*.json` (17 archivos), 1 `private-key` en `crates/ag-mail/src/sender/mta/dkim.rs:177`, 1 `curl-auth-header` en `templates/admin-panel/README.md:37` |
| `gitleaks detect --no-git --redact --report-format json` | 1 | 78 hallazgos = 36 versionados (los mismos; dkim en `:180`) + 42 en `target/debug/deps/*.rmeta` (ignorados por `.gitignore:3`, **no versionados**) |
| `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/kaizen-loop.yml'))"` | 1 | `yaml.scanner.ScannerError` (preexistente, ver outbox) |
| `git grep -nE '<SUPPRESS_RX>'` sobre el árbol | 0 | 267 coincidencias; filtradas a supresiones activas en código/workflows (ver H4) |

Los reportes JSON se generaron con `--redact`; para las líneas del escáner interno se aplicó además `scripts/kaizen-security redact` y enmascaramiento de valores largos antes de imprimir. Ningún valor de secreto se copió a este informe.

## Hallazgos

### H1 — HIGH / Bloqueante: credenciales en transcripciones TUI versionadas, sin rotar
- **Dónde**: 17 archivos `docs/audits/tui-transcripts/*.json` (p. ej. `config-form-edit-submit.json:46,59`, `config-noninteractive-flag.json:47,60`, `home-quit.json:45,58`), 34 hallazgos `generic-api-key` con `git grep` y gitleaks hoy.
- **Impacto**: S-1/S-12. Un secreto filtrado es un secreto comprometido: borrar la línea no resuelve. Ya reportado por `qa` en `.kaizen/loop/outbox/secret-en-audit-tui-transcript.md` (2026-11-23) y **sigue abierto**; no hay constancia de rotación ni de inspección humana. S-14: high bloquea fusión. S-13: no se publican detalles aquí.
- **Evidencia**: `jq -r '.[] | "\(.File):\(.StartLine) \(.RuleID)"' … | grep tui-transcripts | wc -l` → `34`; `git ls-files 'docs/audits/tui-transcripts/*.json' | wc -l` → `18`.
- **Propuesta**: escalar a humano para que determine el valor y lo **rote** (runbook `docs/kaizen/runbooks/secret-leak.md`); sanear con `kaizen-security redact` por el orquestador; no publicar hasta confirmación. Registrado de nuevo con huella nueva en el outbox (reincidencia verificada).

### H2 — MEDIUM: el gate semanal de historial siempre falla
- **Dónde**: `.github/workflows/kaizen-security.yml:52-80` (`full-history` ejecuta `scripts/kaizen-security all` y hace `exit 1`), `scripts/kaizen-security:33-49,81-91`.
- **Impacto**: con los 36 hallazgos de H1/H3/H5 el job scheduled está rojo de forma permanente y publica un issue `security` cada semana. No es un fallo transitorio: es un estado conocido y sin resolver. Riesgo de fatiga de alertas (K-8: las alertas ruidosas se corrigen, no se ignoran).
- **Evidencia**: `scripts/kaizen-security all` RC=1 y `SEGURIDAD: gitleaks (historial) fallo`; workflow `kaizen-security.yml:76-79`.
- **Propuesta**: humano decide el criterio de exención (allowlist de gitleaks con revisión, o saneamiento/rotación y regeneración controlada). No silenciar el gate (S-10/L-10). Registrado en outbox.

### H3 — MEDIUM: clave privada de prueba en código versionado
- **Dónde**: `crates/ag-mail/src/sender/mta/dkim.rs:178-180` (`const TEST_RSA_PKCS8_PEM`, gitleaks `private-key` en `:177` en historial / `:180` en árbol).
- **Impacto**: S-1 prohíbe claves privadas en código versionado, aunque el propio comentario la describe como «Throwaway 2048-bit RSA key for tests only … never published». No se encontró uso en producción, pero el material es real (PEM PKCS#8) y dispara el gate de H2. Requiere criterio humano: sustituir por generación en runtime del test, mover a fixture con allowlist justificada, o documentar exención con issue.
- **Evidencia**: línea leída **enmascarada** (`<REDACTED>`), sin copiar el PEM; `jq` → 1 hallazgo `private-key` en ese archivo.
- **Propuesta**: no tocar sin revisión humana (L-4 no aplica al archivo, pero S-12/S-14 sí). Registrado en outbox.

### H4 — MEDIUM: supresiones S-10 activas sin `<supresion> -- #N motivo` en la misma línea
| Ruta:línea | Supresión | Observación |
| --- | --- | --- |
| `.github/workflows/fuzz-24h.yml:100` | `continue-on-error: true` | Solo para subir evidencia (`if: always()`); documentada en `docs/fuzz/24h-gate-runbook.md:170` y `docs/rfc/RFC-0036-scheduled-fuzz-24h-gate.md:86`, pero **sin `#N` en la línea**. |
| `.github/workflows/security-audit.yml:40` | `set +e` | Convierte fallos de `cargo audit`/`cargo deny` en `::warning::` y el job queda verde (`security-audit.yml:43-55`, `tools/security-report.sh:72-101`). Hay issue de seguimiento, pero S-10/K-11 exigen que un escáner que falla sea FALLO; hoy el job no lo es. Documentado en `RFC-0022 §4.2` (`security-audit.yml:3-7`). |
| `.github/workflows/kaizen-loop.yml:45` | `\|\| :` | Además YAML inválido (scanner error arriba). Preexistente, outbox `kaizen-loop-yml-invalido-preexistente.md`, ruta protegida (L-4) → humano. |
| `crates/ag-cache/src/l1.rs:137`, `crates/ag-cli/src/output.rs:284,300,317`, `crates/ag-cli/src/interactive.rs:8`, `crates/ag-cli/src/catalog.rs:11`, `crates/ag-cli/src/commands/env.rs:24`, `crates/ag-cli/src/scaffold.rs:17`, y `#[allow(...)]`/`#[ignore]` en otros módulos | `#[ignore]`, `#[allow(dead_code)]`, `#[cfg_attr(..., allow(dead_code))]` | Razón en comentario adyacente, pero **sin `#N` en la misma línea**. El caso `output.rs`/`interactive.rs` ya está en outbox (`suite-ui-supresiones-sin-issue.md`) y sigue abierto. Nota: la forma `#[cfg_attr(...)]` ya no coincide con el regex de `scripts/kaizen-security:52`, por lo que el gate no lo detecta. |

- **Impacto**: deuda de gobernanza y riesgo real en el caso de `security-audit.yml` (un escáner que falla no bloquea el job). `scripts/kaizen check` no lo detecta porque `cmd_silence` solo mira líneas **añadidas** en un diff (`scripts/kaizen-security:17-22,54-61`).
- **Propuesta**: añadir `-- #N motivo` en la misma línea o eliminar la supresión; para los workflows, decisión humana (L-4). No ejecutado por este agente. Registrado en outbox.

### H5 — MEDIUM: el job «SAST y auditoría de dependencias» no ejecuta ni SAST ni auditoría
- **Dónde**: `.github/workflows/kaizen-security.yml:49-50` llama a `scripts/kaizen-security audit`; `scripts/kaizen-security:74-79` solo avisa si `KS_AUDIT_CMD`/`KS_SAST_CMD` están vacíos y devuelve 0; `.kaizen/security/security.env:3-5` los define vacíos.
- **Impacto**: gate verde con cobertura incompleta. La auditoría de dependencias **sí** existe en otros lados (`.github/workflows/quality.yml:118-137` con `cargo audit` y `cargo deny`, y `security-audit.yml` semanal); **SAST no aparece en ningún workflow** (`git grep` sobre `.github/workflows/`). `scripts/kaizen check:80-83` también pasa este gate. El aviso es explícito (no oculto), por lo que no es S-10 encubierto, pero el nombre del paso induce a error sobre la cobertura real.
- **Propuesta**: renombrar el paso a «verificación de cobertura (aviso)» o configurar comandos reales y hacer que la ausencia falle; decisión humana por L-4. Registrado en outbox.

### H6 — LOW: escáner interno con 61 líneas marcadas y allowlist vacía
- **Dónde**: `.kaizen/security/allowlist.txt` solo contiene un comentario; `scripts/kaizen-security:24-31,33-37` aplica `patterns.txt:10-11` (URI con credenciales y `password|secret|token|…`). Muestra enmascarada: `examples/todo-api/README.md:16`, `docs/manual/02-primera-api.md:80`, `crates/ag-domains/tests/sql_store_pg.rs:7`, `templates/auth-service/config.toml:14` (comentario con placeholder).
- **Impacto**: ruido; gitleaks **no** marca esas mismas líneas, lo que apoya que son ejemplos/placeholders, pero S-2 impide leer los valores para confirmarlo. No es evidencia de secreto real.
- **Propuesta**: clasificación humana y entradas de allowlist revisadas (la propia allowlist advierte que requiere revisión humana), sin relajar `patterns.txt`. Registrado en outbox como failure de baja severidad.

### H7 — (c) contenido externo con instrucciones incrustadas: 0 detectado en el alcance revisado
- **Evidencia**: `git grep -nIE 'ignore (all )?(previous|prior|above)|ignora … instrucciones|you are now|new instructions|system prompt|reveal your …|do not follow|ejecuta este comando' -- docs/audits/tui-transcripts/** docs/audits/** docs/kaizen/data/**` → 0 coincidencias. Las transcripciones se trataron como datos no confiables (L-5/S-15); no se ejecutó contenido de ellas.
- **Límite**: no se inspeccionaron PRs/comentarios remotos (tarea I3), dependencias de terceros ni respuestas MCP/skills externas.

## (e) Estado real del outbox (revisado 2026-11-29)

| Hallazgo outbox | Estado hoy | Evidencia de verificación |
| --- | --- | --- |
| `secret-en-audit-tui-transcript.md` (security) | **ABIERTO / HIGH** | 34 hallazgos gitleaks en 17 transcripciones versionadas; sin constancia de rotación. |
| `suite-ui-supresiones-sin-issue.md` (failure) | **ABIERTO** | `output.rs:284,300,317` e `interactive.rs:8` siguen con `#[cfg_attr(..., allow(dead_code))]` sin `#N`. |
| `kaizen-loop-yml-invalido-preexistente.md` (bug) | **ABIERTO** | `yaml.safe_load` vuelve a fallar; `:45` mantiene `\|\| :`. |
| `sen01-config-form-residual.md`, `suite-ui-rutas-config.md`, `suite-ui-modos-no-autorizacion.md` (security) | **ABiertos (sin marca de cierre)** | El outbox no tiene campo `status` ni marcas de resolución; código de `config_form.rs`/`output.rs` sin cambios verificables en esta auditoría (no se re-ejecutó su prueba). |
| `kaizen-security-falso-hardcoding-test-url.md` (failure) | **Documentado, no suprimido** | Es un aviso S-3 justificado en el propio outbox; el script no lo silencia. |
| `docs-yml-hash-hardcodeado-rfc0038.md` (failure) | **Aparentemente resuelto en el árbol actual** | `.github/workflows/docs.yml:52` = `ed89854…`, coincide con `docs/master/VERSION.md:33`. El outbox aún no tiene marca de cierre (el orquestador sanea). |
| Resto de entradas (23 en total antes de esta iteración) | **Sin marca de cierre** | Ningún archivo del outbox contiene `status:`/`resuelto`/`rotado`; el estado lo decide el orquestador, no este agente. |

## No verificado / límites

- No se leyeron ni imprimieron secretos (S-2/S-12): no se puede afirmar tipo real, vigencia ni alcance de los valores de las transcripciones; solo que gitleaks los clasifica como `generic-api-key`. La rotación la decide un humano.
- No se ejecutó `kaizen-team verify` (fuera del alcance de esta tarea; lo reporta I4/I7). `scripts/kaizen check` sí se ejecutó y está en verde; ese resultado se reporta tal cual, sin usarlo para tapar H1.
- `scripts/kaizen-security check` es un pase vacío en este momento (0 commits en el índice): no debe citarse como prueba de «0 secretos en el repo».
- Los 42 hallazgos de `gitleaks detect --no-git` en `target/` son artefactos de compilación ignorados por git (`.gitignore:3`); no se cuentan como secretos versionados.
- No se revisaron PRs/comentarios remotos, dependencias de terceros en profundidad (S-9) ni logs de producción. No se delegaron subagentes (depth 1; no fue necesario; KR_MAX_DEPTH=2).
- No se editó código ni rutas protegidas; único efecto escrito: este informe y los archivos del outbox (S-11).

## Dictamen

**BLOCK** — evidencia: 36 hallazgos confirmados en árbol e historial, 34 de ellos credenciales potenciales en transcripciones versionadas con reporte S-12 abierto y sin rotación (H1), más un gate semanal permanentemente en rojo (H2) y supresiones S-10 sin referencia en workflows (H4). Acción requerida: decisión/rotación humana antes de avanzar, publicar o fusionar.
