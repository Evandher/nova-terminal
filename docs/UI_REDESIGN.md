# Luna · v0.1.3

La interfaz usa los colores del prototipo HTML en Rust y egui. La ventana de
Windows conserva el título, Snap, controles y el icono de la aplicación. La
barra interior dibuja el símbolo de Nova en el acento del tema. Se usan Segoe UI
y Cascadia Mono cuando están instaladas, con las fuentes de egui como respaldo.
La fuente monoespaciada configurada por el usuario mantiene prioridad.

![Luna](assets/luna-workspace.png)
![Apariencia](assets/luna-appearance.png)
![Creador](assets/luna-creator.png)
![División de terminales](assets/luna-split.png)

El prompt y la salida corresponden al shell real. Los bloques consultables usan
la integración existente de PowerShell y Bash. No se insertan comandos, métricas
ni nombres de agentes de ejemplo. La ilustración de 512 × 68 píxeles se calcula
una vez y se comparte entre paneles. Los colores de la terminal, Markdown y
el editor se actualizan al cambiar la paleta. Las pantallas de Git, historial,
bloques y biblioteca se cierran con Esc. Los procesos siguen activos.

Véanse [los temas](THEMES.md), [las muestras](benchmarks/luna.csv) y
[el análisis de rendimiento](../PERFORMANCE.md). El informe anterior sigue abajo.

# Nova Graphite — interfaz y rendimiento

Rediseño visual del 10 de diciembre de 2026. La terminal sigue usando ConPTY y
Alacritty; el editor, la persistencia, Git, los watchers y la protección de archivos
conservan sus implementaciones. Los cambios se concentran en la presentación.

## Identidad y componentes

- Grafito opaco con acento jade, superficies diferenciadas y bordes finos.
- Tipografía proporcional para navegación y monoespaciada configurable para código
  y terminal. Jerarquía de etiquetas, rutas, títulos, contenido y estado.
- Barra de título nativa de Windows con colores integrados a la interfaz: Windows
  mantiene los botones del sistema, Snap, menú de sistema y redimensionamiento.
- Barra de actividades con iconos vectoriales ligeros y estados activos.
- Árbol virtualizado con iconos por extensión, guías de sangría, selección, hover,
  cambios sin guardar y conflictos. Las operaciones y menús existentes se mantienen.
- Pestañas de terminal/documentos con indicador jade, cierres discretos, tooltips
  y menús contextuales. Los buffers modificados conservan la protección al cerrar.
- Separadores redimensionables finos; acciones de terminal agrupadas en el menú.
- Barra de estado compacta con proyecto, Git, shell, UTF-8 y recursos del proceso.
- Paleta con búsqueda, categorías, selección por teclado, Enter, Escape y cierre
  al hacer clic fuera. El cursor de texto no parpadea.
- Editor sin caja negra predeterminada; preview de Markdown con el mismo sistema
  de espaciado y colores. Reglas y citas evitan depender de glifos decorativos.
- Icono Nova en ventana, barra de tareas y recurso del ejecutable. Se distribuyen
  ICO de varias resoluciones y un buffer RGBA de 64×64; no hay decoder en runtime.

Los tokens visuales e iconos están centralizados en `src/theme.rs`; `src/brand.rs`
gestiona la identidad de ventana. `build.rs` utiliza el compilador de recursos del
SDK de Windows ya requerido para compilar el proyecto. Cargo.lock y las dependencias
de runtime se mantienen. No se añaden fuentes de iconos, frameworks de estilos,
WebViews, desenfoques, transparencias de panel ni temporizadores de animación.

## Comparación real antes/después

Misma máquina Windows 11 x64, 16 procesadores lógicos, renderer software, viewport
1280×800, modo VM, un PowerShell 7 y dos documentos restaurados. Ventana nativa
oculta con layout, rasterización y presentación de frames reales. CPU del proceso
muestreada durante unos 10 segundos después de cinco de calentamiento, excluyendo
los shells y demás procesos hijos. Son muestras locales, no una garantía para una VM.

| Medida | Antes | Después |
| --- | ---: | ---: |
| RAM working set | 45,15 MiB | 46,29 MiB |
| Memoria privada | 30,20 MiB | 31,98 MiB |
| CPU respecto a un núcleo | 0,156% | 0,156% |
| CPU normalizada por máquina | 0,010% | 0,010% |
| Frames en el benchmark completo | 9 | 9 |
| Entrada a la app → primer frame | 219 ms | 197 ms |
| Lanzamiento externo → señal de frame | 568,6 ms | 1.668,3 ms |
| Ejecutable | 8.185.856 bytes | 8.372.224 bytes |

El aumento observado es **1,14 MiB de RAM, aproximadamente 2,5%**. No se observa
un aumento de CPU en estas muestras. La resolución del contador y la corta ventana
de medición no permiten afirmar igualdad exacta ni mejoras pequeñas.

El lanzamiento externo varió entre muestras y la muestra posterior fue más lenta;
no se presenta como una mejora. Incluye creación/carga del proceso y observación de
la señal desde PowerShell. El objetivo original de arranque completo <500 ms sigue
sin darse por cumplido. El trabajo de este incremento prioriza RAM/CPU en reposo y
conserva el arranque medido desde la entrada a la app por debajo de 250 ms.

## Investigación de repintado en reposo

Los nueve frames incluyen arranque, salida inicial del shell y actualización de
métricas. Los diagnósticos antes/después muestran que el loop vuelve a esperar
eventos; no aparece una sucesión continua de frames. Los controles nuevos dibujan
primitivas sólo dentro de un frame solicitado. Las barras de scroll son fijas y
discretas; se deshabilitan animaciones, sombras de popups y parpadeo de cursores.

La paleta abierta también se comprobó con nueve frames totales. El split produce
algunos frames adicionales al iniciar el segundo ConPTY. Son eventos de arranque,
no un temporizador de repintado. La revisión de Markdown utiliza el preview real
y conserva la carga diferida del resaltado.

Datos: [antes](benchmarks/ui-before.json), [después](benchmarks/ui-after.json),
[diagnóstico anterior](benchmarks/ui-before-render.txt) y
[diagnóstico posterior](benchmarks/ui-after-render.txt).

## Capturas del renderer real

### Workspace

![Nova Graphite: actividades, árbol, terminal y editor](assets/screenshot.png)

### Paleta

![Paleta de comandos](assets/ui-palette.png)

### Markdown

![Preview de Markdown](assets/ui-markdown.png)

### Referencia anterior

![Interfaz anterior](assets/ui-before.png)

Las imágenes exportan exclusivamente el framebuffer cliente de la aplicación. La
barra nativa del sistema queda fuera de esa superficie. No se usan mockups ni se
inventa salida de terminal.

## Validación y reproducción

- Diez pruebas críticas aprobadas: archivos/conflictos, watcher nativo, TOML,
  Markdown, teclado, los cuatro shells reales y una TUI Unicode/RGB/resize.
- Compilación release, formato y Clippy sin advertencias.
- Icono ICO validado en siete resoluciones y sección `.rsrc` presente en el exe.
- Revisiones de workspace, paleta, preview Markdown y split con ConPTY reales.

```powershell
.\build.ps1 -Test -Release
.\scripts\measure.ps1
.\scripts\measure.ps1 -Review palette
.\scripts\measure.ps1 -Review markdown
.\scripts\measure.ps1 -Review split
```

Cada modo genera `dist/benchmark-<modo>.json` y `dist/review-<modo>.bmp`. Las vistas
temporales de revisión no reemplazan la sesión guardada. La configuración normal,
historial, fuentes, scrollback y teclas del terminal se conservan.
