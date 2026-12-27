# VoxBoost

Utilidad ligera y gratuita para Windows 10/11 que permite superar el límite del **100% de volumen del sistema (hasta 300%)** y aplicar un filtro de **claridad vocal en tiempo real** con protección anti-distorsión. Ideal para películas y series con audio bajo en Plex, navegadores o reproductores locales.

[![Licencia: MIT](https://img.shields.io/badge/Licencia-MIT-yellow.svg)](LICENSE)
[![Plataforma: Windows 10/11](https://img.shields.io/badge/Plataforma-Windows%2010%2F11-0078D6.svg)](#requisitos)

> **Descargas:** Disponibles en [GitHub Releases](https://github.com/gab8mar/voxboost/releases) (instalador `.exe` NSIS).

---

## Características principales

- **Deslizador unificado 0% – 300%:**
  - `0% – 100%`: Controla directamente el volumen maestro de Windows vía **WASAPI** (`IAudioEndpointVolume`) con `Preamp: 0.0 dB`.
  - `101% – 300%`: Fija el volumen nativo en `100%` y aplica ganancia digital progresiva (`+0.1 dB` a `+18.0 dB`) mediante **Equalizer APO**.
  - Sincronización bidireccional con las teclas multimedia del teclado.
- **Voz Nítida (Modo Cine):**
  - Filtro paso-alto: `85 Hz` (`Q: 0.707`).
  - Realce vocal: `2200 Hz`, `+5.0 dB` (`Q: 1.0`).
  - Limpieza de graves medios: `300 Hz`, `-2.5 dB` (`Q: 1.2`).
  - Compresión/nivelación para controlar picos altos.
- **Limitador Anti-Distorsión:** Limitación estricta a `-0.5 dB` (activado por defecto).
- **Perfiles rápidos:** `Normal`, `Cine / Plex` (150%, Voz Nítida ON, Limitador ON) y `Boost Máximo` (hasta 300%, Voz Nítida ON, Limitador ON).
- **Flyout AMOLED en bandeja del sistema:** Interfaz compacta (`320px × 410px`) sobre la barra de tareas, con auto-ocultado al perder foco y persistencia de estado en `AppData`.
- **Auto-apertura inteligente (`--watcher`):** Modo ultraligero opcional (~2 MB de RAM, sin cargar WebView2) que vigila navegadores (YouTube/streaming), Plex y reproductores locales para abrir VoxBoost automáticamente cuando los usas.
- **Actualizaciones opcionales (100% offline-safe):** Al iniciarse comprueba en segundo plano si existe una nueva versión en GitHub Releases y pregunta antes de descargar; si no hay internet, ignora el chequeo y sigue funcionando con total normalidad.

---

## Esquema de uso

```text
┌─────────────────────────────────────┐
│  VoxBoost                  [Cine]   │
│                                     │
│  Volumen: 150%   (+4.5 dB Boost)    │
│  [━━━━━━━━━━●━━━━━━━━━━━━━━] 300%   │
│                                     │
│  [✓] Voz Nítida (Modo Cine)         │
│  [✓] Limitador Anti-Distorsión      │
│                                     │
│  [ Normal ] [ Cine/Plex ] [ Máximo ]│
└─────────────────────────────────────┘
```

---

## Requisitos

- **Windows 10 / 11** (64-bit).
- **[Equalizer APO](https://sourceforge.net/projects/equalizerapo/)** (requerido para el rango 101%–300% y los filtros DSP).
- Para desarrollo: Rust (MSVC), Node.js 20+, WebView2 Runtime.

---

## Estructura del proyecto

```text
voxboost/
├── src/                      # Frontend React + TypeScript + Tailwind
│   ├── components/           # Componentes del flyout AMOLED
│   ├── hooks/                # Hooks de sincronización con Tauri
│   ├── types/                # Tipos TypeScript compartidos
│   ├── App.tsx
│   ├── index.css
│   └── main.tsx
├── src-tauri/                # Backend Rust + Tauri v2
│   ├── capabilities/         # Permisos de ventana Tauri v2
│   ├── icons/                # Iconos de app e instalador (.ico / .png)
│   ├── src/
│   │   ├── audio/            # Control nativo WASAPI
│   │   ├── dsp/              # Generación de voxboost.txt y detección de APO
│   │   ├── state/            # Estado y persistencia JSON en AppData
│   │   ├── tray/             # System Tray y posicionamiento del flyout
│   │   ├── commands.rs       # Comandos IPC expuestos al frontend
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── .github/workflows/        # CI/CD para GitHub Releases (Fase 4)
├── LICENSE
└── README.md
```

---

## Desarrollo local

```powershell
# Instalar dependencias frontend
npm.cmd install

# Ejecutar en modo desarrollo
npm.cmd run tauri dev

# Compilar instalador NSIS (.exe)
npm.cmd run tauri build
```

---

## Plan de fases

- [x] **Fase 1:** Estructura del proyecto, React + Tailwind + Tauri v2, Git (`main`/`develop`) y licencia MIT.
- [x] **Fase 2:** Motor de audio WASAPI (0–100%), integración Equalizer APO (101–300%, EQ vocal, limitador) y comandos IPC.
- [x] **Fase 3:** System Tray, posicionamiento del flyout, UI AMOLED completa y persistencia JSON.
- [x] **Fase 4:** Auto-inicio con Windows, configuración NSIS y workflow de GitHub Releases.

---

## Publicar un Release (CI/CD)

El workflow [`.github/workflows/release.yml`](.github/workflows/release.yml) compila automáticamente el instalador NSIS `.exe` en `windows-latest` y lo publica en GitHub Releases al subir un tag `v*`:

```powershell
git checkout main
git tag v1.0.0
git push origin v1.0.0
```

---

## Licencia

Distribuido bajo la licencia [MIT](LICENSE).
