# Charter: suite-ui-ux

## Objetivo
Elevar la UI/UX de la terminal de Anti-Gravital: dashboard de proyectos, componentes reutilizables, animaciones y acceso a configuracion, disenado para humanos y agentes IA dentro de una suite self-hosted Rust

## KPI verificable
Dashboard TUI en una pantalla con >=3 paneles (estado/config/acciones) y >=4 acciones; componentes con tokens de tema y 0 estilos literales; animacion ~10fps con Tick y reduced-motion/NO_COLOR; config solo lectura; cada accion mapea a comando determinista reusable por agente IA (--output json / --no-interactive); tests TestBackend en verde y 0 regresiones; 0 dependencias nuevas, 0 secretos, 0 gasto, sin requerir maquina Windows

## Restricciones
- Decisiones con fuentes verificadas: .kaizen/team/EVIDENCIA.md
- Vetos: security, architecture, qa, compliance, scope, resource
- Proactividad con frenos: .kaizen/team/FLUJOS.md
