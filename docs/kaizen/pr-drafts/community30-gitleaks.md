## Resumen
Pin GITLEAKS_VERSION to 8.30.1 so the scheduled full-history secret scan installs gitleaks and runs again.

## Componente afectado
CI/security: `.github/workflows/kaizen-security.yml` (jobs `secrets-and-silence` and `full-history`, shared `env`).

## Tipo de cambio
- [x] bug
- [ ] enhancement
- [ ] tech-debt
- [ ] documentation
- [ ] refactor

## Documentos relacionados
- `CHANGELOG.md` (entrada bajo `[Unreleased]`)
- Sin ADR: correccion determinista de CI, sin cambio de arquitectura ni de contrato.

## Plan de prueba
- `python3 -c "import yaml; yaml.safe_load(open('.github/workflows/kaizen-security.yml'))"`
- `git diff --check`
- `bash scripts/ag-check`
- `grep -n 'GITLEAKS_VERSION\|sha256sum -c' .github/workflows/kaizen-security.yml`
- Verificacion de la version (solo lectura, 2026-11-23): GitHub Releases API para el tag `v8.30.1` publica los assets `gitleaks_8.30.1_checksums.txt` y `gitleaks_8.30.1_linux_x64.tar.gz`. El patron de URLs del workflow (`download/v${VERSION}`, `gitleaks_${VERSION}_linux_x64.tar.gz`, `gitleaks_${VERSION}_checksums.txt`) exige el valor sin el prefijo `v`; con `v8.30.1` se generaria `download/vv8.30.1` y el job seguiria fallando.
- No es posible ejecutar el job real de GitHub Actions localmente; la verificacion final (CI verde en `main`) la hace el coordinador.

## Impacto en calidad (ratchet)
- Cobertura: igual (solo configuracion de CI).
- Advertencias: igual.
- Deuda (TODO/FIXME): igual.

## Criterios de salida que avanza
- `GITLEAKS_VERSION` no esta vacio y contiene la version sin `v` que resuelve los URLs del workflow.
- El paso "Instalar gitleaks con checksum verificado" conserva `curl` del tarball y del checksums.txt y la comprobacion `sha256sum -c -` (S-5 intacto).
- El job `full-history` vuelve a ejecutar el escaneo semanal tras el fix (coordinador verifica en CI).

## Aprendizaje (opcional)
La mision citaba la version como `v8.30.1` (tag de release), pero la variable del workflow exige la version desnuda `8.30.1` porque el propio workflow antepone `v` en la URL y en los nombres de asset. Se aplico el valor que hace funcionar el checksum; la discrepancia queda registrada con evidencia de la API de releases.

## Cierre de issues
Closes #214

## Checklist
- [ ] Compila (no aplica: solo YAML/docs)
- [ ] Pasa tests
- [ ] `scripts/kaizen check` en verde
- [ ] Documentacion actualizada
- [ ] Linea base no empeora
