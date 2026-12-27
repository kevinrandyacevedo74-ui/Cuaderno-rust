# 03 · Viabilidad de Rust para tabletas Android

[Inicio](../README.md) · [Producto](02-producto.md) · [Siguiente documento · Validación](04-validacion.md)

**Decisión propuesta para el primer prototipo.** Usar la actividad nativa que incluye Android, leer los eventos del lápiz antes de convertirlos en gestos de interfaz y dibujar los trazos con una superficie acelerada por GPU. Comprobar primero que la integración recibe cancelaciones por puntero y que el guardado nunca bloquea el dibujo.

La propuesta utiliza código de aplicación en Rust. El sistema operativo aporta sus API nativas, controladores y servicios. Generar un APK requiere herramientas de Android, un manifiesto y recursos de empaquetado. La investigación no demuestra todavía que se pueda completar toda la integración de teclado y accesibilidad sin escribir código propio Java o Kotlin.

## 1. Qué significa rechazar la palma

Una tableta puede detectar una mano apoyada después de enviar sus primeros contactos a la aplicación. Android puede descartar el contacto antes de entregarlo, cancelar únicamente un puntero o cancelar el gesto. La documentación de [AOSP sobre dispositivos táctiles](https://source.android.com/docs/core/interaction/input/touch-devices) explica que desde Android 13 el mecanismo integrado puede activarse por dispositivo y convivir con soluciones del fabricante. La versión del sistema por sí sola no garantiza la calidad del rechazo.

La prioridad es admitir un **lápiz que Android pueda distinguir del dedo**. Si una punta capacitiva aparece siempre como dedo, la aplicación carece de una señal fiable para distinguirla de la mano. En ese caso se ofrecería escritura táctil voluntaria con una advertencia sobre la limitación. La presión, la inclinación, los botones y la detección de proximidad también varían.

### Política de entrada propuesta

| Situación | Respuesta del editor | Riesgo que evita |
| --- | --- | --- |
| Punta identificada como lápiz | Iniciar un trazo provisional con el ID del puntero y una copia de la herramienta actual. | Cambiar de color o herramienta a mitad de un trazo. |
| Punta identificada como goma | Borrar de forma temporal. Al levantar o cancelar, recuperar la herramienta anterior. | Quedarse en modo borrado sin advertirlo. |
| Dedo o herramienta desconocida en la hoja, modo «Solo lápiz» | Un contacto aislado no dibuja, no borra y no mueve la hoja. | Puntos y desplazamientos al apoyar la muñeca. |
| Dos dedos con lápiz levantado | Admitir zoom y desplazamiento tras superar el umbral de movimiento. El gesto controla solo la vista. | Confundir navegación y edición. |
| Entra el lápiz mientras hay tacto | Finalizar o revertir el gesto táctil provisional, fijar la vista y calcular las coordenadas del lápiz sobre esa vista. Ignorar contactos residuales hasta levantarlos. | Salto de posición o zoom al retirar la mano. |
| Palma sobre la barra | Durante la escritura, inhibir acciones táctiles accidentales. Fuera de ella, confirmar botones al soltar sin cancelación y cancelar si comienza la tinta. | Cambios de página y borrados por roce. |
| Pérdida de foco o de superficie | Abortar la operación provisional que no tenga cierre válido, liberar los punteros y solicitar persistencia de las acciones ya terminadas. | Trazos fantasma al regresar. |

La proximidad del lápiz puede reforzar el bloqueo de tacto. Debe existir un camino completo para equipos sin esa señal. El tamaño de contacto y la presión pueden ayudar a diagnosticar errores, pero no deben ser el único criterio para eliminar trazos legítimos.

### Contrato de los eventos

1. En cada inicio registrar el dispositivo, la secuencia y el **ID estable del puntero**. El índice dentro del evento cambia cuando entra o sale otra mano. En cada evento se resuelve de nuevo el índice por ID. Véase [multitáctil en Android](https://developer.android.com/develop/ui/views/touch-and-input/gestures/multi).
2. Recoger herramienta, acción, banderas, posición, tiempo monotónico, botones, presión e inclinación si existen. Procesar las muestras históricas en orden antes de la actual. En un evento con varios punteros se inspecciona cada herramienta por separado.
3. En `ACTION_POINTER_UP` con `FLAG_CANCELED` desde API 33, descartar el puntero afectado según el índice de la acción. Si era parte de un gesto de vista, revertir ese gesto provisional. Mantener el trazo válido del lápiz. No ejecutar el clic, el borrado ni el fin de trazo de ese contacto.
4. En `ACTION_CANCEL`, invalidar las operaciones provisionales del gesto cancelado, aunque no exista la bandera. Mantener lo ya confirmado. Si el sistema cancela todo el gesto, no inventar un fin de trazo.
5. Al recibir un levantamiento válido, incorporar la última muestra y emitir **una acción reversible**. Un punto aislado debe quedar visible. Si se cancela una goma o un movimiento, se descarta su vista previa y reaparecen los originales. Nunca usar «deshacer la última acción global» para rechazar una palma.

Se contrastaron la [guía para lápiz de Android](https://developer.android.com/develop/ui/views/touch-and-input/stylus-input/advanced-stylus-features), la [referencia de MotionEvent](https://developer.android.com/reference/android/view/MotionEvent) y las [funciones de entrada del NDK](https://developer.android.com/ndk/reference/group/input). Antes de API 33 falta la indicación pública de cancelación individual. Allí se conserva el modo «Solo lápiz» y se verifica por separado el comportamiento de los gestos.

**Caso que puede romper una implementación ingenua.** El lápiz tiene ID 8, entra la palma con ID 12 y se cancela el 12. El lápiz sigue escribiendo y se levanta. El resultado correcto es un único trazo editable y una única acción de deshacer. Si llega primero el 12, al retirarse puede cambiar el índice del 8. Ambas secuencias deben producir el mismo dibujo.

## 2. Arquitectura candidata

```mermaid
flowchart TD
    A["Actividad Android y eventos NDK"] --> B["Entrada por puntero y gestos"]
    B --> C["Trazo o transformación provisional"]
    C --> D["Renderizado de la vista"]
    C -->|"Fin válido"| E["Documento y acciones reversibles"]
    E --> D
    E -->|"Revisión numerada"| F["Escritor local en segundo plano"]
    F --> G["Almacén transaccional"]
    G -->|"Confirmación o error"| H["Interfaz y estado de guardado"]
    H -->|"Comandos de usuario"| E
```

**Límites de responsabilidad.** La capa Android gestiona superficie, ciclo de vida y servicios. La entrada arbitra qué puntero controla cada acción. El documento solo conoce páginas, objetos y acciones. El renderizador consume el documento y una vista provisional. El escritor conserva revisiones en orden y comunica el resultado. El modelo y las pruebas deben poder ejecutarse en un ordenador sin GPU ni dispositivo Android.

### Tecnologías que conviene probar

| Decisión | Motivo y evidencia | Condición para adoptarla |
| --- | --- | --- |
| Rust estable, Cargo y destino `aarch64-linux-android` | [Rust y Android](https://doc.rust-lang.org/rustc/platform-support/android.html) documenta el NDK y los destinos. Empezar por ARM64. | Construir e instalar desde un entorno limpio y registrar las versiones de SDK, NDK y Rust. |
| [android-activity](https://docs.rs/crate/android-activity/latest) con NativeActivity | La clase viene con Android y permite iniciar código Rust sin una actividad propia en Java o Kotlin. | Probar ciclo de vida, lápiz, lápiz más tacto, teclado y lector de pantalla. |
| [ndk](https://docs.rs/ndk/latest/ndk/event/struct.MotionEvent.html) y eventos de android-activity | Acceso a punteros, herramientas, ejes, historial y banderas. | La aplicación debe recibir las banderas reales de cancelación en los dispositivos de prueba. |
| [wgpu](https://docs.rs/wgpu/latest/wgpu/) y [lyon_tessellation](https://docs.rs/lyon_tessellation/latest/lyon_tessellation/) | GPU con Vulkan y posibilidad de OpenGL ES. Lyon convierte trayectorias en triángulos. | Comparar coste de tinta provisional y trazos terminados, memoria y recuperación tras perder la superficie. |
| [egui](https://docs.rs/egui/latest/egui/) para controles | Permite probar barras, biblioteca y menús en Rust. El lienzo recibe muestras de entrada directamente. | Validar teclado español, escalado, foco, TalkBack y compatibilidad de versiones con wgpu antes de fijar el framework. |
| [redb](https://docs.rs/redb/latest/redb/) para datos locales | Base transaccional escrita en Rust. [Durability::Immediate](https://docs.rs/redb/latest/redb/enum.Durability.html) documenta persistencia al retornar correctamente el commit. | Verificar durabilidad, coste de escritura, falta de espacio y migraciones en Android. |

**Comprobación a nivel de fuente.** En android-activity 0.6.2, [la implementación de NativeActivity](https://docs.rs/crate/android-activity/0.6.2/source/src/native_activity/input.rs) reenvía las banderas y [el tipo común](https://docs.rs/crate/android-activity/0.6.2/source/src/input.rs) conserva su valor numérico. En [ndk 0.9.0](https://docs.rs/ndk/0.9.0/src/ndk/event.rs.html), el acceso utiliza `AMotionEvent_getFlags`. Android identifica `FLAG_CANCELED` con el bit `0x20`. Esta ruta permite comprobar el bit aun si falta un método con ese nombre. Es evidencia de la API, pendiente de probar en ejecución.

**Alternativas y límites.** La estructura [Touch de winit 0.30.13](https://docs.rs/winit/latest/winit/event/struct.Touch.html) expone fase, posición, fuerza opcional e identificadores. Por sí sola no conserva toda la clasificación de herramienta y las banderas que necesitamos. Puede evaluarse para ventanas siempre que no se pierdan los datos nativos. GameActivity mejora la integración de teclado, pero introduce componentes adicionales de Android. NativeActivity tiene limitaciones explícitas de entrada de texto. Hay que probar desde Rust una integración con los servicios del sistema mediante [JNI](https://docs.rs/jni/latest/jni/) o revisar la biblioteca antes de comprometer la interfaz. El código propio continúa en Rust. Un cambio de lenguaje requeriría revisar el requisito.

## 3. Documento y renderizado

| Entidad | Datos mínimos propuestos |
| --- | --- |
| Cuaderno | ID, título, orden de páginas por ID, configuración por defecto, última página y revisión. |
| Página | ID, ancho y alto en unidades físicas, orientación, patrón de fondo, espaciado, lista ordenada de objetos y revisión. |
| Trazo | ID, tipo, color, ancho base, opacidad, muestras ordenadas y límites. Cada muestra conserva posición y tiempo relativo, con presión e inclinación opcionales. |
| Acción | ID, revisión base, cambio y datos suficientes para invertirlo. Una operación de grupo constituye una sola acción. |
| Vista | Zoom, desplazamiento, paneles y herramienta activa. La vista se guarda como preferencia independiente del documento. |

**Geometría.** Usar un origen en la esquina superior izquierda y coordenadas de página en milímetros. Para escribir se aplica la transformación inversa de la vista. Los puntos de pantalla y los píxeles físicos dependen del dispositivo. No se presupone que el zoom al 100 % reproduzca una regla real sin calibración. Para exportar se puede convertir de milímetros a puntos multiplicando por 72 y dividiendo por 25,4.

**Tinta.** Conservar las muestras originales y dibujar una previsualización incremental. Suavizar sin eliminar puntos, esquinas o tildes breves. La presión se calibra y limita por dispositivo, pues puede superar 1. Un bolígrafo de ancho constante sirve de referencia. Reservar la predicción para una fase posterior y excluir las posiciones predichas del archivo y de la selección.

**Composición.** Generar el patrón de papel solo para el área visible. Dibujar el resaltado debajo de la tinta ordinaria y acumular su cobertura una sola vez por pasada antes de aplicar transparencia. Dos pasadas distintas sí pueden oscurecer el resultado. Conservar el orden dentro de cada grupo. Mantener cachés por página o región y descartar primero las de páginas lejanas. Si se pierde la GPU se reconstruyen desde el documento.

**Selección y goma.** Filtrar candidatos por sus límites y comprobar los segmentos contra el recorrido real del borrador, incluido el radio de la punta. Para el primer lazo seleccionar trazos completos con al menos la mitad de su longitud dentro del polígono, con tratamiento especial para puntos. Mostrar la selección antes de moverla. Probar la regla con letras largas y círculos grandes. Rodear únicamente el centro vacío de un círculo no debería seleccionar su contorno.

## 4. Guardado y recuperación

1. Al terminar una acción válida se actualiza el documento en memoria, se incrementa su revisión y se muestra «Guardando…». La cola envía cambios al escritor fuera del hilo de dibujo. Objetivo inicial de agrupación de hasta 250 ms desde el primer cambio pendiente, sin reiniciar el plazo indefinidamente mientras se escribe.
2. Guardar objetos modificados, orden e identificadores en una sola transacción. Mover una página entre cuadernos actualiza ambos índices de forma atómica. Reservar las miniaturas para una tarea de menor prioridad. La revisión del contenido determina si una miniatura está vigente.
3. Mostrar «Guardado» únicamente si la última revisión durable confirmada coincide con la actual. Si se confirma la 41 cuando la 42 sigue pendiente, mantener «Guardando…». Al perder el foco o cambiar de página, solicitar vaciado inmediato. Android puede terminar el proceso sin una última notificación.
4. Si falla el guardado, conservar cambios pendientes, indicar «Sin guardar» y ofrecer reintento o copia en otra ubicación. Si la cola llega a su límite, avisar y detener nuevas ediciones antes de descartar acciones. Al reabrir recuperar una revisión completa. Un cierre brusco puede perder operaciones aún pendientes o el trazo en curso.
5. Versionar el esquema y crear una copia previa a migraciones. Una copia editable debe contener manifiesto, versión, IDs, orden, tamaños, objetos y recursos. Restaurar primero en un espacio temporal, validar referencias y límites, y conservar el original ante errores. Versiones futuras desconocidas deben abrirse con un aviso sin sobrescribir el archivo.

**Privacidad.** Guardar el original en [almacenamiento privado](https://developer.android.com/training/data-storage/app-specific). Se elimina al desinstalar, de modo que la copia recuperable debe poder salir de la aplicación mediante el [selector de documentos del sistema](https://developer.android.com/training/data-storage/shared/documents-files). Revisar explícitamente las [reglas de Auto Backup](https://developer.android.com/identity/data/autobackup) y de transferencia entre dispositivos. Android puede incluir datos de la aplicación por defecto. Para una versión local, excluir los cuadernos de la copia en nube automática por defecto y comprobar el comportamiento por fabricante. El usuario elige el destino de una exportación.

Los datos de prueba del repositorio deben ser sintéticos. Los apuntes reales, las grabaciones y las trazas de entrada identificables quedan fuera del control de versiones.
