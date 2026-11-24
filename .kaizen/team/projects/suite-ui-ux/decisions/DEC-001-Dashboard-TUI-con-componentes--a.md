decision_id: DEC-001
topic: Dashboard TUI con componentes, animacion y contrato de agente
source_ids: ["LOCAL-003", "OWASP-001"]
retrieved: 2026-11-24T02:28:49Z
status: verified
human_owner: BDFL
---

# Decisión: Dashboard TUI con componentes, animación y contrato de agente

## Evidencia

- **`LOCAL-003`** (plan `gravital-experience-ui`, `verified`): aplicable **solo** a principios de jerarquía visual, tokens de diseño y accesibilidad. No es la TUI Rust (REG-EV-02).
- **`OWASP-001`** (ASVS/Top 10, `verified`): aplicable **solo** al saneamiento de datos mostrados y a no exponer secretos/rutas sensibles en la interfaz.
- Evidencia por comando y `ruta:línea` (no `source_id`): 54 tests TUI congelados; `ratatui 0.30` ya en `Cargo.toml:49`; envelope JSON 0.2.0 con 11 formas reales; `RFC-0023:202-205` excluye estado persistente; `scripts/kaizen check` → verde en las seis entregas de diseño.

## Opciones y decisión

1. **Componentes y dashboard**: adoptar `components.rs` + `dashboard.rs` con 3 paneles y ≥4 acciones; `Style::new()` literal migrado a tokens de `Theme`. Sin dependencias nuevas.
2. **Estado y pureza**: la vista solo lee un snapshot saneado; `update` devuelve `Effect::{Launch, Notice, Quit}`. Configuración de solo lectura, con redacción de rutas PEM (hallazgo SEN-01).
3. **Animación**: `event::poll(100 ms)` → `Msg::Tick` (~10 fps); desactivada por `CI`/`NO_COLOR`/`TERM=dumb`/`AG_NO_TUI`/`AG_REDUCE_MOTION`. Sin hilos ni timers. Headless sin ANSI.
4. **Agente IA**: reutilizar el envelope 0.2.0 y la lista blanca de solo lectura; `--output json`/`--no-interactive` son formatos, **no autorización**. Deny-by-default para secretos, dinero, publicación e infra (SEN-03/04).
5. **Suite**: capacidades inexistentes (`ag functions`, deploy en clúster, persistencia serverless) se muestran como `planned`, sin prometer estado falso. RFC-0023 manda; su revocación exige RFC sucesora + humano.
6. **Gobernanza**: ADR-0015 aceptado con autorización humana; esta decisión queda `verify` en verde. La implementación se hará con Tests congelados intactos y commits atómicos para sobrevivir a la concurrencia del worktree.

## Incertidumbre y escalado

- **needs-human**: rotación del secreto S-12 detectado en `docs/audits/tui-transcripts/config-noninteractive-flag.json`. No se abrió ni se copió ningún valor; sigue bloqueando PR/publicación.
- **needs-human**: revocar la exclusión de estado persistente de RFC-0023 si se quiere serverless con estado persistente.
- **needs-human**: supresiones `allow(dead_code)` sin `#N` en `output.rs`/`interactive.rs` (SEN-02, S-10); no se añaden supresiones nuevas.
- **Pendiente de verificación**: los criterios CA del dashboard se miden en el PR con `TestBackend`; la columna "después" no se fabrica (K-10).
- Sin gasto, sin publicación, sin dependencias nuevas y sin tocar rutas protegidas (L-4). El trabajo se verifica en Linux; no se requiere máquina Windows.
