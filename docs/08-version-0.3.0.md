# 08 · Cuaderno 0.3.0 para Android

[Inicio](../README.md) · [APK firmado](https://github.com/kevinrandyacevedo74-ui/Cuaderno-rust/raw/refs/tags/v0.3.0/releases/v0.3.0/Cuaderno-0.3.0.apk) · [Suma SHA-256](../releases/v0.3.0/Cuaderno-0.3.0.apk.sha256) · [Compilación](05-desarrollo.md)

**Actualización.** Instala el APK sobre la versión anterior sin borrar los datos. Como precaución, exporta primero los apuntes importantes a PDF si tienes la opción. La primera escritura convierte la biblioteca al formato 2. Las versiones anteriores no lo leen. El PDF permite consultar e imprimir los apuntes, pero no recuperar sus trazos editables.

## Biblioteca y navegación

1. **Cuadernos.** En **Mis cuadernos**, toca **Nuevo**, escribe el título, elige una de las seis portadas y configura el papel. **Rápido** abre una página nueva en «Apuntes rápidos» dentro de la carpeta actual.
2. **Carpetas.** Toca la carpeta con el signo más. Para crear una subcarpeta, entra en la carpeta y repite el proceso. Para mover un cuaderno, pulsa la carpeta de su portada, navega hasta el destino y elige **Mover aquí**. La flecha hacia arriba permite volver al nivel anterior.
3. **Gestos.** En **Solo lápiz**, separa la punta de la pantalla y arrastra con un dedo. Si escribes con el dedo, mueve dos dedos juntos. Sepáralos para ampliar. Toca el porcentaje de zoom para recuperar la vista completa. La prioridad del lápiz depende de los eventos que envía Android.
4. **Página siguiente.** Al levantar la punta después de alcanzar los últimos 5 mm del área de escritura de la última hoja, se añade otra con el mismo papel. Sigues en la hoja actual para poder terminar la frase. Desliza hacia arriba más allá del borde y suelta para avanzar. Si el cuaderno termina en una hoja con tinta, este gesto también puede crear la siguiente. Una hoja vacía al final evita que se acumulen páginas en blanco.

## Tinta y papel

<p align="center">
  <img src="imagenes/pluma.png" width="30%" alt="Pluma con deslizador y ancho en milímetros">
  <img src="imagenes/colores.png" width="30%" alt="Mezcla RGB y doce colores">
  <img src="imagenes/goma.png" width="30%" alt="Elección del tipo de borrador">
</p>

5. **Grosor.** Toca la herramienta activa y arrastra el deslizador. El valor en milímetros indica el grosor base. La pluma admite de 0,10 a 5 mm y el resaltador de 1 a 16 mm. La presión puede modificar el ancho efectivo de la pluma.
6. **Paleta.** Hay seis accesos rápidos. En **Paleta y color personalizado** hay doce muestras por herramienta. Ajusta rojo, verde y azul, comprueba la vista previa y el código hexadecimal y pulsa **Usar y guardar color**. La biblioteca conserva hasta seis mezclas recientes.
7. **Borrador.** Toca la goma ya activa. **Por trazo** elimina el trazo entero. **Por píxeles** recorta la tinta a lo largo del recorrido y conserva fragmentos vectoriales editables. En trazos gruesos el corte puede ser más ancho que el contacto. Puedes deshacer el gesto completo.
8. **Márgenes e interlineado.** En **Nuevo** o en el engranaje → **Tamaño y plantilla**, desplázate hacia abajo. Los cuatro márgenes admiten de 0 a 40 mm. La separación entre renglones, cuadrados o puntos admite de 3 a 18 mm. Los márgenes delimitan la plantilla y la zona de avance automático. Puedes escribir también en ellos.

## Figuras y selección

9. **Figuras.** Activa el icono de formas junto al lazo. Dibuja en un solo trazo una línea, un círculo, un rectángulo o un triángulo. Cierra el contorno de las figuras. Al levantar la punta se corrige el dibujo si supera los criterios geométricos. Toca la pluma para volver a escritura libre. Las figuras se editan como tinta.
10. **Lazo.** Toca un trazo o rodea varios. Arrastra desde dentro para moverlos o usa el tirador verde de la esquina inferior derecha para cambiar el tamaño proporcionalmente. Amplía la vista para manipular selecciones pequeñas. **Duplicar** crea una copia inmediata. **Copiar** permite ir a otra página o cuaderno y usar **Pegar** con el lazo activo. El portapapeles es interno y se pierde al cerrar el proceso. **Borrar** elimina la selección y **Listo** la suelta.

<p align="center">
  <img src="imagenes/seleccion.png" width="30%" alt="Tirador del lazo y acciones sobre la selección">
  <img src="imagenes/android-carpeta.png" width="30%" alt="Cuaderno trasladado a Arte en el emulador">
  <img src="imagenes/android-migracion.png" width="30%" alt="Segunda página recuperada después del reinicio">
</p>

Las pantallas de herramientas usan datos de prueba del renderizador. Las dos capturas de «Apuntes rápidos» proceden del APK firmado en Android 8.

## Comprobaciones

- 28 pruebas locales, incluida la de renderizado con Mesa. Se verificaron la migración, las carpetas anidadas, los gestos, la creación de páginas, la cancelación, el borrado, las cuatro figuras, el lazo y el PDF. Formato Rust y Clippy sin advertencias. [Pruebas en GitHub Actions](https://github.com/kevinrandyacevedo74-ui/Cuaderno-rust/actions/runs/52304041072).
- APK con código de versión 3, API mínima 26 y objetivo 35. Se verificaron la firma, la alineación a 16 KiB y el punto de entrada nativo en ARM64, ARM de 32 bits y x86-64.
- En el emulador Android 8.0 x86-64 se instaló sobre la 0.2.0 con dos páginas, se creó «Arte» y se movió el cuaderno. Tras detener la aplicación y abrirla de nuevo se comprobaron ambas páginas. La imagen de la segunda hoja coincidió píxel a píxel con la tomada antes del traslado.
- En la primera página se borró la intersección de dos líneas con la goma parcial. Al deshacer se recuperó la imagen original de la hoja, sin diferencias de píxeles.
- Falta medir la latencia, la presión y el rechazo de palma con lápices físicos de Samsung, Huawei y Lenovo. El emulador no permite verificar estos aspectos. [Protocolo para dispositivos](04-validacion.md).
