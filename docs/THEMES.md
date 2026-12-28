# Temas de Nova Terminal

En Nova Terminal v0.1.3, pulsa el nombre del tema en la barra superior.
También puedes usar **Ctrl+K → Apariencia y temas**. La selección se guarda por
proyecto al cerrar Nova o cambiar de espacio de trabajo. Los archivos de temas
se comparten entre los proyectos de esta instalación portable.

| Diseño | Paleta | Pestañas | Densidad inicial |
| --- | --- | --- | --- |
| [Luna](themes/luna.toml) | Grafito y lavanda | Indicador superior | Normal |
| [Bosque](themes/bosque.toml) | Verde profundo y menta | Redondeadas | Amplia |
| [Alba](themes/alba.toml) | Marfil y cobre | Subrayadas | Compacta |

El paisaje es estático y se genera en Rust. Puedes ocultarlo en Apariencia.
La terminal dispone del espacio completo del panel al detectar pantalla alternativa,
modo de ratón de una TUI, desplazamiento del historial o tres comandos integrados.
Los colores RGB explícitos de los programas se conservan.

## Crear y compartir

1. Selecciona una base. Ajusta la densidad y la ilustración antes de crear la copia.
2. En **Configuración → Apariencia → Crear tema**, pulsa las muestras para ajustar
   los diez colores. Comprueba el resultado en la muestra de terminal.
3. Escribe un nombre único, por ejemplo **Cielo azul**, y pulsa **Guardar y aplicar**.
   Nova crea `data/themes/Cielo azul.toml` junto al ejecutable.
4. Comparte ese archivo o usa **Copiar TOML** para obtener el contenido del tema activo.
   Comparte solo el tema. El resto de `data` puede contener rutas, sesiones e historial.

Para importar una paleta local pulsa **Importar TOML**, pega la ruta al archivo,
pulsa **Importar** y revisa los colores. Guarda la copia con un nombre disponible.
También puedes copiar archivos a `data/themes/` y pulsar **Actualizar lista**.
Para recargar los colores de un tema modificado, vuelve a seleccionarlo.

## Formato v1

El formato coincide con el exportador del prototipo HTML. Usa UTF-8, hasta 16 KiB,
un nombre de archivo sin rutas y extensión `.toml` en minúsculas. El nombre admite
letras, números, espacios, guiones y guiones bajos, hasta 64 bytes. Los nombres
reservados de Windows y los de las tres bases se excluyen.

```toml
version = 1
base = "luna"
density = "normal"
art = true

[colors]
bg = "#101117"
panel = "#16171f"
chrome = "#13141b"
line = "#282a36"
text = "#e0e1eb"
muted = "#989caf"
accent = "#bb9bff"
green = "#7cdabd"
orange = "#edb286"
blue = "#88baff"
```

- `base` admite `luna`, `bosque` y `alba`. Define el estilo de pestañas y la ilustración.
- `density` admite `compact`, `normal` y `airy`. `art` es un booleano.
- Los diez colores son obligatorios y opacos. Cada uno usa seis dígitos hexadecimales.
  Comprueba visualmente el contraste de los textos, selecciones, cursor y mensajes.
- El importador procesa datos TOML, sin cargar scripts ni dependencias externas.
  Si la lectura falla, Nova muestra el error. Al iniciar con un tema ausente o inválido,
  usa Luna como respaldo. Puedes elegir otro tema sin borrar tus sesiones.
