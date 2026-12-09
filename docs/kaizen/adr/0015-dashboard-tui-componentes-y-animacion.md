# ADR-0015: dashboard TUI, componentes reutilizables y animación con propósito

Estado: aceptado
Fecha: 2026-11-24
Decisor: Angel Nereira (BDFL)

Aprobación humana explícita (2026-11-23/24) para el proyecto `suite-ui-ux`. Extensión de RFC-0018 y del estado real introducido por ADR-0014.

## Contexto

La home TUI ya muestra contexto real de proyecto (ADR-0014), pero los componentes están dispersos en pantallas individuales y no existe un dashboard que permita ver estado, configuración y acciones en una sola vista. El usuario pidió enfocarse en una interfaz "más intuitiva y mejor hecha", con animaciones, mejor visualización de proyectos y acceso a sus configuraciones, usable por humanos y por agentes IA desde CLI. La visión de suite self-hosted en Rust (Docker/K8s/serverless) informa el vocabulario y la modularidad; no autoriza gasto, publicación ni infraestructura.

`ratatui 0.30` y `crossterm` ya están aprobados y en `Cargo.toml`; no se añaden dependencias (S-9). Los 54 tests TUI existentes están congelados (regla de QA: cualquier edición o `#[ignore]` = BLOCK).

## Decisión

1. Añadir `tui/components.rs` (Panel, StatusBadge, KeyValueList con scroll, ProgressBar, Spinner, HelpOverlay) y `tui/dashboard.rs` (3 paneles: Estado, Configuración de solo lectura, Acciones; ≥4 acciones). Todos los estilos vienen de `theme::Theme` (tokens); los `Style::new()` literales en `home.rs`/`config_form.rs` se migran al tema.
2. La vista sigue siendo pura: `update` devuelve `Effect::{Launch, Notice, Quit}`; ninguna pantalla lee/escribe archivos ni ejecuta trabajo. El snapshot de configuración se sanea en la frontera; claves de ruta/seguridad se redactan (SEN-01). Se abre con `i`/`d` desde la home.
3. Animación: `event::poll(100 ms)` genera `Msg::Tick` (~10 fps) para spinner y transición de foco; `CI`, `NO_COLOR`, `TERM=dumb`, `AG_NO_TUI` y `AG_REDUCE_MOTION` la desactivan. Sin hilos ni timers nuevos. Headless nunca emite ANSI.
4. Cada acción del dashboard emite un comando literal determinista, re-parseado por `main::launch`, con `--output json` SOLO donde existe forma versionada (envelope 0.2.0) y `--no-interactive` para el resto. Los modos no son autorización: se mantiene la lista blanca de solo lectura y deny-by-default para secretos, dinero, publicación e infra (SEN-03/04).
5. Capacidades sin implementar (deploy en clúster, `ag functions`, persistencia serverless) se marcan `planned` y no emiten comandos; RFC-0023 excluye estado persistente y su cambio requiere RFC sucesora.

## Alternativas rechazadas

- Añadir bibliotecas de widgets/anuncios o un framework de animación: dependencia nueva (S-9) sin beneficio.
- Concatenar texto del usuario en comandos: `launch()` usa `split_whitespace()` sin comillas (S-4); se restringen a tokens simples y literales.
- Ejecutar trabajo desde la vista: rompe RFC-0018 y ADR-0014.
- Prometer "desplegado"/"cluster conectado"/"estado persistente": falso estado (K-10).

## Consecuencias

- Positivas: una pantalla para entender y actuar sobre el proyecto; componentes consistentes con tokens; animación con propósito; mismo comando para humano y agente.
- Negativas: más superficie de tests (54 congelados + nuevos); hay que migrar dos estilos literales; el tick consume ciclos de CPU solo en sesión interactiva (~10 fps).
- Evidencia: `LOCAL-003` (plan de diseño) y `OWASP-001` (integridad/saneamiento) son las únicas fuentes `verified` aplicables, con alcance parcial; el resto son rutas:línea reproducibles. No se inventan `source_ids` (REG-EV-01).

## Rollback

Revertir los commits de `components.rs`/`dashboard.rs` y la línea aditiva `mod dashboard;`; la home y los 54 tests vuelven al estado anterior. El feature `tui` sigue desactivable en una línea. Sin migraciones ni borrado destructivo (L-7). Si aparecen reportes de estado falso o fugas de pantalla, abrir `regression-suspect` con evidencia y revertir (L-9); no relajar umbrales (L-10).

## Referencias

- `docs/rfc/RFC-0018-interactive-terminal-experience.md`
- `docs/kaizen/adr/0014-estado-local-ag-dev-y-guard-creacion.md`
- `.kaizen/team/projects/suite-ui-ux/{diseno-componentes,diseno-ux-animaciones,contrato-agente-ia,navegacion-suite,revision-seguridad,plan-verificacion}.md`
