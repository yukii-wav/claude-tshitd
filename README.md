# Cliente Ligero (prototipo)

## Requisitos (Windows)
- Rust (https://rustup.rs)
- Microsoft C++ Build Tools
- WebView2 (normalmente ya viene en Windows 10 y 11)

## Ejecutar
    cargo install tauri-cli --version "^2" --locked
    cargo tauri dev      # pruebas
    cargo tauri build    # instalador optimizado

## Medir memoria
En el Administrador de tareas suma también los procesos WebView2 de la app,
y compara con Discord y con tu navegador en el mismo servidor.

## Pendiente
Notificaciones nativas, atajo global para hablar, inicio con el sistema.
