# Cuaderno 0.2.0 para Android

[Inicio](../README.md) · [Compilación](05-desarrollo.md) · [Pruebas físicas pendientes](04-validacion.md)

## Qué cambia

| Función | Cómo usarla | Alcance |
| --- | --- | --- |
| Suavizado | Toca la pluma activa y elige Directo, Suave o Intenso. | Suave es el valor inicial. No se modifican los trazos ya guardados. |
| Presión | Activa o desactiva «Presión del lápiz» en la misma pantalla. | Con el interruptor desactivado, la pluma conserva el grosor elegido aunque cambie la fuerza. |
| Protección de la hoja | Acerca la punta antes de apoyar la mano. | Funciona en dispositivos que comunican la proximidad del lápiz. «Solo lápiz» sigue disponible. |
| PDF | Abre el engranaje y selecciona «Exportar PDF». | Página actual o cuaderno completo, con la plantilla de cada hoja o con fondo blanco. |
| Actualización | Instala este APK sobre la versión anterior. | Mismo identificador y firma. No hay migración destructiva ni cambio de formato de los cuadernos. |

## Pruebas de la compilación

Se ejecutaron 18 pruebas de Rust, incluida la representación con Mesa y EGL. Pasaron las 12 de la [versión inicial](06-pruebas.md) y las 6 adicionales. El formato y Clippy se comprobaron en Linux.

| Prueba nueva | Resultado |
| --- | --- |
| Proximidad | Se canceló la tinta táctil provisional. La punta siguió escribiendo y la protección expiró al dejar de llegar eventos. |
| Estabilización | Los tres niveles conservaron los extremos y los giros pronunciados. Se verificó que el nivel intenso corrigiese más que el suave. |
| Preferencias | Se restauraron presión y suavizado. Un archivo inválido recuperó los valores iniciales. |
| Selección de PDF | Se aisló una página de la edición posterior, se eliminó la plantilla a petición del usuario y se detectó un fallo de escritura con espacio limitado. |
| PDF de 24 páginas | Se verificaron referencias cruzadas y contenido. Poppler identificó las dimensiones. MuPDF dibujó todas las páginas y se cotejaron las medidas con una tolerancia de 0,01 mm. |
| Interfaz | Se accionaron los controles de pluma y PDF en cuatro tamaños, incluidas ventanas de 570 × 300 y 800 × 345 unidades de interfaz. |

Para reproducir las pruebas, sigue los pasos de [compilación](05-desarrollo.md). La prueba de formatos escribe `target/papers.pdf` con las 24 combinaciones y datos sintéticos en las primeras cuatro hojas. Puedes revisar sus dimensiones con `pdfinfo -f 1 -l 24 target/papers.pdf`.

El APK tiene código de versión 2, API mínima 26, API de destino 35 y soporte para ARM64, ARMv7 y x86-64. Se verificaron las firmas v2 y v3, el archivo ZIP, los símbolos de inicio, las bibliotecas de las tres arquitecturas y su alineación a 16 KiB.

## Prueba de actualización y exportación en Android 8.0

Se verificó que el emulador x86-64 contenía la versión 0.1.0 y su cuaderno «Apuntes rápidos». Se instaló la nueva versión con `adb install -r`, sin borrar datos, y se comprobó que Android comunicaba la versión 0.2.0. Al abrir el cuaderno, la captura de la hoja A4 coincidió byte por byte con la [captura de la versión anterior](imagenes/android-reapertura.png).

Al solicitar la primera exportación, Android mostró el permiso de almacenamiento. Tras concederlo y repetir la operación se creó un archivo PDF 1.4 de una página en Descargas. Se recuperó el archivo por ADB, se verificó el tamaño A4 y se visualizaron ambos trazos fuera de la aplicación.

Se añadió una segunda hoja con tinta distinta, se exportó solo esa página y después se exportó el cuaderno completo. En los tres PDF recuperados desde Descargas, MuPDF verificó que las dos hojas del documento completo coinciden visualmente con sus exportaciones individuales y conservan el orden original.

<p>
  <img src="imagenes/android-descargas.png" width="300" alt="Confirmación de la exportación en el emulador Android 8">
</p>

El emulador funcionó sin aceleración de CPU y Android mostró avisos de falta de respuesta del sistema durante el arranque. Las pruebas confirman el flujo en ese entorno, sin aportar medidas de rendimiento en dispositivos reales.

## Límites y pruebas pendientes

- Falta probar la publicación de descargas con MediaStore en Android 10 y posteriores, incluidos los casos de almacenamiento lleno. En Android 8 y 9 el permiso de almacenamiento se solicita al intentar exportar. Si se deniega, se conserva el cuaderno en el almacenamiento privado.
- Los PDF no se importan como apuntes editables. Sus anchos variables se aproximan por segmentos y los marcadores pueden verse algo distintos según el lector. No hay sincronización ni copia editable externa.
- El PDF incluye todas las páginas si se elige el cuaderno completo. Revisa el alcance antes de compartirlo. El archivo permanece en la carpeta pública de Descargas tras desinstalar la aplicación.
- Falta medir en equipos físicos Samsung, Huawei y Lenovo la respuesta de la punta, la detección de la palma, la latencia, la memoria y el consumo. Las pruebas con entradas sintéticas no acreditan compatibilidad por modelo. Un sistema Huawei que no admita APK queda fuera de esta distribución.
