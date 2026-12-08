<p align="center">
  <img src="assets/logo.png" alt="Glyph Terminal logo" width="160" />
</p>

# Glyph

Terminal moderna en Rust.

## Instalación

### Linux (APT)

```bash
echo "deb [arch=amd64 trusted=yes] https://maalfer.github.io/glyph stable main" | sudo tee /etc/apt/sources.list.d/glyph-terminal.list
sudo apt update
sudo apt install -y glyph-terminal libx11-6 libxcursor1 libxrandr2 libxi6 libgl1 libegl1 libxkbcommon0 libwayland-client0
```

### macOS (Homebrew)

```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install glyph-terminal
```

### Windows (.exe)

Descarga el `.exe` desde [Releases](https://github.com/Maalfer/glyph/releases/latest).
