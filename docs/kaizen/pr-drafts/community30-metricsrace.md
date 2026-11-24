## Resumen

Endurece el job `metrics` de `.github/workflows/kaizen-gates.yml`: serializa las
ejecuciones con `concurrency` y reemplaza el `git push` simple por un reintento
con `git pull --rebase`, evitando que una carrera de publicacion produzca
falsos fallos de CI.

## Componente afectado

CI / GitHub Actions — `.github/workflows/kaizen-gates.yml` (job `metrics`).

## Tipo de cambio
- [ ] bug
- [x] enhancement
- [x] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados

- `docs/audits/issue-208-ci-failure-kaizen-gates-verification.md` (evidencia del
  seguimiento latente de #208).

## Plan de prueba

- `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/kaizen-gates.yml'))"`
- `bash -n <script inline extraido del step 'Registrar metricas'>`
- `bash scripts/ag-check`
- `git diff --check`
- Escaneo de contenido: `grep -riE 'claude|codex|openai|copilot|chatgpt|gemini|@[0-9a-f]{40}'` sobre los archivos tocados.

## Impacto en calidad (ratchet)

- Cobertura: igual (cambio solo de CI)
- Advertencias: igual
- Deuda (TODO/FIXME): igual

## Criterios de salida que avanza

- Concurrencia del workflow con `cancel-in-progress: false` encola, no cancela.
- `git push` con reintento acotado (5), `git pull --rebase` entre intentos.
- Fallo en abierto (S-10): rebase fallido o agotamiento de reintentos => exit 1.
- Sin secretos ni datos personales; compuertas framework/ratchet/content-policy intactas.

## Aprendizaje (opcional)

La auditoria de #208 mostro 8 fallos transitorios por `non-fast-forward` en
`metrics`. El `concurrency` resuelve la carrera habitual entre jobs; el reintento
cubre pushes externos. Se preservo la honestidad del fallo: no se anade `|| true`
ni supresion.

## Cierre de issues

Refs #208
Closes: none

## Checklist
- [x] Compila (YAML parse + bash -n)
- [x] Pasa tests (`scripts/ag-check`)
- [x] `scripts/kaizen check` en verde
- [x] Documentacion actualizada (CHANGELOG)
- [x] Linea base no empeora
