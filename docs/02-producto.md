# 02 · La primera versión

[Inicio](../README.md) · [Investigación](01-investigacion.md) · [Siguiente documento · Rust en Android](03-android-rust.md)

El objetivo de la primera versión es completar una sesión de clase sin conexión. La persona debe poder empezar un apunte, escribir con la mano apoyada, corregirlo, cambiar de página y recuperarlo después de cerrar la aplicación. Los tamaños iniciales, gestos, posiciones y umbrales siguientes son propuestas para probar.

## De la biblioteca a la hoja

**Biblioteca.** Arriba aparecen búsqueda, «Apunte rápido» y «Nuevo cuaderno». Debajo, «Continuar» muestra el último cuaderno, el número de página y una miniatura. El resto se ordena por última edición o título. Cada portada tiene nombre legible, número de páginas y un menú accesible también sin pulsación prolongada.

**Creación.** Una vista previa muestra la proporción real del papel, la orientación y el fondo. Se ofrece un nombre automático editable. «Crear» abre la primera página con la pluma activa. «Apunte rápido» crea directamente una página en el cuaderno «Apuntes rápidos» y permite trasladarla más tarde.

**Editor.** La franja de documento muestra volver, título, página actual, estado del guardado y opciones. La barra de tinta ofrece pluma, resaltador, goma, lazo y deshacer. Tocar la herramienta activa abre sus ajustes. El panel de páginas se puede ocultar o mover de lado. Una acción de «Ajustar al ancho» permite recuperar la hoja si se pierde durante el zoom.

**Organizador.** Cada miniatura identifica la posición y marca la página activa. Se puede insertar después, duplicar, mover, enviar a la papelera o restaurar. «Mover a la posición…» ofrece una alternativa a arrastrar. La página activa se identifica por su ID, de modo que reordenarla conserva el foco.

### Ejemplo de distribución amplia

Esquema de interacción propuesto. Los elementos entre corchetes son controles.

```text
[Volver]  Biología  ·  3 de 12                  Guardado  [Más]
[Páginas]   [Pluma] [Resaltar] [Goma] [Lazo]   [Deshacer] [Rehacer]
──────────────────────────────────────────────────────────────────
  2  Célula   │       Membrana celular
              │       ───────────────────────────────
► 3  Esquema  │            espacio de escritura
              │       ───────────────────────────────
  4  Práctica │
              │
[+ Página]    │                            [Ajustar] [125 %]
```

| Ancho disponible | Navegación | Escritura |
| --- | --- | --- |
| Menos de 600 dp | Biblioteca en lista y miniaturas superpuestas | Cuatro herramientas y deshacer. Ajustes en panel emergente. |
| 600 a 839 dp | Portadas en cuadrícula y lateral plegable | Añadir rehacer y colores recientes si caben. |
| Desde 840 dp | Panel lateral redimensionable y opcional | Paleta ampliada, página centrada y acceso a vista de concentración. |

Los puntos de corte siguen las [clases de tamaño de ventana de Android](https://developer.android.com/develop/ui/compose/layouts/adaptive/use-window-size-classes). Se calculan sobre la ventana útil, incluida la multiventana. En poca altura se compacta la cabecera. La aplicación conserva el punto visible al girar o cambiar el tamaño. La mano dominante determina el lado preferido del panel y el usuario puede cambiarlo.

Se proponen [áreas táctiles de al menos 48 × 48 dp](https://support.google.com/accessibility/android/answer/7101858?hl=es), etiquetas para TalkBack, contraste suficiente, foco visible y estado activo reconocible por forma y texto. Los controles flotantes se apartan de la selección. Hay que probar ampliación de fuente y teclado en pantalla.

## El papel y la tinta

| Tamaño inicial | Vertical, en mm | Uso sugerido |
| --- | --- | --- |
| A4 | 210 × 297 | Apuntes de clase e impresión |
| A5 | 148 × 210 | Resúmenes y fichas |
| Carta | 215,9 × 279,4 | Material académico en formato Carta |

En horizontal se intercambian ancho y alto. Se proponen cuatro fondos generados a partir de medidas físicas. Blanco sin guías, cuadrícula de 5 mm, rayado cada 8 mm y puntos cada 5 mm. Son **24 combinaciones iniciales**. La hoja nueva hereda la configuración de la anterior, salvo que se solicite otra. El zoom escala fondo y tinta juntos.

- **Cambiar el fondo** conserva todas las coordenadas y es reversible.
- **Girar una hoja escrita** rota el papel y todo su contenido 90° en una sola operación reversible, con vista previa. La rotación de la pantalla solo cambia la vista.
- **Cambiar de tamaño** se ofrece al crear o insertar una hoja. Para redimensionar una hoja escrita se necesitará una vista previa que muestre escala y márgenes. Se aplaza esa transformación para evitar recortes.
- **Cambiar el sentido de lectura** afecta a cómo se pasa de página. Puede añadirse más adelante sin modificar la orientación del documento.

## Requisitos y pruebas de aceptación

Cada fila define el resultado esperado de la primera versión. La última columna remite a las [fuentes del estudio](01-investigacion.md#fuentes) o al encargo del proyecto.

| ID | Comportamiento verificable | Origen |
| --- | --- | --- |
| R01 | Crear dos cuadernos, renombrar uno con tildes, buscar por título y abrir cada uno en su última página sin mezclar contenido. | Encargo, N6, A1 |
| R02 | Insertar, duplicar y reordenar páginas, mover una a otro cuaderno y recuperar una eliminada. Editar la copia deja intacto el original. | Encargo, N5, N6 |
| R03 | Crear las 24 combinaciones, cerrar y reabrir. Verificar tamaño, orientación, fondo y alineación de los trazos. | Encargo, N2, A7 |
| R04 | Escribir puntos, tildes, líneas rápidas y curvas lentas. Variar color y grosor. Usar ancho fijo si el dispositivo no informa presión útil. | Encargo, S1, N3 |
| R05 | Resaltar una palabra en ambos sentidos. La tinta oscura sigue legible. Una pasada continua mantiene su opacidad aunque se cruce consigo misma. | Encargo, N3 |
| R06 | Borrar un trazo completo sin dañar las guías. Deshacer una pasada de goma recupera todos los trazos afectados y su orden. | Encargo, N3, A4 |
| R07 | Rodear trazos con el lazo, ver el contorno, mover, duplicar o eliminar el conjunto. Cancelar conserva el estado original. Una selección vacía es inocua. | Encargo, N3, A2 |
| R08 | Apoyar la palma antes, durante y después de escribir sin añadir marcas, cambiar de herramienta, activar botones ni mover la vista. | Encargo, [Android](03-android-rust.md) |
| R09 | Hacer zoom y desplazar con dos dedos con el lápiz levantado. Al escribir se fija la vista. Girar la tableta deja intacta la hoja. | Encargo, N5 |
| R10 | Deshacer y rehacer escritura, borrado, transformación y cambios de fondo por acción. Una acción nueva invalida la rama de rehacer. | A1, A4 |
| R11 | Abrir la aplicación sin red, escribir, esperar «Guardado», forzar el cierre y reabrir. Recuperar la última revisión confirmada. Si falta espacio se muestra un error recuperable. | Encargo, N2, N7 |
| R12 | Redimensionar la ventana, usar fuente grande y probar ambos lados del panel. Las funciones de escritura siguen disponibles y etiquetadas. | Encargo, N8 |
| R13 | Desde la biblioteca, un toque en «Apunte rápido» permite escribir. Mover esa página al cuaderno deseado conserva los trazos. | N2, A5 |
| R14 | Exportar una copia editable, restaurarla en una biblioteca de prueba y comprobar páginas, orden, medidas y trazos. Una copia dañada no sobrescribe datos. | N7, A8 |

## Orden de prioridades

1. **Prototipo de riesgo** · R04, R08, R09 y R11 sobre una hoja. Una herramienta provisional de borrado permite comprobar el cambio de punta. El [protocolo de validación](04-validacion.md) define cuándo avanzar.
2. **Primera versión utilizable** · Completar R01–R14. El borrador por trazo, la tinta y el fondo independientes y una copia restaurable ofrecen una base que se puede comprobar de extremo a extremo.
3. **Siguiente ampliación** · Borrado parcial, plantillas propias, carpetas, etiquetas, favoritos e importación y exportación PDF. Probar hipervínculos y archivos multipágina antes de prometer conservación de anotaciones.
4. **Investigación posterior** · Lienzo infinito, capas editables, pantalla dividida, búsqueda manuscrita, audio vinculado, sincronización y colaboración. Cada una requiere pruebas adicionales de recursos, privacidad o resolución de conflictos. Reconocimiento e IA quedan fuera del camino de escritura.

La diferencia entre una copia restaurable y un PDF debe quedar clara en la interfaz. La primera mantiene los objetos editables. El segundo sirve para compartir una representación visual del trabajo.
