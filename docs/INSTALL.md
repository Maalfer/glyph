# Instalación / distribución

Este repositorio incluye automatizaciones de GitHub Actions para generar paquetes y repositorios de instalación.

## Artefactos generados (GitHub Actions)

El workflow `.github/workflows/ci.yml` compila y verifica la build multiplataforma en cada push a `main`/PR. En cada tag (`v*`) (o manualmente vía `workflow_dispatch`, donde también se puede elegir plataforma), el workflow `.github/workflows/release.yml` genera:

- Linux: `glyph-terminal_<version>_amd64.deb`, binario Linux y repo APT (`gh-pages`)
- Windows: `glyph-terminal-<version>-windows-x86_64.exe` (+ `.zip`) e instalador `-setup.exe`
- macOS: `glyph-terminal-<version>-macos-universal.dmg` (+ `.tar.gz` arm64 y x86_64)

## APT (repositorio)

El workflow publica un repositorio APT en la rama `gh-pages` (GitHub Pages) con estructura `dists/stable/main/binary-amd64`.

### 1) Habilitar GitHub Pages
En GitHub:
- Settings -> Pages -> Source: `Deploy from a branch`
- Branch: `gh-pages` / `(root)`

La URL esperada será:
`https://maalfer.github.io/glyph/`

### 2) Instalar desde APT (cliente)

Repositorio APT firmado con GPG y keyring dedicado:

```bash
sudo mkdir -p /usr/share/keyrings
curl -fsSL https://maalfer.github.io/glyph/glyph-archive-keyring.asc | sudo tee /usr/share/keyrings/glyph-archive-keyring.asc >/dev/null
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/glyph-archive-keyring.asc] https://maalfer.github.io/glyph stable main" | sudo tee /etc/apt/sources.list.d/glyph-terminal.list
sudo apt update
sudo apt install -y glyph-terminal
```

> Nota: el repo se publica firmado (`InRelease`/`Release.gpg`) con la clave RSA 4096 con fingerprint
> `546AF2BCC4B683E201FD5874186BE1252D07ACE1` (`Glyph APT <glyph-apt@users.noreply.github.com>`).
> La clave pública se publica en la raíz de gh-pages (`glyph-archive-keyring.asc`) y también está
> copiada en `docs/glyph-archive-keyring.asc` de este repo.

### 3) Firma GPG del repo (mantenedor)

El workflow `.github/workflows/release.yml` (`publish-apt-repo`) firma el repo automáticamente si el secret `APT_GPG_PRIVATE_KEY`
está configurado (clave privada GPG blindada; se firma con `--pinentry-mode loopback`).
Al firmar, también exporta la clave pública a la raíz de gh-pages. Si el secret no está
configurado, el repo se publica sin firmar y los clientes tendrían que usar `trusted=yes`
(no recomendado).

Para rotar la clave:
1. Genera una clave nueva (`gpg --gen-key`), actualiza el secret `APT_GPG_PRIVATE_KEY` y publica una release.
2. Copia la clave pública nueva (`gpg --armor --export`) a `docs/glyph-archive-keyring.asc`.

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

> La build está firmada ad-hoc (sin Developer ID); la cask elimina la cuarentena de
> Gatekeeper tras instalar para que el primer arranque funcione sin pasos extra.
```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install --cask Maalfer/glyph/glyph-terminal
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
