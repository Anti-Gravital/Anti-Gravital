# ADR-0022 - Precedencia de reglas y registro de hallazgos

- Estado: aceptado
- Fecha: 2026-11-29
- Autor: El Presidente (autorización explícita en esta sesión); redacción: kaizen-equipo
- RFC origen: no aplica
- Afecta: gobernanza de agentes; sin cambios de codigo

## Contexto

El repositorio tiene dos constituciones que se contradicen sobre el registro
de hallazgos. `CLAUDE.md:750` dice «Seguimiento en GitHub Issues, no en
archivos del repositorio» y `CLAUDE.md:769` prohíbe archivos de deuda en el
repo. En cambio, `SECURITY-RULES.md:33` (S-11) **obliga** a escribir todo
hallazgo, fallo o incidencia en `.kaizen/loop/outbox/`, y `LOOP.md:39` (L-13)
**obliga** a una entrada de diario por iteración. `AGENTS.md:4,7` ordena seguir
`.kaizen/**`, de modo que un mismo agente recibe dos órdenes excluyentes. En la
práctica conviven 37+ archivos en el outbox, y la auditoría
`.kaizen/team/projects/inspeccion-estado-real/consolidado.md` (I1 C-1) lo
calificó como crítico sin árbitro.

También existen dos series de ADR con números colisionados y ADR-0023/0024/0025
citados sin archivo. Este ADR no resuelve esa numeración; solo fija precedencia.

## Decision

1. **Comportamiento del agente y registro**: gobiernan `.kaizen/RULES.md`,
   `.kaizen/security/SECURITY-RULES.md` y `.kaizen/loop/LOOP.md`. Todo
   hallazgo, fallo, vulnerabilidad o supresión se escribe en el outbox (S-11)
   y cada iteración deja diario (L-13), aunque `CLAUDE.md` diga lo contrario.
2. **Arquitectura y convenciones técnicas**: gobierna la documentación canónica
   (`docs/master/`, `docs/adr/`, RFCs) sobre el código y sobre descripciones
   obsoletas (K-1). `CLAUDE.md` aporta el detalle técnico, no puede contradecir
   un ADR aceptado.
3. **Conflicto entre constituciones**: rige la norma **más restrictiva**
   (fail-closed), se documenta en el outbox con huella estable y se propone un
   ADR. Ningún agente resuelve por su cuenta un conflicto de fuentes oficiales.
4. **Rutas protegidas**: `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `opencode.json`,
   `.github/`, `scripts/kaizen*` y `.kaizen/**` no se editan por iniciativa del
   agente (L-4). Este ADR fija la precedencia **sin modificar esos archivos**;
   su armonización literal requiere otra decisión humana.

## Consecuencias

- Positivo: el outbox y el diario dejan de ser una violación aparente de
  `CLAUDE.md`; el veto de seguridad y S-11 siguen siendo fail-closed.
- Positivo: las decisiones de arquitectura tienen un árbitro escrito y
  trazable, con independencia de qué copia de las reglas haya sido cargada.
- Negativo: `CLAUDE.md` sigue conteniendo texto contradicho; hasta que un humano
  lo armonice, los agentes deben consultar este ADR.
- Negativo: no arregla por sí solo las puertas de `FLUJOS.md` no implementadas
  ni las dos series de ADR colisionadas.

## Alternativas consideradas

A. **Eliminar el outbox y usar solo GitHub Issues**: rechazada. Rompe S-11,
   L-13 y el flujo de saneado del orquestador; además puede exponer hallazgos
   de seguridad en un canal público (S-13).
B. **Editar `CLAUDE.md` para alinearlo**: rechazada por ahora. Es ruta
   protegida (L-4); requiere decisión humana separada.
C. **No hacer nada y seguir la práctica actual**: rechazada. Deja el conflicto
   sin árbitro y contradice K-1/K-10.

## Notas

- Evidencia: `CLAUDE.md:750,769`; `SECURITY-RULES.md:33`; `LOOP.md:39`;
  `AGENTS.md:4,7`; `docs/kaizen/org/CONSENSUS.md`; I1 C-1 en
  `.kaizen/team/projects/inspeccion-estado-real/reports/I1-reglas-y-gobernanza.md`.
- Relacionado: `ADR-0002` (veto), `ADR-0003` (modelo de equipo), `K-1`, `K-10`,
  `L-4`, `S-11`, `S-13`.
- La rotación de credenciales del outbox NO se ejecuta aquí: S-12 exige un
  humano con acceso al gestor de secretos.
