<p align="center">
  <img src="assets/logo.png" alt="Glyph Terminal logo" width="160" />
</p>

# Glyph

Terminal moderna en Rust.

## Capturas

| Terminal | Temas |
| --- | --- |
| ![Terminal](screenshots/terminal-usage.png) | ![Temas](screenshots/theme-picker.png) |

| Ventana principal | Color de pestaña |
| --- | --- |
| ![Ventana](screenshots/main-window.png) | ![Color de pestaña](screenshots/tab-color.png) |

*Barra de pestañas de altura completa, colores opcionales por pestaña y controles de ventana integrados.*

## Instalación

### Linux (APT)

```bash
sudo mkdir -p /usr/share/keyrings
curl -fsSL https://maalfer.github.io/glyph/glyph-archive-keyring.asc | sudo tee /usr/share/keyrings/glyph-archive-keyring.asc >/dev/null
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/glyph-archive-keyring.asc] https://maalfer.github.io/glyph stable main" | sudo tee /etc/apt/sources.list.d/glyph-terminal.list
sudo apt update
sudo apt install -y glyph-terminal
```

### macOS (Homebrew)

```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install glyph-terminal
```

### Windows (.exe)

Descarga el `.exe` desde [Releases](https://github.com/Maalfer/glyph/releases/latest).
