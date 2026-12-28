# Cuaderno para Android

Aplicación de escritura a mano para teléfonos y tabletas, con código propio en Rust. Usa un lápiz activo o el dedo, organiza los apuntes por páginas y continúa sin conexión. Funciona sin cuenta ni servicios de Google y no solicita permisos de red, cámara o micrófono.

**[Descargar el APK de Cuaderno 0.3.0](https://github.com/kevinrandyacevedo74-ui/Cuaderno-rust/raw/refs/tags/v0.3.0/releases/v0.3.0/Cuaderno-0.3.0.apk)** · [SHA-256](releases/v0.3.0/Cuaderno-0.3.0.apk.sha256) · [Versiones](https://github.com/kevinrandyacevedo74-ui/Cuaderno-rust/releases) · [Compilación](docs/05-desarrollo.md) · [Pruebas y compatibilidad](docs/08-version-0.3.0.md)

<p align="center">
  <img src="docs/imagenes/carpetas.png" width="30%" alt="Biblioteca con carpetas y cuadernos de ejemplo">
  <img src="docs/imagenes/nuevo.png" width="30%" alt="Selección de tamaño, orientación, plantilla y portada">
  <img src="docs/imagenes/editor.png" width="30%" alt="Editor con papel cuadriculado, una gráfica y un círculo">
</p>

Las imágenes proceden del renderizador de la aplicación en una prueba con datos sintéticos. La biblioteca de una instalación nueva empieza vacía.

## Instalar o actualizar

**Si usas la 0.1.0 o la 0.2.0, exporta primero tus apuntes importantes a PDF desde la 0.2.0. Instala el APK encima de la versión existente, sin desinstalar ni borrar datos.** Se mantienen el identificador y la firma. La aplicación lee la biblioteca anterior y al guardar la convierte a un formato que las versiones antiguas no pueden abrir. El PDF sirve de copia visual.

1. Descarga el APK desde este repositorio. Comprueba que el dispositivo admita aplicaciones Android, Android 8.0 o posterior y OpenGL ES 3.0. El paquete incluye ARM64, ARM de 32 bits y x86-64.
2. Abre el APK y sigue las indicaciones de instalación de Android. Si concedes al navegador o al gestor de archivos permiso para instalar aplicaciones de esta fuente, puedes retirarlo después.
3. Abre **Cuaderno** y toca **Rápido** para escribir en una página nueva de «Apuntes rápidos». Para configurar el papel, toca **Nuevo**.

El soporte se basa en las API estándar de Android. La prioridad son Samsung, Huawei y Lenovo. Las funciones de lápiz dependen de lo que comuniquen el digitalizador y el sistema operativo. Un Huawei con un sistema que no admita APK de Android queda fuera de esta distribución. No se requieren servicios móviles de Google.

## Novedades de la versión 0.3.0

Ordena los cuadernos en carpetas y subcarpetas. Al escribir en el borde inferior de la última página se prepara otra igual. Ajusta el grosor, mezcla colores, define márgenes y cambia el interlineado. Puedes borrar partes de un trazo, corregir figuras y copiar o redimensionar la tinta.

[Consulta los diez cambios, los gestos y las pruebas de actualización](docs/08-version-0.3.0.md).

## Escritura y exportación

<p align="center">
  <img src="docs/imagenes/pluma.png" width="34%" alt="Controles de suavizado y presión de la pluma">
  <img src="docs/imagenes/exportar.png" width="34%" alt="Exportación con vista previa, plantilla opcional y selección de páginas">
</p>

**Trazo.** Toca la pluma activa. El modo **Directo** conserva las muestras sin suavizado, **Suave** reduce pequeñas oscilaciones e **Intenso** aplica una corrección mayor. El interruptor de presión permite elegir entre ancho variable y constante. Los ajustes se conservan al cerrar. Solo afectan a los trazos nuevos. Si el dispositivo informa de la proximidad de la punta, la aplicación puede descartar contactos accidentales antes de que el lápiz toque la hoja.

**Exportar a PDF.** Abre un cuaderno y toca el engranaje → **Exportar PDF**. Revisa la miniatura, elige si quieres incluir la plantilla y toca **Página actual** o **Cuaderno completo**. Al terminar, busca el archivo en **Descargas**. El aviso inferior muestra el último resultado hasta que inicies otra exportación. En Android 8 y 9, concede el permiso de almacenamiento si quieres exportar y vuelve a tocar la opción elegida. A partir de Android 10 se utiliza MediaStore sin ese permiso.

Los PDF se guardan en una carpeta pública del dispositivo. Puedes abrirlos, imprimirlos y compartirlos con otras aplicaciones. El PDF conserva cada hoja en su tamaño y orientación. Es una copia visual independiente que no se puede reimportar como cuaderno editable.

## Guía rápida

| Para… | Acción |
| --- | --- |
| Preparar un cuaderno | Toca el campo del título para desplegar el teclado interno en español. Elige portada, A4, A5 o Carta, orientación y fondo. También puedes dejar el título automático. |
| Escribir o resaltar | Toca la pluma o el resaltador. Vuelve a tocar la herramienta activa para deslizar el control de grosor o abrir **Paleta y color personalizado**. La pluma usa presión cuando recibe datos del lápiz. |
| Apoyar la mano | Activa **Solo lápiz** con el icono de la mano o desde el engranaje. Prueba primero que tu lápiz está reconocido. Los lápices capacitivos que se anuncian como dedo necesitan el modo **Lápiz y dedo**. |
| Mover la hoja | Con la punta alejada, usa un dedo en **Solo lápiz** o dos si escribes con el dedo. Pellizca con dos para ampliar. Toca el porcentaje para volver a la vista completa. |
| Corregir | Toca la goma activa para elegir **Por trazo** o **Por píxeles**. El extremo borrador y el botón primario del lápiz funcionan si Android los comunica al iniciar el trazo. Las flechas permiten deshacer y rehacer. |
| Mover tinta | Rodea con el lazo, arrastra desde la selección y toca **Listo**. Usa el tirador para cambiar el tamaño y la barra inferior para copiar, pegar, duplicar o borrar. |
| Organizar páginas | Añade una hoja con el icono de página y signo más. Toca el contador inferior para ver miniaturas. Usa **Antes**, **Después**, **Duplicar** o **Eliminar** sobre la página activa. Si hay varios cuadernos puedes moverla a otro. |
| Cambiar de papel | En el engranaje, abre **Tamaño y plantilla**. Hay fondos blanco, rayado, cuadriculado y punteado. Desliza hacia arriba para ajustar los cuatro márgenes. Al cambiar el formato la tinta se ajusta proporcionalmente. Girar el dispositivo solo cambia la vista. |
| Renombrar | Toca el título en el editor o elige **Cambiar título** en las opciones. |

## Dónde se guardan los apuntes

El guardado es automático y local. Espera a ver **Guardado** antes de forzar el cierre. Si aparece **Sin guardar**, libera espacio y toca **Reintentar**. La aplicación conserva la revisión anterior para recuperarse si el archivo principal resulta ilegible.

**Desinstalar la aplicación o borrar sus datos elimina también los apuntes y la copia local.** Los PDF exportados a Descargas se conservan. Todavía no hay copias editables externas ni sincronización. Guarda también una copia de tus PDF fuera del dispositivo. Las actualizaciones deben instalarse encima de la versión existente con la misma firma.

## Vista de tableta

![Vista horizontal con trazos sintéticos en papel cuadriculado](docs/imagenes/tablet.png)

## Documentación

- [Arquitectura de la versión publicada, herramientas y compilación](docs/05-desarrollo.md).
- [Validación y límites de la versión 0.3.0](docs/08-version-0.3.0.md).
- [Validación de la versión 0.2.0](docs/07-version-0.2.0.md).
- [Resultados históricos de la versión 0.1.0](docs/06-pruebas.md).
- [Avisos de bibliotecas, iconos y tipografías](android/assets/AVISOS.txt).

### Investigación previa

Los cuatro documentos originales recogen la propuesta y los criterios del proyecto. Algunos objetivos quedan pendientes en la primera versión.

1. [Comparativa de StarNote, Notein y Apple Notes](docs/01-investigacion.md).
2. [Requisitos y decisiones de producto](docs/02-producto.md).
3. [Estudio técnico de Rust y entrada de lápiz](docs/03-android-rust.md).
4. [Protocolo de validación en dispositivos](docs/04-validacion.md).
