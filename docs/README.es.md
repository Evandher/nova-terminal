# Nova Terminal

Aplicación de escritorio Rust para Windows 11, sin Electron, Tauri ni WebView.
Terminal ConPTY real y emulación VT con Alacritty. Proyecto en desarrollo activo;
consulte [TRACKER.md](../TRACKER.md) para las verificaciones y limitaciones de esta versión.

## Ejecutar

### Instalador para Windows 11 x64

1. Descarga [Nova Terminal v0.1.3](https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-Setup-win11-x64.exe) y ejecuta el instalador.
2. Elige si quieres un acceso directo en el escritorio y pulsa **Instalar**.
3. Abre **Nova Terminal** desde Inicio. Se instala solo para tu cuenta, sin permisos de administrador.

El instalador no tiene firma digital y Windows SmartScreen puede mostrar un aviso.
Comprueba el [SHA-256 del instalador](https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-Setup-win11-x64.exe.sha256) con PowerShell antes de ejecutarlo.

```powershell
Get-FileHash .\NovaTerminal-Setup-win11-x64.exe -Algorithm SHA256
```

Para actualizar, guarda tu trabajo, cierra Nova y ejecuta el instalador nuevo.
Las sesiones guardadas, los temas y el historial permanecen en
`%LOCALAPPDATA%\Programs\Nova Terminal\data`, incluso al desinstalar desde
**Configuración → Aplicaciones → Aplicaciones instaladas**.

Si vienes del ZIP, cierra la versión portable y copia su carpeta `data` a
`%LOCALAPPDATA%\Programs\Nova Terminal\` antes de abrir la versión instalada.
Si ya hay datos en el destino, respalda ambas carpetas antes de copiar.
Los procesos de las terminales abiertas no se transfieren.

### Versión portable

Descarga el [ZIP portable v0.1.3](https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/NovaTerminal-win11-x64.zip) y su [SHA-256](https://github.com/Evandher/nova-terminal/releases/download/v0.1.3/SHA256SUMS.txt).

Nova abre con **Luna**. Cambia a **Bosque** o **Alba** desde la barra superior.
Para crear una paleta propia, abre **Configuración → Apariencia → Crear tema**.
La [guía de temas](THEMES.md) explica cómo compartir archivos TOML.

![Nova Terminal con Luna](assets/luna-workspace.png)

| Bosque | Alba |
| --- | --- |
| ![Bosque](assets/luna-bosque.png) | ![Alba](assets/luna-alba.png) |

[Configuración](assets/luna-appearance.png) · [Creador de temas](assets/luna-creator.png) · [Paneles divididos](assets/luna-split.png) · [Markdown](assets/luna-markdown.png) · [Paleta](assets/luna-palette.png)

Si ya usas Nova, ciérrala y respalda `data/` antes de extraer la nueva versión.
Conserva esa carpeta en su sitio para recuperar las sesiones y preferencias.

Descomprima el ZIP portable en una carpeta con permiso de escritura y ejecute
`NovaTerminal.exe`. En el proyecto fuente, el ejecutable está en
`dist\NovaTerminal.exe`. Mantenga la carpeta `shell\` junto al ejecutable.
Puede abrir un proyecto pasando su directorio como primer argumento:

```powershell
# Desde la carpeta descomprimida del ZIP
.\NovaTerminal.exe 'D:\mis-proyectos\ejemplo'
```

PowerShell 7, Windows PowerShell, CMD y Git Bash se abren desde la flecha junto al botón **+**.
PowerShell 7 y Git Bash deben estar instalados; los errores aparecen en la barra
inferior. Las sesiones comienzan sin cargar perfiles para reducir el arranque.
Puede cargar su perfil manualmente dentro del shell. No se cambia la política
de ejecución ni los perfiles del usuario. UTF-8 se configura sólo en la sesión.

Ctrl+K abre la paleta. Ctrl+Shift+T crea una terminal. Ctrl+S guarda el documento.

Elige **Cerrar sin guardar** para descartar los cambios al cerrar un documento
o salir de Nova Terminal. **Cancelar** mantiene los cambios abiertos.

En el split, los encabezados **Izquierda** y **Derecha** identifican cada terminal.
Al seleccionar una pestaña visible, esta conserva su lado. Si seleccionas
otra, se muestra en el panel activo.

El explorador muestra la carpeta de la terminal activa. Pulsa el nombre de
la carpeta para fijar otra solo para esa sesión. **Seguir directorio de la terminal**
vuelve a usar el directorio que informa la shell. Fijar una carpeta cambia
la vista del explorador y la shell sigue trabajando en su propio directorio.
Arrastre para seleccionar texto; Ctrl+Shift+C copia. Ctrl+V pega con bracketed
paste cuando el programa lo solicita. Shift permite seleccionar en TUIs que
capturan el ratón. Arrastre los separadores para redimensionar paneles.

El árbol carga directorios al expandirlos. El menú contextual permite crear,
renombrar, eliminar archivos y directorios vacíos, o ejecutar scripts con
confirmación. La ejecución rechaza scripts con cambios locales sin guardar.
El editor admite texto UTF-8 de hasta 4 MiB y resaltado con Syntect. Markdown
ofrece edición, preview y vista dividida. Los cambios externos recargan archivos
limpios; un buffer modificado conserva su texto y exige resolver el conflicto.
No se sobrescriben cambios externos silenciosamente.

Los bloques e historial se obtienen de PowerShell + PSReadLine y Git Bash;
la pantalla alternativa de TUIs queda fuera del texto de los bloques. El historial
nativo del shell sigue funcionando y se guarda en `data\workspaces\`.
CMD conserva su historial nativo, pero no aporta bloques ni historial a la UI.
La biblioteca permite copiar o insertar sin Enter; el texto multilínea requiere
bracketed paste para insertarlo directamente. El historial de la UI conserva
hasta 1.000 comandos por proyecto y los bloques vivos hasta 100 × 128 KiB.

## Compilar

Desde el proyecto fuente: Rust estable x64 MSVC, Visual C++ Build Tools y Windows SDK.
No hacen falta Node.js ni un navegador.

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
Copy-Item shell target\release -Recurse -Force
```

En esta máquina ya está instalada una toolchain local. También puede ejecutar:

```powershell
.\build.ps1 -Test -Release
```

El script configura sólo el proceso actual y utiliza herramientas ya instaladas.
La configuración de Cargo enlaza CRT estático: el portable no requiere instalar
Visual C++ Redistributable. Windows 11 aporta ConPTY y las DLL del sistema.

Copie `target\release\nova-terminal.exe` y `shell\` al mismo directorio para
crear una distribución portable. La toolchain local `.tools\` y `target\` son
exclusivamente de desarrollo y no se distribuyen.

## Arquitectura y dependencias

`app.rs`: winit, egui, renderizado software softbuffer y paneles.
`terminal.rs`: portable-pty/ConPTY, Alacritty, teclado, integración del shell.
`terminal_view.rs`: grid visible, selección, ratón y entrada de terminal.
`markdown.rs`: Markdown renderizado y caché de preview.
`document.rs`: buffers, guardado y protección contra cambios externos.
`state.rs`: configuración TOML portable. `platform.rs`: shells y Git.

Se verificó egui 0.34 con egui_software_backend 0.0.3; este backend requiere
exactamente la familia egui 0.34. softbuffer 0.4 y winit 0.30 comparten raw-window-
handle 0.6. Cargo.lock fija las versiones resueltas. Fuentes de compatibilidad:
https://docs.rs/crate/egui_software_backend/0.0.3/source/Cargo.toml.orig
https://docs.rs/alacritty_terminal/0.25.1/
https://docs.rs/portable-pty/0.9.0/

Se usa Git CLI en un hilo separado para aprovechar Git ya instalado y evitar
el peso de gix en esta versión. El editor usa String porque egui TextEdit requiere
un buffer contiguo; no se añade Ropey para mantener dos copias sincronizadas.
No se necesita SQLite para el estado acotado inicial. wgpu queda fuera de la
compilación: el renderer software funciona sin aceleración ni transparencias.
El árbol y la pantalla de terminal dibujan sólo contenido visible. TextEdit aún
compone el buffer completo del editor, limitado a 4 MiB; no es un editor para logs
gigantes. Los archivos binarios o con otra codificación se rechazan expresamente.

## Rendimiento y privacidad

Renderizado por eventos, máximo 30 FPS en modo VM por defecto, sin parpadeo de
cursor. notify usa eventos nativos, sin escaneos periódicos. Scrollback por
terminal: 2.000 líneas configurable. Métricas del proceso cada diez segundos en modo VM (cinco en modo normal),
excluyendo procesos hijos. No hay telemetría ni conexiones externas de la app.
Datos portables en `data\` junto al ejecutable. Los comandos pueden contener
información sensible; proteja esa carpeta igual que el historial del shell.
`data\startup-ms.txt` registra tiempo desde entrada al bucle nativo hasta la
primera presentación de imagen; no incluye el cargador del sistema operativo.

Los objetivos de 60 MB RAM, 0,5% CPU y 500 ms de arranque deben comprobarse en
cada VM. TRACKER.md registra resultados medidos, nunca valores simulados.

Ejecute `scripts\measure.ps1` para una muestra reproducible con ventana nativa
oculta, renderizado software real y procesos hijos excluidos. Use `-Visible`
para medir con ventana visible; los movimientos del ratón y la interacción
durante la muestra consumen CPU y dejan de representar reposo. La app genera
`dist\benchmark.json` y `dist\data\render-diagnostics.txt`. En modo benchmark
también exporta su propio framebuffer a `render-check.bmp`, sin capturar el
escritorio ni otras ventanas.

## Alcance de la primera versión

Verificada con procesos reales de los cuatro shells y una TUI de prueba que
comprueba entrada, Unicode, truecolor, pantalla alternativa y resize. Las
versiones locales Claude Code 2.1.306 y Codex CLI 0.164.0 están presentes, pero
no se han probado sesiones autenticadas completas con estos agentes. La terminal
implementa VT tradicional y desambiguación básica CSI-u; las extensiones completas
del protocolo Kitty todavía requieren trabajo. No hay divisiones anidadas, preview
de imágenes Markdown ni Git stage/commit. El visor de Git cubre cambios rastreados;
los archivos nuevos aparecen en status y se pueden abrir en el editor.
