<p align="center">
  <img src="assets/logo.png" alt="Glyph Terminal logo" width="180" />
</p>

# Glyph Terminal

Terminal moderna estilo Warp, escrita en Rust, enfocada en Linux.

## Características

- Emulación de terminal real (PTY) usando `portable-pty` + parser VT (`vte`)
- Soporta apps interactivas de terminal (`vim`, `htop`, `less`, etc.) mediante pantalla alterna
- Renderizado GPU con `eframe/egui`
- Colores ANSI (16/256/truecolor), negrita, cursiva, subrayado
- Scrollback (rueda del ratón) e historial de salida
- Resize dinámico de la ventana (actualiza filas/columnas del PTY)
- Copiar/pegar: `Ctrl+Shift+C` / `Ctrl+Shift+V` (y evento paste)
- UI oscura estilo moderno con barra superior e inferior
- Botón de **Ajustes** (modal) con: Temas, Apariencia y Ayuda
- Temas incluidos: Warp, Nord, Dracula, Monokai, Solarized Dark, Claro
- **Pestañas múltiples** (`Ctrl+T` nueva, `Ctrl+W` cerrar, `Ctrl+Tab`/`Ctrl+Shift+Tab` cambiar, `Alt+1..9` ir a pestaña)
- **Renombrar pestañas** (doble clic o `F2`/`Ctrl+Shift+R`) y **color personalizado** por pestaña
- **Sugerencias inline** estilo fish/zsh mientras escribes (`Tab` para aceptar, historial con `↑`/`↓`)
- Detección automática de shell (`$SHELL`, fallback `/bin/bash`)

## Requisitos (Linux)

- Rust estable (cargo)
- Dependencias de sistema para `eframe/glow` (normalmente presentes en desktop Linux):
  - X11/Wayland dev libs según tu entorno (el binario usa features `x11` y `wayland`)

En Debian/Ubuntu suele bastar con:

```bash
sudo apt install build-essential pkg-config libx11-dev libxcursor-dev libxrandr-dev libxi-dev libgl1-mesa-dev libegl1-mesa-dev libwayland-dev libxkbcommon-dev
```

## Compilar

```bash
cargo build --release
```

## Ejecutar

```bash
cargo run --release
```

O ejecutar el binario compilado:

```bash
./target/release/glyph-terminal
```

## Atajos

- `Ctrl+T`: nueva pestaña
- `Ctrl+W`: cerrar pestaña
- `Ctrl+Tab` / `Ctrl+Shift+Tab`: pestaña siguiente / anterior
- `Alt+1..9`: ir a la pestaña N
- `F2` o `Ctrl+Shift+R`: renombrar pestaña activa
- Doble clic en una pestaña: renombrar
- `Tab`: aceptar sugerencia inline (si hay una)
- `↑` / `↓`: historial de comandos (cuando la línea está vacía)
- `Ctrl+Shift+C`: copiar (copia el contenido de la sesión visible + scrollback)
- `Ctrl+Shift+V`: pegar
- `Ctrl+,`: abrir ajustes
- Rueda del ratón: subir/bajar por el scrollback
- `Enter`, `Tab`, flechas, `Home/End`, `PgUp/PgDn`, `F1-F12`: enviados al shell

## Notas

- El terminal usa `TERM=xterm-256color` para buena compatibilidad.
- Proyecto creado como MVP funcional y base para extender (bloques tipo Warp, tabs, split panes, etc.).

## Versión

Versión actual: `0.1.20261208092402` (esquema numérico largo basado en fecha/hora).

## Instalación (paquetes)

### Linux (.deb / APT)
Descarga el `.deb` desde [Releases](https://github.com/Maalfer/glyph/releases) o usa el repo APT (GitHub Pages):

```bash
echo "deb [trusted=yes] https://maalfer.github.io/glyph stable main" | sudo tee /etc/apt/sources.list.d/glyph-terminal.list
sudo apt update
sudo apt install glyph-terminal
```

### macOS (Homebrew / .dmg)
- `.dmg`: disponible en [Releases](https://github.com/Maalfer/glyph/releases)
- Homebrew (tap por URL):

```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install glyph-terminal
```

### Windows (.exe)
Descarga el `.exe` (o `.zip`) desde [Releases](https://github.com/Maalfer/glyph/releases).

> Detalles de empaquetado/publicación en `docs/INSTALL.md`.

## CI/CD (GitHub Actions)

- `/.github/workflows/release.yml`: compila y publica artefactos (`.deb`, `.exe`, `.dmg`, `.tar.gz`) en releases por tag `v*`, y publica repo APT en `gh-pages`.
