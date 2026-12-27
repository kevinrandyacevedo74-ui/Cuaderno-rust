# Cuaderno para Android

Aplicación de escritura a mano para teléfonos y tabletas, con código propio en Rust. Usa un lápiz activo o el dedo, organiza los apuntes por páginas y continúa sin conexión. El APK no solicita permisos de red, cámara, micrófono ni acceso general a los archivos del dispositivo.

**[Descargar el APK de Cuaderno 0.1.0](https://github.com/kevinrandyacevedo74-ui/Cuaderno-rust/raw/refs/tags/v0.1.0/releases/v0.1.0/Cuaderno-0.1.0.apk)** · [SHA-256](releases/v0.1.0/Cuaderno-0.1.0.apk.sha256) · [Versiones](https://github.com/kevinrandyacevedo74-ui/Cuaderno-rust/releases) · [Compilación](docs/05-desarrollo.md) · [Pruebas y compatibilidad](docs/06-pruebas.md)

<p align="center">
  <img src="docs/imagenes/biblioteca.png" width="30%" alt="Biblioteca con cuatro cuadernos de ejemplo">
  <img src="docs/imagenes/nuevo.png" width="30%" alt="Selección de tamaño, orientación, plantilla y portada">
  <img src="docs/imagenes/editor.png" width="30%" alt="Editor con papel cuadriculado, una gráfica y un círculo">
</p>

Las imágenes proceden del renderizador de la aplicación en una prueba con datos sintéticos. La biblioteca de una instalación nueva empieza vacía.

## Instalar la primera versión

1. Descarga el APK desde este repositorio. Comprueba que el dispositivo admita aplicaciones Android, Android 8.0 o posterior y OpenGL ES 3.0. El paquete incluye ARM64, ARM de 32 bits y x86-64.
2. Abre el APK y sigue las indicaciones de instalación de Android. Si concedes al navegador o al gestor de archivos permiso para instalar aplicaciones de esta fuente, puedes retirarlo después.
3. Abre **Cuaderno** y toca **Rápido** para escribir en una página nueva de «Apuntes rápidos». Para configurar el papel, toca **Nuevo**.

El soporte se basa en las API estándar de Android. La prioridad son Samsung, Huawei y Lenovo. Las funciones de lápiz dependen de lo que comuniquen el digitalizador y el sistema operativo. Un Huawei con un sistema que no admita APK de Android queda fuera de esta distribución. No se requieren servicios móviles de Google.

## Guía rápida

| Para… | Acción |
| --- | --- |
| Preparar un cuaderno | Toca el campo del título para desplegar el teclado interno en español. Elige portada, A4, A5 o Carta, orientación y fondo. También puedes dejar el título automático. |
| Escribir o resaltar | Toca la pluma o el resaltador. Vuelve a tocar la herramienta activa para elegir entre cuatro grosores y seis colores. La pluma usa presión cuando recibe datos del lápiz. |
| Apoyar la mano | Activa **Solo lápiz** con el icono de la mano o desde el engranaje. Prueba primero que tu lápiz está reconocido. Los lápices capacitivos que se anuncian como dedo necesitan el modo **Lápiz y dedo**. |
| Mover la hoja | Con el lápiz levantado, desplaza o pellizca con dos dedos. Toca el porcentaje para volver a la vista completa. |
| Corregir | La goma borra trazos completos. El extremo borrador y el botón primario del lápiz funcionan si Android los comunica al iniciar el trazo. Las flechas permiten deshacer y rehacer. |
| Mover tinta | Rodea con el lazo, arrastra desde la selección y toca **Listo**. La barra inferior permite duplicar o eliminar la selección. |
| Organizar páginas | Añade una hoja con el icono de página y signo más. Toca el contador inferior para ver miniaturas. Usa **Antes**, **Después**, **Duplicar** o **Eliminar** sobre la página activa. Si hay varios cuadernos puedes moverla a otro. |
| Cambiar de papel | En el engranaje, abre **Tamaño y plantilla**. Hay fondos blanco, rayado, cuadriculado y punteado. Al cambiar el formato la tinta se ajusta proporcionalmente. Girar el dispositivo solo cambia la vista. |
| Renombrar | Toca el título en el editor o elige **Cambiar título** en las opciones. |

## Dónde se guardan los apuntes

El guardado es automático y local. Espera a ver **Guardado** antes de forzar el cierre. Si aparece **Sin guardar**, libera espacio y toca **Reintentar**. La aplicación conserva la revisión anterior para recuperarse si el archivo principal resulta ilegible.

**Desinstalar la aplicación o borrar sus datos elimina también los apuntes y la copia local.** Esta primera versión aún no incluye exportación de copias editables, PDF ni sincronización. Para probarla, usa apuntes de los que conserves otra copia. Las actualizaciones deben instalarse encima de la versión existente con la misma firma.

## Vista de tableta

![Vista horizontal con trazos sintéticos en papel cuadriculado](docs/imagenes/tablet.png)

## Documentación

- [Arquitectura de la versión publicada, herramientas y compilación](docs/05-desarrollo.md).
- [Qué se verificó y qué falta por medir en dispositivos](docs/06-pruebas.md).
- [Avisos de bibliotecas, iconos y tipografías](android/assets/AVISOS.txt).

### Investigación previa

Los cuatro documentos originales recogen la propuesta y los criterios del proyecto. Algunos objetivos quedan pendientes en la primera versión.

1. [Comparativa de StarNote, Notein y Apple Notes](docs/01-investigacion.md).
2. [Requisitos y decisiones de producto](docs/02-producto.md).
3. [Estudio técnico de Rust y entrada de lápiz](docs/03-android-rust.md).
4. [Protocolo de validación en dispositivos](docs/04-validacion.md).
