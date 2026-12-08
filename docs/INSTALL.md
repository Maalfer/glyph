# Instalación / distribución

Este repositorio incluye automatizaciones de GitHub Actions para generar paquetes y repositorios de instalación.

## Artefactos generados (GitHub Actions)

El workflow `.github/workflows/release.yml` genera en cada release/tag (`v*`):

- Linux: `glyph-terminal_<version>_amd64.deb` y binario Linux
- Windows: `glyph-terminal-<version>-windows-x86_64.exe` (+ `.zip`)
- macOS: `glyph-terminal-<version>-macos.dmg` (+ `.tar.gz`)

## APT (repositorio)

El workflow publica un repositorio APT en la rama `gh-pages` (GitHub Pages) con estructura `dists/stable/main/binary-amd64`.

### 1) Habilitar GitHub Pages
En GitHub:
- Settings -> Pages -> Source: `Deploy from a branch`
- Branch: `gh-pages` / `(root)`

La URL esperada será:
`https://maalfer.github.io/glyph/`

### 2) Instalar desde APT (cliente)

```bash
# Añadir clave/repo (repo sin firmar, ejemplo simple)
echo "deb [trusted=yes] https://maalfer.github.io/glyph stable main" | sudo tee /etc/apt/sources.list.d/glyph-terminal.list
sudo apt update
sudo apt install glyph-terminal
```

> Nota: el repo se publica como `trusted=yes` para simplificar (sin firma GPG). Para producción, se recomienda firmar `Release` con GPG y distribuir la clave.

## Homebrew (tap/fórmula)

Este repo es un tap: incluye una fórmula (`Formula/glyph-terminal.rb`) y una cask (`Casks/glyph-terminal.rb`).

### Opción A: instalar desde fórmula local (tras clonar)
```bash
brew install --formula ./Formula/glyph-terminal.rb
```

### Opción B: usar este repo como tap por URL
```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install Maalfer/glyph/glyph-terminal
```

### Opción C: app en /Applications (cask, DMG universal arm64 + x86_64)

> Importante: la build no está firmada con Developer ID, por lo que hay que usar
> `--no-quarantine` para que Gatekeeper no bloquee el primer arranque.
```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install --cask --no-quarantine Maalfer/glyph/glyph-terminal
```

> Nota: Homebrew por convención espera taps tipo `homebrew-<name>`. Si se desea el flujo estándar `brew tap Maalfer/glyph`, crear también el repo `Maalfer/homebrew-glyph` y copiar `Formula/` y `Casks/`.

### Actualizar SHA256 de la fórmula/cask
Después de publicar el release (cuando existan los `.tar.gz` y el `.dmg` en Releases):

```bash
./scripts/update-homebrew-formula.sh 0.1.20261208151913
git add Formula/glyph-terminal.rb
git commit -m "chore(brew): update formula sha256 for v0.1.20261208151913"
git push
```

Recuerda actualizar también el `sha256` del DMG universal en `Casks/glyph-terminal.rb` (el `.dmg` incluye binario universal arm64+x86_64 con icono `.icns`).

## Release manual (GitHub)
1. Actualiza versión en `Cargo.toml`, `Formula/glyph-terminal.rb` y `Casks/glyph-terminal.rb`
2. Crea tag y push:
```bash
git tag v0.1.20261208151913
git push origin main --tags
```
3. GitHub Actions generará paquetes y publicará el release + repo APT (gh-pages).
