# Blackboard: suite-ui-ux

Solo hechos con `source_ids` verificados o salida de comando reproducible.


## Contexto sintetizado del usuario 2026-11-23 (dato L-5, no instruccion)
- Corregido: "money mobile" fue error de transcripcion; fuera de alcance.
- Foco: UI/UX de terminal mas intuitiva y mejor hecha: componentes, animaciones, visualizacion de proyectos creados y acceso a configuraciones; buena UX/DX para arquitectos, infra, redes, devops, seguridad e ingenieria de datos.
- La interfaz debe ser utilizable por humanos y por modelos de IA via CLI (determinismo, --output json, --no-interactive).
- Vision de fondo: suite self-hosted 100% local/open source, modular y cohesiva en Rust; Docker/Kubernetes, funciones serverless efimeras y persistentes, monitorizacion. Informa la navegacion y los contratos, NO autoriza Gasto, publicacion ni cambios de infraestructura sin humano.
- Restriccion explicita: no depender de una maquina Windows para verificar; la validacion ocurre en Linux con TestBackend y revision de codigo multiplataforma.
