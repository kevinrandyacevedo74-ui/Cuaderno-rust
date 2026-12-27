# 06 · Estado de las pruebas de la versión 0.1.0

[Inicio](../README.md) · [Compilación](05-desarrollo.md) · [Protocolo para equipos reales](04-validacion.md)

## Resultados automatizados

Se ejecutaron las pruebas de Rust en Linux y una prueba de representación con EGL y Mesa. Las entradas de lápiz simulan las coordenadas, la presión y el tipo de herramienta que recibe el editor tras la conversión desde Android.

| Prueba | Qué se comprobó | Resultado |
| --- | --- | --- |
| Papel | Tres tamaños, cuatro fondos y dos orientaciones con tinta dentro de los límites. | 24 de 24 combinaciones |
| Contactos simultáneos | El dedo entra antes o después del lápiz y se cancela sin perder el trazo válido. | Pasa |
| Modos de escritura | Un dedo no deja tinta en «Solo lápiz» y puede dibujar en el modo táctil. | Pasa |
| Gesto de pinza | Ampliar, cancelar y levantar los contactos no añade tinta. | Pasa |
| Goma | Al cancelar se conserva el original. Una pasada confirmada se puede deshacer y rehacer. | Pasa |
| Selección | Rodear, desplazar y duplicar trazos mediante el lazo. | Pasa |
| Organización | Duplicar sin compartir cambios, reordenar, eliminar, deshacer y crear otro cuaderno. | Pasa |
| Traslado | Mover la última página a otro cuaderno deja una hoja vacía en el de origen. Deshacer restaura ambos cuadernos. | Pasa |
| Pantallas | Probar navegación mediante áreas táctiles en seis ventanas de 320 × 510 a 1280 × 740 unidades de interfaz, incluidas dos apaisadas de poca altura. | Pasa |
| Recuperación | Tras dañar el archivo principal de una biblioteca de prueba se pudo recuperar la copia previa. | Pasa |
| Cola de escritura | Tras enviar 30 revisiones y cerrar el escritor, se recuperaron los 30 trazos. Una ruta inválida produjo un error. | Pasa |
| Renderizado | Generar seis vistas con la interfaz de la aplicación y datos sintéticos, incluidas la biblioteca y la hoja horizontal. | Pasa |

Las pruebas de almacenamiento usan el sistema de archivos del entorno de compilación. Una ruta inválida comprueba la señal de error, pero no equivale a llenar la memoria de un teléfono.

## Dispositivos prioritarios

| Familia | Qué falta por verificar |
| --- | --- |
| Samsung Galaxy Tab y Galaxy con S Pen compatible | Presión, botón de goma, mano apoyada, gestos de borde, rotación, multiventana y suspensión. |
| Huawei MatePad con M-Pencil y teléfonos que admitan APK | Clasificación de la punta, permisos de instalación, rechazo de contactos y conservación al pasar a segundo plano. |
| Lenovo Tab con lápiz compatible y teléfonos Android | Identificador y presión de la herramienta, zoom, cambios de orientación y estabilidad durante sesiones largas. |
| Otras marcas y dispositivos sin lápiz activo | Escritura con el dedo, multitáctil, escala de interfaz y disponibilidad del controlador OpenGL ES 3.0. |

La versión mínima del sistema, la arquitectura de CPU y la GPU son requisitos de instalación. No equivalen a certificación por marca. Para Android anterior a 13 puede faltar la señal pública de cancelación individual. El modo «Solo lápiz» evita tratar el dedo como tinta. El rechazo físico depende de que el dispositivo distinga el lápiz.

## Límites conocidos

- Aún no se han medido la latencia punta-pantalla, la autonomía o la memoria en tabletas físicas. Para medirlas se debe registrar el modelo, el lápiz, la versión Android, la tasa de refresco y la compilación.
- La selección geométrica usa al menos la mitad de las muestras del trazo dentro del lazo. Una letra con muchas muestras concentradas en una zona puede seleccionarse de forma distinta a lo esperado.
- El resaltado se dibuja bajo la tinta. Los cruces de la misma pasada pueden quedar más oscuros.
- El borrado afecta al trazo completo. La eliminación de páginas se revierte mediante el historial de sesión. No hay papelera permanente.
- No hay copia externa editable. El cierre abrupto durante «Guardando…» puede perder el último cambio y desinstalar la app elimina los datos privados.
- El teclado para títulos está integrado en la interfaz. El soporte de lectores de pantalla, teclado del sistema y accesibilidad avanzada queda pendiente.
