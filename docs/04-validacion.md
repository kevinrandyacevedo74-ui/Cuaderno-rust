# 04 · Protocolo de validación y etapas

[Inicio](../README.md) · [Requisitos](02-producto.md) · [Arquitectura candidata](03-android-rust.md)

**Estado inicial de todos los ensayos — pendientes de ejecución.** Las cifras son objetivos de diseño para orientar decisiones. No son resultados medidos ni promesas de rendimiento.

## 1. Repetir las tareas en las aplicaciones de referencia

Usar el mismo contenido sintético. Por ejemplo, en una lección de biología, escribir «Célula», dibujar un círculo, añadir tres flechas, resaltar el título, mover una etiqueta y localizar después la página. Registrar versión de app, idioma, plan, sistema, modelo, lápiz, mano dominante y modo de entrada. Mantener Android y iPad como grupos separados.

| Tarea | Qué registrar |
| --- | --- |
| Capturar una idea desde la biblioteca | Toques hasta la primera marca, campos obligatorios y ubicación de destino. |
| Preparar papel cuadriculado horizontal | Dónde se cambia la plantilla, a qué páginas afecta y si conserva lo escrito. Marcar «no aplicable» cuando el modelo no tenga páginas. |
| Corregir el dibujo | Pasos para cambiar de herramienta, deshacer, seleccionar una sola flecha y volver a escribir. |
| Encontrar el tema al día siguiente | Tiempo con un título conocido y tiempo si solo se recuerda el dibujo. Separar búsqueda, galería y navegación manual. |
| Trabajar sin red | Qué se puede editar, qué informa la interfaz al cerrar y qué conserva al reabrir. Usar solo documentos desechables. |

Para una prueba exploratoria, invitar a cinco personas, incluir al menos una zurda y alternar el orden de las aplicaciones. Registrar el primer intento sin ayuda y preguntar al terminar qué creían que estaba guardado. Informar resultados por participante y número de intentos. Evitar generalizaciones estadísticas con esta muestra.

## 2. Probar el rechazo de palma

Mínimo propuesto para evaluar compatibilidad con lápiz activo.

- Una Galaxy Tab con S Pen y otra tableta de distinto fabricante con su lápiz compatible. Registrar modelo exacto, versión del sistema y frecuencia de refresco.
- Cubrir Android 13 o superior y, si se pretende admitir versiones anteriores, ejecutar una serie independiente en API 32 o inferior.
- Un dispositivo que reporte la punta como dedo sirve de control para la advertencia y el modo táctil. El emulador sirve para reproducir secuencias, pero no acredita el funcionamiento del digitalizador.

Ejecutar cada caso físico 20 veces por configuración de referencia, repartiendo las pasadas entre ambas orientaciones y manos siempre que sea posible. Alternar área central, bordes y proximidad de botones. Registrar por separado equivocaciones del usuario, cancelaciones del sistema y fallos de la aplicación.

| Caso | Acción | Resultado esperado |
| --- | --- | --- |
| P01 | Apoyar la mano antes de empezar una palabra con tilde. | No aparecen puntos ajenos a la palabra. La primera letra y la tilde se conservan. |
| P02 | Apoyar y levantar la palma a mitad de una espiral trazada sin levantar el lápiz. | Una sola espiral, sin interrupciones, zoom ni desplazamiento. |
| P03 | Levantar el lápiz dejando la palma, volver a escribir y retirar la mano al final. | Dos trazos voluntarios. La mano residual no inicia gestos. |
| P04 | Rozar barra y botones con la mano mientras se escribe cerca del borde. | Misma página, misma herramienta y ningún comando accidental. |
| P05 | Usar dos dedos para acercar, soltarlos y escribir sobre una intersección de la cuadrícula. | Zoom estable y tinta alineada con la punta. |
| P06 | Alternar pluma y goma temporal mediante botón o extremo, cuando exista. | Al soltar o cancelar vuelve la pluma con su color y grosor. |
| P07 | Reproducir dos IDs en ambos órdenes de llegada y cancelar solo la palma con la bandera de API 33. | El ID del lápiz continúa aunque cambie de índice. Ninguna acción del contacto cancelado llega al historial. |
| P08 | Interrumpir una selección o un borrado con un gesto del sistema que produzca cancelación global. | Se descarta la operación provisional y se conserva el contenido confirmado. |
| P09 | Repetir sin señal de proximidad y sin presión variable. | No depende de la proximidad. El ancho constante permite escribir. |
| P10 | Usar una punta indistinguible del dedo. | En «Solo lápiz» no se dibuja con la mano. El modo táctil requiere elección explícita. |

**Criterio de paso.** En las series de aceptación de equipos compatibles, exigir cero marcas, borrados, cambios de herramienta y desplazamientos accidentales. Exigir cero pérdidas de trazos válidos por cancelación de otro puntero. Informar siempre el denominador por escenario. Cero fallos en una serie no garantiza cero fallos en todos los dispositivos. Un caso incompatible se documenta con modelo y versión.

## 3. Medir fluidez y conservación

Preparar tres conjuntos reproducibles de datos sintéticos con trazos de entre 10 y 150 muestras. Usar una página de 100 trazos, una densa de 5.000 y un cuaderno de 100 páginas de 500 trazos cada una. Registrar la semilla de generación, la compilación de lanzamiento, la temperatura, el modo de energía y el refresco efectivo. Separar primera apertura de apertura con caché.

| Medida | Método | Objetivo inicial por dispositivo |
| --- | --- | --- |
| Latencia visible | Filmar punta y pantalla con cámara externa de 240 fps o más. Medir 50 contactos, desde el contacto hasta el primer píxel visible. Informar mediana y percentil 95. | Percentil 95 de hasta 50 ms en la página normal a 60 Hz o más. A 240 fps cada fotograma representa unos 4,17 ms. |
| Fluidez durante escritura | Registrar intervalos de presentación durante 60 s con guardado activo. Repetir con papel denso y zoom. | Al menos 95 % de intervalos dentro de 1,1 veces el periodo objetivo. A 60 Hz el periodo es 16,67 ms y a 120 Hz, 8,33 ms. |
| Autoguardado | Medir desde la finalización de la acción hasta la confirmación durable, con al menos 100 acciones. | Percentil 95 de hasta 1 s en uso normal sin bloquear el hilo gráfico. |
| Memoria | Recorrer el cuaderno cinco veces y registrar memoria de proceso, cachés y recursos GPU al volver a la primera página. | Sin cierres por memoria ni crecimiento sostenido tras calentarse las cachés. Documentar el máximo por modelo. |
| Recuperación | Forzar 30 cierres en distintas fases de escritura y transacción sobre datos de prueba. Contrastar IDs, orden y contenido al reabrir. | Ninguna pérdida de revisiones confirmadas ni transacciones parciales. Cuantificar la pérdida de cambios pendientes. |

El tiempo de procesamiento interno no equivale a la latencia entre punta y pantalla. La [guía de Android sobre renderizado lento](https://developer.android.com/topic/performance/issues/render) ayuda a interpretar los plazos. Para una superficie nativa hay que comprobar la cobertura de las métricas y registrar los tiempos del propio renderizador.

### Ensayos de integridad

- **F01 · Orden de revisiones.** Retrasar la confirmación de la revisión 41 hasta después de editar la 42. Comprobar que «Guardado» espera la confirmación de la 42.
- **F02 · Disco lleno.** Denegar una escritura en un almacén de prueba. Verificar el aviso, mantener la cola, recuperar espacio y reintentar sin duplicar acciones.
- **F03 · Traslado de página.** Interrumpir el movimiento entre cuadernos antes y después de confirmar. Al reabrir, la página debe existir exactamente una vez.
- **F04 · Copia incompleta.** Truncar una copia de prueba e intentar importarla. Verificar que el original sigue intacto. Restaurar luego la copia válida en una biblioteca vacía.
- **F05 · Rotación y suspensión.** Cambiar tamaño, pasar a segundo plano y reconstruir la superficie. Comparar coordenadas del documento y selección de página antes y después.
- **F06 · Papel y acciones.** Recorrer las 24 combinaciones de papel con marcas en las esquinas. Cambiar el fondo, rotar cuatro veces, deshacer y rehacer. Verificar geometría, orden y medidas tras reabrir.
- **F07 · Accesibilidad y texto.** Renombrar un cuaderno «Álgebra y diseño» con teclado en pantalla. Repetir con TalkBack y fuente ampliada, y verificar que se anuncian herramienta activa, número de página y error de guardado.

## 4. Etapas propuestas

| Etapa | Entrega | Condición para avanzar |
| --- | --- | --- |
| 1 · Investigación | Comparativa, requisitos, análisis técnico y este protocolo | Diferenciar evidencia, hipótesis y pruebas pendientes. |
| 2 · Prototipo técnico | APK de una hoja con lápiz, goma, rechazo de palma y guardado, más prueba de teclado y accesibilidad | Registrar P01–P10 según capacidades, F01, F02, F05 y F07. Medir latencia en hardware. Resolver los bloqueos antes de elegir bibliotecas definitivas. |
| 3 · Primera versión funcional | Biblioteca, páginas, papel, cuatro herramientas, deshacer y restauración de copia editable | Cumplir R01–R14, pasar F01–F07 y repetir pruebas de palma y rendimiento con el editor completo. |
| 4 · Estabilización | Matriz de compatibilidad, regresiones automatizadas, instalación y actualización documentadas | Repetir sesiones largas y migraciones sin pérdida de datos confirmados. Publicar resultados por dispositivo. |
| 5 · Ampliaciones | Priorizar PDF, organización avanzada y estudio según las pruebas de uso | Para PDF, probar documentos mixtos, orden, orientación y recuento de páginas. Evaluar permisos y privacidad por cada prestación añadida. |

### Registro para futuras pruebas

| Fecha y commit | Equipo, lápiz, API y Hz | Caso y requisitos | Intentos y fallos | Mediana y p95 si aplica | Evidencia y decisión |
| --- | --- | --- | --- | --- | --- |
| Pendiente | — | — | — | — | — |

En GitHub se conservarán resultados agregados y ejemplos sintéticos reproducibles. Evitar capturas de apuntes personales, identificadores de dispositivo y registros privados.
