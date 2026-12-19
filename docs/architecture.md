# Arquitectura de Glyph

Guía de la estructura de módulos y las convenciones del código, pensada para
quien quiera contribuir. Glyph es un emulador de terminal multiplataforma
(Linux/macOS/Windows) escrito en Rust sobre [egui/eframe](https://github.com/emilk/egui)
para la interfaz y [portable-pty](https://github.com/wez/wezterm) +
[vte](https://github.com/alacritty/vte) para la emulación.

> **¿Eres un agente de IA?** Lee primero [`AGENTS.md`](../AGENTS.md):
> protocolo de verificación, invariantes que no debes romper y convenciones
> de commits. Este documento es la referencia profunda de la arquitectura.

## Flujo general de datos

```
                    ┌────────────────────────── hilo lector ──────────────────┐
shell (zsh/bash/    │  pty.rs: lee el master del PTY en bloques y los envía   │
pwsh/fish…)         │  por un canal mpsc; al recibir datos despierta la UI    │
   ▲    │           └──────────────────────────┬───────────────────────────┘
   │    ▼ (bytes de teclado/ratón)              ▼ (salida cruda del shell)
   │  pty.write()                    GlyphApp::drain_ptys (app/mod.rs)
   │                                       │
   │                              Terminal::advance_bytes (terminal/)
   │                                       │  vte Parser → Performer (parser.rs)
   │                                       ▼
   │            respuestas (DA, DECRQM,    screen grid + scrollback + estado
   └──────────────────────────── DSR…) ◄─── (modos ratón, kitty, ?2026…)
                                           │
              render por frame (ui/) ◄─────┘
              visible_lines_ref() → pintar celdas, cursor y ghost
```

- **Render dirigido por eventos**: en reposo no se programa ningún frame. La
  salida del PTY, la entrada del usuario, los menús nativos y las animaciones
  piden repintados explícitos (`request_repaint*`). No introduzcas bucles de
  refresco periódicos.
- **Respuestas del terminal**: el parser nunca escribe en el PTY directamente;
  acumula bytes en `Terminal::responses` y `drain_ptys` los reenvía.

## Árbol de módulos

```
src/
├── main.rs              CLI (-V/-h/--cwd/ruta), spawn del primer PTY, ventana eframe
├── pty.rs               PTY portable: spawn del shell, lector en hilo → mpsc,
│                        escritor, resize, cwd por SO, callback de "wake"
├── terminal/            Emulación VT (no depende de la UI)
│   ├── mod.rs           Terminal: pantalla, scrollback, pantalla alterna,
│   │                    sincronización de salida (?2026), cursor y vistas
│   ├── screen.rs        Motor de mutación: put_char (anchos dobles, marcas
│   │                    de ancho cero), scroll, resize, pantallas altas
│   ├── parser.rs        Performer (impl vte::Perform): CSI/OSC/ESC, SGR,
│   │                    modos DEC, consultas (DA/DECRQM/DSR), kitty keyboard
│   ├── theme.rs         Color, DEFAULT_FG/BG, 15 temas, paleta de 256 colores
│   ├── cell.rs          Cell (glifo + estilos + flags), Cursor, SavedCursor
│   ├── encodings.rs     URIs file:// (OSC 7), percent-decode, base64 (OSC 52)
│   └── tests.rs         Tests de comportamiento (bytes → rejilla)
├── i18n.rs              Localización mínima: Language global + tabla
│                        compilación-verificada (tr/tr_with) de ~170 cadenas
├── shortcuts.rs         Atajos configurables: Action, Binding, Shortcuts
├── icons.rs             Iconos vectoriales pintados con egui
├── macos_window.rs      Integración nativa macOS: icono del Dock, menú
│                        nativo (comandos encolados), aplicación:openURLs:
└── app/
    ├── mod.rs           GlyphApp: estado de la app, orquestación del frame
    │                    (update), persistencia de la geometría de ventana
    ├── panes.rs         Modelo de paneles: Pane (PTY + Terminal + historial),
    │                    PaneNode (árbol de splits), Tab, layout_interact
    ├── tabs.rs          Ciclo de vida sobre GlyphApp: nueva/cerrar pestaña,
    │                    split, foco, resize, reordenar, aplicar tema
    ├── input.rs         Teclado/ratón → PTY, portapapeles, atajos globales,
    │                    acciones del menú nativo, drag & drop de archivos
    ├── ui/              Render del frame
    │   ├── mod.rs       render_terminal (layout de splits + overlay de drop)
    │   │                y measure_cell (métricas de celda)
    │   ├── tab_bar.rs   Barra de pestañas: tabs, drag-reorder, "+", gear y
    │   │                controles de ventana (Linux/Windows)
    │   └── pane.rs      Rejilla de celdas, selección, ratón (modo app),
    │                    cursor animado, ghost de sugerencias, menú contextual
    ├── modals.rs        Modales: editor de pestaña (nombre + color), menú de
    │                    división
    ├── settings_ui.rs   Diálogo de ajustes y sus 5 páginas (temas,
    │                    apariencia, configuración, atajos, ayuda)
    ├── settings.rs      Widgets del diálogo: paleta, sidebar, secciones,
    │                    SettingsTab, preview del prompt
    ├── config.rs        Persistencia (config.conf): AppConfig, load/save,
    │                    migraciones, estilos de cursor, resolve_theme
    ├── shell_integration.rs  Prompt unificado zsh/bash con colores del tema,
    │                    hook PowerShell (OSC 7 / OSC 9;9), estilos de prompt
    ├── keys.rs          Codificación tecla+modificadores → bytes de terminal,
    │                    scroll_lines (acumulador de trackpad), atajo numérico
    ├── mouse.rs         Encoding de eventos de ratón → bytes del protocolo
    │                    de ratón del terminal (SGR, URxvt, X10…)
    ├── selection.rs     Selección: rangos de palabra/línea (OSC 133 +
    │                    heurísticas de prompt), normalizar, extraer texto,
    │                    keystrokes de borrado, espejo de la línea de
    │                    entrada, lectura del portapapeles por SO
    ├── urls.rs          Detección de URLs en la rejilla y apertura segura
    ├── history.rs       Historial del shell (zsh/bash/fish) para el ghost,
    │                    detección de comandos sensibles y prompts de password
    ├── titles.rs        Títulos de pestaña (cwd → nombre corto), migración
    │                    "Nueva Pestaña", descripciones de temas
    ├── fonts.rs         Fuentes: fallbacks empaquetados (.ttf.gz) + búsqueda
    │                    de symbol/nerd fonts del sistema
    ├── style.rs         Colores y contraste (WCAG), hover overlays, estilo
    │                    global de egui según el tema
    └── tabbar.rs        Geometría de la barra, TabVisuals (contraste por
                         tema), botones de ventana
```

## Subsistemas

### PTY (`pty.rs`)
- `PtyHandle::spawn` configura el shell por plataforma (login shell en macOS,
  `--rcfile` en bash, `ZDOTDIR` para zsh, hook de PowerShell en Windows) y
  hereda el entorno mínimo de un lanzamiento GUI (PATH de Homebrew incluido).
- Un hilo lector envía bloques por `mpsc` y llama al callback de *wake*
  (`Context::request_repaint`): de ahí que la app duerma en idle.
- El PTY responde `cwd()` consultando el sistema (lsof en macOS, /proc en
  Linux); en Windows se usa el OSC 9;9 que emite nuestro hook.

### Emulación VT (`terminal/`)
- `Terminal` es el modelo puro: rejilla de `Cell`, scrollback, región de
  scroll (DECSTBM), pantallas principal/alterna, hipervínculos (OSC 8) y
  sincronización de salida (?2026: mientras dura, `visible_lines*` sirve el
  *snapshot*, no el estado en vivo).
- `screen.rs` concentra las mutaciones de pantalla (impresión, borrado,
  scroll, resize, alt screen) y `parser.rs` implementa `vte::Perform`
  traduciendo secuencias a esas mutaciones. Las respuestas se acumulan en
  `Terminal::responses`.
- **Importante**: para pintar el cursor usa `Terminal::display_cursor()` (el
  cursor del snapshot durante ?2026), nunca `term.cursor` directamente — el
  cursor en vivo está a mitad de un redibujo del TUI.

### App (`app/`)
- `GlyphApp` (mod.rs) posee las pestañas/paneles y el estado de UI. El bucle
  de frame es `eframe::App::update`: drenar PTYs → menús/escapes → atajos →
  entrada → drop de archivos → título → render (barra, terminal, modales,
  toast) → estado de ventana.
- El modelo de paneles (`panes.rs`) es un árbol binario (`PaneNode`) de
  splits sobre un `Vec<Pane>`; cada panel tiene su propio PTY y Terminal.
- La entrada (`input.rs`) clasifica cada evento egui: texto → PTY, teclas
  especiales → `key_to_bytes`, portapapeles con convenciones por SO
  (Ctrl+C = SIGINT vs copiar), atajos de app nunca reenviados al PTY.
- El render (`ui/`) mide la celda una vez por tamaño de fuente, calcula el
  layout de splits (divisores arrastrables) y pinta cada panel por *runs*
  de fondo/texto para minimizar las llamadas al painter.

### Persistencia y shell (`config.rs`, `shell_integration.rs`)
- `config.conf` es un formato plano `clave=valor` con migraciones versionadas
  (cursor/atajos antiguos). Se guarda con permisos 0600.
- `shell_integration.rs` genera los rc-files del prompt unificado
  (`.zshrc`, `bashrc`, hook de PowerShell) con los colores del tema activo,
  expandiendo tokens `@C_*@` vía `expand_tokens`. `pty.rs` apunta el shell a
  ese directorio al hacer spawn.

## Convenciones

- **Cero dependencias siempre que sea posible**: antes de añadir un crate se
  prefiere implementarlo a mano si cabe en pocas líneas (ejemplo canónico:
  `src/i18n.rs`, una tabla de traducciones propia que sustituye a un
  framework de i18n). Las dependencias existentes cubren problemas que sería
  irrazonable reimplementar (UI, PTY, parser VT, fuentes empotradas…).
- **Modular minimalista**: un módulo = una responsabilidad, objetivo < ~800
  líneas; al crecer, se extrae en dos fases (mover verbatim → ajustar
  visibilidad) verificando con `cargo check`/`cargo test` entre fases.

- **Visibilidad**: dentro de `app/`, los tipos y funciones compartidos entre
  submódulos son `pub(super)`; los métodos de `ui/*` (módulos anidados) que
  llama `app::mod` son `pub(in crate::app)`. Los campos privados son visibles
  para los módulos descendientes — úsalo para no exponer de más.
- **API de terminal**: `crate::terminal::*` se re-exporta desde
  `terminal/mod.rs`; el resto del código nunca importa `terminal::parser` etc.
- **Tests**: viven junto al código (`#[cfg(test)] mod tests`). Los de
  `terminal/` alimentan bytes reales (`advance_bytes`) y comparan la rejilla.
- **Verificación antes de un PR**:
  ```bash
  cargo test          # 79+ tests
  cargo clippy        # 0 warnings
  cargo build --release
  ```
  El CI compila y testa Linux, macOS y Windows en cada push.
- **Rendimiento**: nada de clones por frame de estructuras grandes (usa
  `visible_lines_ref`, no `visible_lines`), nada de I/O en el camino de
  render, y cualquier animación debe programar sus propios repaints con
  `request_repaint_after` y asentarse con snap (ver cursor en `ui/pane.rs`).

## Recetas

**Añadir un ajuste**
1. Campo en `AppConfig` + parseo en `load_config` + escritura en `save_config`
   (`config.rs`). Si necesita migración, sigue el patrón
   `*_version` existente.
2. Campo espejo en `GlyphApp` y pásalo en `save_settings` (`app/mod.rs`).
3. UI en la página correspondiente (`settings_ui.rs`) usando
   `settings_section` y guarda con `self.save_settings()`.

**Añadir un atajo**
1. Variante en `Action` (`shortcuts.rs`) con su `id`, `label`,
   `default_binding` y entrada en `ACTIONS`.
2. Maneja la acción en `handle_global_shortcuts` (`input.rs`).
3. Añádelo al grupo correspondiente en `settings_page_atajos` y a la ayuda
   (`settings_page_ayuda`).

**Añadir un tema**
1. Constructor `Theme::xxx` en `terminal/theme.rs` y añádelo a `presets()`.
2. Descripción en `theme_description` (`titles.rs`).

**Añadir una secuencia VT**
1. CSI: rama en `csi_dispatch` (`terminal/parser.rs`); si es un modo
   privado, añade el caso en `'h' | 'l'` y su respuesta en `dec_mode_status`
   (para DECRQM).
2. OSC: rama en `osc_dispatch`; helpers de formato en `encodings.rs`.
3. Añade un test que alimente bytes con `advance_bytes` y verifique la
   rejilla o `responses`.

**Añadir un comando de menú (macOS)**
1. Variante en `MenuCommand` (`macos_window.rs`) con su `tag` en ambas
   direcciones.
2. Ítem en `install_menu` con tecla y modificadores.
3. Manejo en `handle_macos_menu` (`input.rs`) + `ctx.request_repaint()`.
