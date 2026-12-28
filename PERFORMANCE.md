# Luna · comparación local con v0.1.2

Tres ejecuciones de cada binario release en Windows 11 x64 build 26300, con
16 procesadores lógicos. Se usaron carpetas de datos separadas de la instalación,
una sesión de PowerShell 7, el proyecto de Nova, ningún documento abierto y modo VM.
La ventana de 1280 × 800 estaba oculta. Se presentó el framebuffer por software
real y se excluyeron los hijos. Cada muestra de CPU dura unos 10 s tras 5 s de
estabilización. El benchmark termina después de unos 20 s. La comparación incluye
el binario publicado por CI y el compilado localmente, con sus respectivas shells.

| Mediana | v0.1.2 publicada | Luna local |
| --- | ---: | ---: |
| RAM residente | 26,50 MiB | 29,64 MiB |
| Memoria privada | 11,64 MiB | 15,07 MiB |
| CPU de un núcleo | 0,156 % | 0,156 % |
| Entrada a Nova hasta presentar | 92 ms | 90 ms |
| Lanzamiento hasta señal observada | 126 ms | 120,5 ms |

[Las seis muestras](docs/benchmarks/luna.csv) muestran un incremento mediano
de 3,14 MiB de RAM residente. El máximo de Luna fue 35,38 MiB y 0,312 % de CPU.
Se registraron nueve cuadros por ejecución de Luna, debidos al arranque, a
eventos del PTY, a Git y a métricas. No se observó repintado continuo.
Los primeros lanzamientos excedieron el objetivo de 500 ms en ambas versiones
(1566,2 y 916,4 ms). Los siguientes de Luna tardaron 108,9 y 120,5 ms.
La medición externa incluye la creación del proceso y la detección del marcador.
No se aisló la causa de la diferencia. No se ha probado en una VM restringida.

Para reproducir, copia cada ejecutable junto a su carpeta shell en un directorio
de prueba sin sesiones personales. Ejecuta `./scripts/measure.ps1 -Executable RUTA`
desde PowerShell 7. Las cifras históricas de abajo usan otra carga de trabajo.

# Mediciones reales — Nova Terminal 0.1.0

La comparación del rediseño Nova Graphite está documentada por separado en
[docs/UI_REDESIGN.md](docs/UI_REDESIGN.md), con datos crudos antes/después y
capturas del framebuffer. Conserva las cifras históricas de esta página como
referencia de la primera versión.

Muestra del 10 de diciembre de 2026, Windows 11 x64 (build 26300), 16 procesadores
lógicos. Release Rust 1.100.1, optimización de tamaño, LTO y CRT estático.
Renderer software sin caché de primitivas, viewport 1280 × 800, modo VM a 30 FPS
máximos, un PowerShell 7 sin perfil y dos documentos restaurados. La ventana
nativa permanece oculta durante la muestra para evitar entradas de ratón, pero
se ejecutan realmente el layout, emulador y renderer y se presenta su framebuffer.
Los procesos hijos del shell y sus recursos se excluyen.

| Medida | Resultado | Objetivo / interpretación |
| --- | ---: | --- |
| RAM working set | 45,46 MiB ≈ 47,67 MB | Inferior a 60 MB en esta muestra |
| Memoria privada comprometida | 30,95 MiB | Dato adicional; no equivale a working set |
| CPU respecto de un núcleo | 0,156% | Inferior a 0,5% durante la muestra |
| CPU normalizada por 16 procesadores | 0,010% | Comparable con el porcentaje agregado del sistema |
| Entrada a app → primer frame presentado | 209 ms | Excluye cargador y creación del proceso |
| Lanzamiento externo → señal del primer frame | 1.975,5 ms | **No cumple el objetivo de arranque completo <500 ms** |
| Duración de muestra de CPU | 10,02 s | Tras cinco segundos de calentamiento |
| Frames totales del benchmark | 9 | Arranque + métricas; no hay bucle continuo de repintado |
| Ejecutable medido | 8.185.856 bytes | Aproximadamente 7,81 MiB; sólo DLL de Windows |

La medida externa incluye creación del proceso, carga antes de entrar a Rust,
primera presentación, escritura de la señal y observación desde PowerShell.
No se atribuye la diferencia a una causa concreta sin un perfil de arranque del
sistema. El arranque completo todavía necesita investigación y validación en la
VM objetivo. Una muestra corta tampoco prueba que se mantengan estos valores
con muchos shells, scrollback lleno o archivos grandes. No se extrapolan cifras
de esta máquina a una VM con menos memoria o CPU.

## Verificación y reproducción

```powershell
.\build.ps1 -Test -Release
.\scripts\measure.ps1
# Variante visible: no interactuar ni mover el ratón sobre la ventana durante la muestra
.\scripts\measure.ps1 -Visible
```

`dist/benchmark.json` contiene la última muestra. `data/startup-ms.txt` se valida
por fecha para rechazar señales de otra ejecución. `data/render-check.bmp`
exporta exclusivamente el framebuffer de la aplicación; no captura el escritorio.
`data/render-diagnostics.txt` registra los primeros eventos de repintado y el total
de frames. `exit-loop.txt` y `exit-drop.txt` confirman que termina el bucle y se
liberan los recursos. El benchmark final acabó con código cero sin matar procesos.

## Desviaciones detectadas y corregidas

- El primer renderer repintaba al recibir cada RedrawRequested y programaba otro
  frame: consumió 8,12% de un núcleo. Se eliminó ese ciclo.
- La caché de primitivas llevó algunas muestras con editor a 60,71 MiB. Se eliminó
  esa caché para priorizar memoria; el layout de texto y Markdown conserva caché.
- Las muestras con movimiento de ratón midieron interacción, no reposo; se
  identificaron en el diagnóstico de eventos y no se usan como resultado final.
- Una ventana oculta no recibe WM_PAINT automáticamente. El benchmark ejecuta
  ahora el renderer explícitamente; se descarta la muestra de 18,25 MiB sin frames.
- Se reprodujo el bloqueo de salida de winit 0.30.13 en Windows al pedir exit desde
  about_to_wait con ControlFlow::Wait. La salida cambia a Poll únicamente al
  finalizar; la operación normal sigue esperando eventos. La regresión se
  comprueba ejecutando el benchmark completo, incluyendo su cierre.

El problema de salida coincide con el reporte de eventos retenidos de winit:
https://github.com/rust-windowing/winit/issues/4860

## Límites todavía pendientes

No se ha validado una sesión autenticada completa con Claude Code o Codex ni una
VM de pocos recursos. El editor compone buffers completos de hasta 4 MiB; la
terminal, el árbol y el historial dibujan sus filas visibles. El scrollback se
limita a 2.000 líneas por defecto, configurable. Las métricas se actualizan cada
diez segundos en modo VM y cinco en modo normal. El cursor del editor y de la
terminal no parpadea para evitar repintados innecesarios.
