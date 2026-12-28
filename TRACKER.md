# Nova Terminal

## v0.1.3 · Luna

- [x] Instalador por usuario en español e inglés, Inicio y escritorio opcional.
- [x] Prueba automatizada en Windows de instalación, reinstalación y desinstalación con conservación de datos.
- [ ] Firma de código del instalador con certificado de editor.

- [x] Luna por defecto, Bosque y Alba, densidad y paisaje opcional.
- [x] Temas TOML v1, importación, creación, copia y selección por proyecto.
- [x] Seis secciones de preferencias, paleta, explorador, terminal, editor y vistas de herramientas.
- [x] Compatibilidad de sesiones antiguas y protección de cambios en archivos.
- [x] 17 pruebas, formato, Clippy y compilación release en Windows.
- [x] Capturas nativas y [comparación de rendimiento](PERFORMANCE.md).
- [ ] Probar con Claude Code y Codex autenticados en una VM limitada.
- [ ] El primer lanzamiento completo sigue superando los 500 ms en las muestras locales.

## v0.1.2

## Split y explorador por sesión

- Cada panel identifica su terminal y conserva su lado al cambiar el foco.
- El explorador sigue al panel activo y permite fijar una carpeta por sesión.
- El encabezado usa el mismo logo que la ventana y el ejecutable.
- La barra de tareas recibe el icono nativo del ejecutable y una identidad estable para Nova.
- Los avisos de cierre permiten descartar los cambios sin guardar del documento
  o de toda la aplicación.

## Rediseño Nova Graphite

- [x] Tema consistente, tipografía jerarquizada y superficies opacas.
- [x] Barra nativa de Windows integrada por color; controles y Snap nativos.
- [x] Actividades, explorador virtualizado con iconos vectoriales y estados.
- [x] Pestañas propias, botones discretos, tooltips y menús contextuales.
- [x] Paneles y split ajustables, separadores finos y barra de estado compacta.
- [x] Paleta buscable con flechas/Enter/Escape y cierre exterior.
- [x] Editor y Markdown con estilos compartidos; icono propio incrustado en el exe.
- [x] Sin dependencias de runtime nuevas; diez pruebas críticas y Clippy verificados.
- [x] Comparación real: 45,15 → 46,29 MiB; CPU 0,156% de un núcleo en ambas muestras;
  nueve frames totales en ambos benchmarks, sin bucle de repintado.
- Detalles y capturas en [docs/UI_REDESIGN.md](docs/UI_REDESIGN.md).

## Publicación open source

- [x] README principal en inglés, documentación en español y captura real.
- [x] Licencia MIT y avisos de las dependencias fijadas en Cargo.lock.
- [x] Guía de contribución, changelog, política de seguridad y plantillas de issues/PR.
- [x] Workflow de Windows para formato, Clippy, pruebas ConPTY y portable.
- [x] Exclusión de datos, historial, toolchain, cachés y artefactos del repositorio.
- La ejecución de CI se consulta en la pestaña Actions del repositorio; sus
  resultados no se confunden con las verificaciones locales.

## Funcional y verificado

- [x] Rust nativo: winit + egui + softbuffer, sin navegador ni GPU obligatoria.
- [x] ConPTY con PowerShell 7, Windows PowerShell, CMD y Git Bash reales.
- [x] UTF-8, ANSI, RGB, pantalla alternativa, resize y entrada real de TUI.
- [x] Pestañas, dos terminales divididas y paneles ajustables/ocultables.
- [x] Árbol perezoso con filas virtualizadas y operaciones reales de archivo.
- [x] Editor, resaltado diferido/caché, Markdown edit/preview/split.
- [x] Watcher nativo, recarga externa, conflictos, guardado y recuperación.
- [x] Persistencia por proyecto: archivos, shells, directorios, foco y preferencias.
- [x] Hooks PowerShell/Bash; bloques e historial buscable con persistencia.
- [x] Biblioteca editable, paleta Ctrl+K, Git status/diff y CPU/RAM del proceso.
- [x] Scripts con confirmación y lanzamiento que no pierde entrada al arrancar.
- [x] CRT estático: dumpbin confirma únicamente DLL de Windows.
- [x] Diez pruebas: archivos/conflictos, watcher, TOML, Markdown, VT, teclado,
  cuatro shells y TUI interactiva con Unicode/RGB/pantalla alternativa/resize.
- [x] Clippy sin advertencias y compilación release.
- [x] Inspección del framebuffer real del renderizador software.

## Límites de esta versión

- [ ] Validar sesiones autenticadas completas con Claude Code y Codex.
  Se detectaron Claude Code 2.1.306 y Codex CLI 0.164.0; no se enviaron prompts.
- [ ] Protocolo Kitty completo e IME avanzado; VT tradicional y CSI-u básico ya
  funcionan. La cobertura de glifos depende de la fuente elegida.
- [ ] Bloques e historial de UI para CMD; su historial nativo sigue disponible.
- [ ] Virtualización interna del editor: TextEdit compone buffers de hasta 4 MiB.
- [ ] Divisiones anidadas y restauración de todos los tamaños de panel.
- [ ] Imágenes Markdown; HTML activo no se ejecuta.
- [ ] Diff de untracked y operaciones stage/commit de Git.
- [ ] Pruebas de rendimiento en una VM Windows 11 con pocos recursos.

## Rendimiento y entrega

Resultados y metodología en PERFORMANCE.md. Las muestras excluyen procesos
hijos y distinguen CPU por núcleo de CPU normalizada por máquina. Las muestras
con movimiento de ratón no se consideran reposo. La medición oculta renderiza
realmente y rechaza datos de arranque de ejecuciones anteriores.

`build.ps1 -Test -Release` compila y genera el portable. `scripts/measure.ps1`
realiza una medición; `-Visible` permite comprobar la ventana visible.
`scripts/package.ps1` empaqueta sólo binario, shell y documentación. El ZIP
excluye datos, historial, fuentes, toolchain y cachés; SHA256SUMS.txt contiene
las sumas de verificación. No se instalan servicios ni se modifica el PATH global.
