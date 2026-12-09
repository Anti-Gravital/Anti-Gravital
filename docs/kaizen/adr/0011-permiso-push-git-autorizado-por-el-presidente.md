# ADR-0011 - Permiso de git push autorizado por El Presidente

- Estado: aceptado
- Fecha: 2026-11-29
- Autor: El Presidente (instruccion explicita en sesion); redaccion: kaizen-equipo
- RFC origen: no aplica
- Serie: `KZN-0011` (serie Kaizen; no colisiona con `ADR-0023/24/25` de la serie de producto)

## Contexto

`opencode.json:20` tenia `"git push*": "deny"` y el shell rechazo
`git push origin main` con `permission.rejected`. El repositorio tenia 22
commits locales sin publicar (20 preexistentes + 2 de auditoria e identidad).
El usuario, en su calidad de El Presidente (OWNER.md), ordeno explicitamente
cambiar esa regla a `allow` y proceder con el push.

OWNER.md reserva a El Presidente los «cambios de autonomia, modelo, presupuesto
o herramientas» mediante ADR. Esta es esa decision: la autorizacion es humana y
se registra aqui para que el cambio no quede como una escalada silenciosa del
agente (L-4, ADR-0003).

## Decision

1. Cambiar **unicamente** la regla `bash."git push*"` de `deny` a `allow` en
   `opencode.json`. Ninguna otra regla se modifica: siguen en `deny` `gh auth*`,
   `rm -rf*`, `curl*`, `wget*`, `env`, `printenv` y el acceso a `.env`, `.pem`,
   `.key` e `id_rsa*`.
2. El permiso habilita **publicar commits ya creados y revisados**. No autoriza
   por si mismo gastar, pagar, rotar secretos, abrir PRs, fusionar, desplegar ni
   tocar cumplimiento/regulatorio: esas acciones siguen requiriendo decision
   humana separada (L-3, S-12, ADR-0002/0003).
3. Se committea este ADR junto con el cambio de configuracion, de modo que la
   autorizacion quede versionada antes del push.

## Consecuencias

- Positivo: se puede publicar el trabajo pendiente sin sortear el permiso con
  comandos alternativos (que habria sido una evasion de control).
- Positivo: queda traza de quien autorizo el cambio y de su alcance exacto.
- Negativo: reduce una barrera de contencion del agente; cualquier sesion futura
  con esta configuracion podra hacer push. Corresponde al humano revertir la
  regla a `deny` si lo considera oportuno.
- Neutral: puede que la configuracion solo se aplique al iniciar una sesion
  nueva; si el shell sigue rechazando el push en la sesion actual, se reporta
  y no se intenta evadir el permiso.

## Alternativas consideradas

A. **Dejar `deny` y pedir al humano que haga el push**: descartada por
   instruccion explicita del usuario de cambiar la configuracion.
B. **Usar un comando alternativo para sortear el permiso**: rechazada. Seria
   evadir un control de seguridad (S-6/S-10) y no respetaria la decision
   humana de alcance.
C. **Permitir todos los comandos `git`**: rechazada. Solo se necesita `push*`.

## Notas

- Archivo modificado: `opencode.json:20`.
- Evidencia del bloqueo: `Permission denied: shell` / `permission.rejected` al
  ejecutar `git push origin main` con la regla anterior.
- Relacionado: `OWNER.md` (autoridad), `KZN-0001` (autonomia nivel 3),
  `ADR-0002` (veto), `ADR-0022` (precedencia de reglas, serie de producto).
