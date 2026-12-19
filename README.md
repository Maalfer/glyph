<p align="center">
  <img src="assets/logo.png" alt="Glyph Terminal logo" width="160" />
</p>

<h1 align="center">Glyph</h1>

<p align="center">
  <strong>Terminal moderna para Linux, macOS y Windows, escrita en Rust.</strong>
</p>

<p align="center">
  <a href="https://github.com/Maalfer/glyph/actions/workflows/ci.yml">
    <img src="https://github.com/Maalfer/glyph/actions/workflows/ci.yml/badge.svg" alt="CI" />
  </a>
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/lang-Rust-DEA584?logo=rust&logoColor=white" alt="Rust" />
  </a>
  <img src="https://img.shields.io/badge/plataforma-Linux%20%7C%20macOS%20%7C%20Windows-blue" alt="Linux | macOS | Windows" />
  <a href="https://github.com/Maalfer/glyph/releases/latest">
    <img src="https://img.shields.io/github/v/release/Maalfer/glyph" alt="Latest release" />
  </a>
</p>

---

## Características

- **Terminal real** — PTY nativo, shells interactivas de verdad (bash, zsh, fish, PowerShell…).
- **Pestañas** — múltiples terminales en una ventana, con **colores opcionales por pestaña** para organizar tu trabajo.
- **Paneles divididos** — divide la vista horizontal o verticalmente y **arrastra los separadores** para redimensionar.
- **Sugerencias inline** — autocompletado de comandos mientras escribes, directamente en el prompt.
- **Temas** — Dracula, Nord, Monokai, Solarized, tema claro y más, con selector visual integrado.
- **Atajos de teclado** — todo lo importante a un Ctrl+Shift de distancia (ver la tabla de atajos más abajo).
- **Soporte de ratón para TUIs** — funciona a la perfección con herramientas como *opencode* o *claude code*.
- **Apertura de enlaces** — ⌘/Ctrl+clic sobre una URL la abre en el navegador.
- **Seguro por diseño** — **no guarda contraseñas ni secrets en el historial**.

## Capturas

| Ventana principal | Paneles divididos |
| --- | --- |
| ![Ventana principal](screenshots/main-window.png) | ![Paneles divididos](screenshots/splits.png) |

| Color de pestaña | Selector de temas |
| --- | --- |
| ![Color de pestaña](screenshots/tab-color.png) | ![Selector de temas](screenshots/theme-picker.png) |

*Barra de pestañas de altura completa, colores opcionales por pestaña y controles de ventana integrados.*

## Instalación

### Linux (APT)

Repositorio APT firmado con keyring dedicado:

```bash
sudo mkdir -p /usr/share/keyrings
curl -fsSL https://maalfer.github.io/glyph/glyph-archive-keyring.asc | sudo tee /usr/share/keyrings/glyph-archive-keyring.asc >/dev/null
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/glyph-archive-keyring.asc] https://maalfer.github.io/glyph stable main" | sudo tee /etc/apt/sources.list.d/glyph-terminal.list
sudo apt update
sudo apt install -y glyph-terminal
```

### macOS (Homebrew)

Vía tap oficial (binario CLI, Apple Silicon e Intel):

```bash
brew tap Maalfer/glyph https://github.com/Maalfer/glyph
brew install Maalfer/glyph/glyph-terminal
glyph-terminal --version
```

Alternativa: instalar la app en `/Applications` (DMG universal con icono, vía cask):

```bash
brew install --cask Maalfer/glyph/glyph-terminal
```

La app está firmada ad-hoc (sin Developer ID de Apple todavía); la cask elimina la cuarentena
de Gatekeeper tras la instalación para que el primer arranque funcione directamente.

### Windows (.exe)

> [!NOTE]
> Descarga el instalador más reciente desde la página de [Releases](https://github.com/Maalfer/glyph/releases/latest).

- **`glyph-terminal-<versión>-windows-x86_64-setup.exe`** — instalador con asistente (Inno Setup): idioma, carpeta de destino, accesos directos en menú Inicio y escritorio (opcional), y desinstalador desde Panel de control.
- **`glyph-terminal-<versión>-windows-x86_64.zip` / `.exe`** — versión portable, sin instalación: descomprime y ejecuta.

## Construir desde código

Requisitos: [Rust](https://rustup.rs/) **stable** (se recomienda la última versión estable).

```bash
git clone https://github.com/Maalfer/glyph.git
cd glyph
cargo build --release
```

El binario resultante estará en `target/release/`.

## Contribuir

- **[`AGENTS.md`](AGENTS.md)** — guía operativa para agentes de IA y
  colaboradores: comandos, protocolo de verificación, invariantes del código
  y convenciones (minimalista, modular, tests junto al código).
- **[`docs/architecture.md`](docs/architecture.md)** — estructura de módulos,
  flujo de datos PTY → parser → render y recetas para añadir ajustes, atajos,
  temas, secuencias VT o comandos de menú.

Reglas de oro: un módulo = una responsabilidad; mover código verbatim en
refactors (sin mezclar cambios de comportamiento); `cargo test` + `cargo
clippy` (0 warnings) + smoke test de la GUI antes de cada commit.

## Atajos

Los atajos se pueden reconfigurar desde **Ajustes → Atajos** (haz clic en una combinación y pulsa la nueva).
Estos son los valores predeterminados:

| Atajo | Acción |
| --- | --- |
| `Ctrl+Shift+T` | Nueva pestaña |
| `Ctrl+Shift+W` | Cerrar pestaña |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Siguiente / anterior pestaña |
| `Alt+1` … `Alt+9` | Ir a la pestaña N |
| `Ctrl+Shift+Y` | Dividir en vertical (paneles lado a lado) |
| `Ctrl+Shift+H` | Dividir en horizontal (paneles arriba/abajo) |
| `Shift+←` / `Shift+→` / `Shift+↑` / `Shift+↓` | Moverse entre paneles |
| `Ctrl+Shift+Q` | Cerrar ventana actual (panel activo) |
| `Ctrl+Shift+←` / `Ctrl+Shift+→` | Mover el divisor a los lados |
| `Ctrl+Shift+↑` / `Ctrl+Shift+↓` | Mover el divisor arriba / abajo |
| `Ctrl+Shift+D` | Abrir menú de división (o clic derecho en la pestaña) |
| `Ctrl+Shift+X` | Cerrar panel activo |
| `Ctrl+Shift+R` | Renombrar pestaña |
| `Ctrl+Shift+C` / `Ctrl+Shift+V` (`⌘C` / `⌘V` en macOS) | Copiar / pegar |
| `Ctrl+,` | Abrir ajustes |
| `Ctrl+Rueda` | Zoom (tamaño de fuente) |

## Autor

<p align="center">
  <a href="https://www.linkedin.com/in/maalfer1">
    <img src="https://img.shields.io/badge/LinkedIn-Maalfer-0A66C2?logo=linkedin&logoColor=white" alt="LinkedIn" />
  </a>
  <a href="https://github.com/Maalfer">
    <img src="https://img.shields.io/badge/GitHub-Maalfer-181717?logo=github&logoColor=white" alt="GitHub" />
  </a>
</p>

Hecho por **[Maalfer](https://www.linkedin.com/in/maalfer1)**.

---

## Historial de estrellas

<p align="center">
  <a href="https://star-history.com/#Maalfer/glyph">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Maalfer/glyph&type=Date&theme=dark" />
      <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Maalfer/glyph&type=Date" />
      <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Maalfer/glyph&type=Date" />
    </picture>
  </a>
</p>
