# 01 · Qué aprender de StarNote, Notein y Apple Notes

[Inicio](../README.md) · [Siguiente documento · Producto](02-producto.md)

**27 de diciembre de 2026 · Estudio documental y visual**

La diferencia que más afecta al diseño es la unidad de trabajo. En StarNote y Notein el usuario puede escribir sobre páginas y anotar documentos. En Apple Notes puede empezar con una idea y combinar después texto, escritura, imágenes y archivos en una nota. Para este proyecto conviene **conservar la página como unidad estable y permitir empezar a escribir sin configurar un cuaderno cada vez**.

## Alcance y calidad de la evidencia

Se compararon las descripciones de los desarrolladores, guías de uso, historiales de versiones y capturas oficiales. Se revisaron StarNote y Notein para Android y Notas de Apple en iPad. Las referencias a otras plataformas se indican expresamente. La ficha de StarNote corresponde al paquete `com.onyx.galaxy.global.note`. La de Notein corresponde a `com.orion.notein.global`.

Las fichas de Google Play consultadas indicaban actualizaciones del 24 y 25 de diciembre de 2026, respectivamente. Sus textos, imágenes, reseñas y opciones comerciales pueden cambiar. Los identificadores entre corchetes remiten al [registro de fuentes](#fuentes).

| Marca | Qué significa |
| --- | --- |
| D | La guía o ficha del producto describe la función. Puede depender de versión, idioma, hardware o plan. |
| V | La función o distribución se aprecia en una captura oficial. La imagen por sí sola no verifica el comportamiento. |
| NC | Las fuentes consultadas no permiten confirmarlo para la plataforma indicada. |
| Propuesta | Decisión sugerida para Cuaderno Rust. Se debe validar con usuarios y dispositivos. |

No se instalaron las tres aplicaciones ni se midieron latencia, autonomía o tasa de rechazo de palma. Las expresiones comerciales sobre fluidez no permiten clasificarlas por velocidad. Las reseñas sirven para diseñar casos de prueba, sin atribuir frecuencias ni fallos universales.

## Comparativa por tarea

| Tarea | StarNote · Android [S1–S2] | Notein · Android [N1–N9] | Apple Notes · iPad [A1–A8] |
| --- | --- | --- | --- |
| Empezar | D · Cuadernos por materia y plantillas | D · Nota rápida, cuaderno estándar o lienzo infinito | D · Nota rápida, incluso desde la pantalla bloqueada en equipos compatibles |
| Organizar | V · Biblioteca con portadas y panel lateral | D · Carpetas anidadas, etiquetas, favoritos, fijación y lotes | D · Carpetas, subcarpetas, etiquetas, carpetas inteligentes y notas fijadas |
| Recorrer páginas | V · Pestañas y panel de documento. Reordenación NC | D · Miniaturas, mosaico, reordenación y traslado entre documentos | D · Galería de notas y áreas de dibujo ajustables. Paginación de cuaderno NC |
| Tamaño de hoja | D · Lienzo infinito y plantillas. Lista de tamaños NC | D · A4, preajustes, medidas personalizadas de 200 a 5.000 pt y lienzo infinito | D · Área de escritura ajustable. Tamaño físico por página NC |
| Fondos | D · Plantillas de estudio y agenda. V · Cuadrícula | D · Plantillas, color, márgenes y espaciado | D · Líneas y cuadrículas |
| Orientación | V · Editor en ambas disposiciones. Giro de hoja NC | D · Giro de página y desplazamiento horizontal o vertical separados | NC · Selector de orientación de hoja dentro de la nota |
| Escribir | D · Lápiz, S Pen y dedo. V · Estabilización y grosor | D · Presión, pluma, bolígrafo, lápiz, caligrafía y favoritos | D · Dedo o Apple Pencil, grosor, opacidad, regla y refinamiento compatible |
| Resaltar | D · Marcador y subrayado de PDF | D · Marcador semitransparente y resaltado de texto | D · Marcador en Marcación y resaltado de texto |
| Borrar | V · Goma en la barra. Modos exactos NC | D · Trazo, píxel y círculo | D · Píxeles y objetos en Marcación. Tachado compatible en Notas |
| Seleccionar | D · Lazo, captura de área y mejora de escritura | D · Lazo para mover, copiar, transformar y enlazar | D · Lazo, selección por palabra o frase y copia como texto |
| Rechazo de palma | NC · Comportamiento por tableta | NC · Los modos de entrada no prueban el rechazo | NC · La experiencia con Apple Pencil no permite inferir el comportamiento en Android |
| Estudiar | D · Cinta para ocultar respuestas, capas, grabación y resúmenes | D · Cinta, audio vinculado a trazos, capas, enlaces y pantalla dividida | D · Audio, transcripción compatible, enlaces y secciones plegables |
| Buscar | NC · Alcance sobre manuscritos en Android | D · Título, manuscrito, PDF, cajas de texto y tablas | D · Texto, manuscrito compatible, imágenes y escaneos |
| Intercambiar | D · Importar, anotar y exportar PDF | D · PDF, formatos de oficina, imágenes y archivo nativo | D · Adjuntos, escáner, anotación de PDF y exportación con limitaciones |
| Guardar y recuperar | NC · Frecuencia y garantías locales. D · Exportación PDF | D · Autoguardado, papelera, copias, sincronización e historial | D · Notas locales o en iCloud y recuperación. Autoguardado explícito en Mac [A9] |

El conjunto exacto de cuatro fondos solicitado, incluido el **punteado**, se conserva por requisito propio aunque no esté documentado íntegramente en cada competidor. Tampoco se equipara una plantilla de agenda con una hoja de dimensiones físicas.

## StarNote · escribir y consultar material sin salir de la hoja

**Recorrido documentado.** Se puede reunir el material de una asignatura en un cuaderno, elegir una plantilla o importar las diapositivas en PDF, escribir con lápiz, distinguir pasajes con resaltado y exportar una copia anotada. La cinta permite tapar una respuesta para practicar. El lienzo infinito sirve para esquemas que desbordan una página. La grabación y los resúmenes de audio amplían el flujo de repaso [S1, S2].

**Lectura visual.** En las capturas de Google Play con el dibujo de una neurona, los controles de documento ocupan la parte superior y una segunda fila agrupa herramientas, muestras de color y grosor. El panel de pluma caligráfica permite ajustar ancho, estabilización y color, y añadir la configuración al estuche. En el lateral aparecen puntas con distintos grosores. La vista de biblioteca combina una columna de navegación con portadas en cuadrícula. En el documento de anatomía, la selección de texto abre una banda cerca del pasaje con opciones de marcado, copia, traducción y extracción [S1, V].

**Consecuencia de diseño.** Para alternar entre definición y ejemplo interesa cambiar de color sin reabrir un panel. Proponemos dos combinaciones recientes siempre accesibles cuando haya espacio. Un segundo toque sobre la pluma abre los ajustes. La banda de acciones de una selección debe situarse fuera del rectángulo de tinta seleccionada.

**Riesgo observado en la documentación.** Las notas de versión de Android describen correcciones de exportación incompleta o desalineada y de navegación tras mover contenido entre páginas. Dos reseñas de diciembre mencionan el bloqueo de zoom y el retorno inesperado a la goma. Son motivos para probar la persistencia del zoom y la restauración de la herramienta, además de comparar cada página exportada con su original. No permiten concluir que el problema persista [S1].

**Diferencia entre plataformas.** En iPad, la ficha también documenta carpetas, etiquetas, reproducción de tinta con audio, recuperación de capas y sincronización con un servicio externo [S3]. Estas funciones se consideran referencias de diseño. Su disponibilidad en Android requiere una comprobación independiente.

## Notein · mantener orientado al usuario en un cuaderno largo

**Creación y papel.** La nota rápida omite la elección de plantilla. El cuaderno estándar utiliza páginas delimitadas y el lienzo infinito permite ampliar el espacio. La web presenta A4 e infinito, mientras que el centro de ayuda detalla tamaños predefinidos y personalizados. Tiene sentido ofrecer A4 al principio y reservar los ajustes avanzados para quien los necesite [N1, N2].

**Navegación.** Se puede cambiar el fondo conservando el contenido, ajustar márgenes, girar una página y elegir cómo desplazarse. La ayuda indica un intervalo de zoom del 50 al 1.600 %. El panel lateral permite revisar miniaturas, esquema y comentarios. La vista en mosaico permite mover páginas entre documentos. La documentación de novedades muestra una barra lateral ajustable y trasladable a la derecha, con acceso a los archivos y a las páginas del documento activo [N4, N5, N8]. Es una referencia útil para separar «buscar otro cuaderno» de «buscar otra página».

**Herramientas.** El estuche conserva configuraciones favoritas. La pluma y el bolígrafo comparten ajustes. Hay grosor, transparencia, marcador, cinta, puntero láser, formas, regla y tres modalidades de goma. El lazo permite transformar contenido. Los modos de escritura, tacto y selección se suman a las vistas estándar, de concentración y de lectura [N3, N4]. Esta riqueza exige distinguir visualmente qué hará el próximo contacto. Una etiqueta breve junto al icono activo puede evitar que un toque destinado a desplazar la hoja termine borrando una fórmula.

**Organización y estudio.** Carpetas con portadas, etiquetas transversales, favoritos, papelera y operaciones por lotes permiten mantener una biblioteca. Un enlace conecta una página con otra. La pantalla dividida permite comparar un PDF con los apuntes, y tocar un trazo lleva al instante correspondiente de la grabación. El fabricante declara reconocimiento local para buscar escritura y funciones de estudio con IA sujetas a disponibilidad y plan [N4, N6, N9]. Buscar por título, reconocer tinta y convertirla a texto editable son tres capacidades distintas.

**Conservación.** La ayuda distingue guardado automático, copia local, copia en unidad remota, sincronización e historial de versiones [N2, N7]. Una reseña de la ficha británica menciona versiones duplicadas durante la sincronización [N9]. Para empezar conviene mostrar por separado el estado del guardado local y la fecha de una copia recuperable. Una sincronización futura necesitará identificar versiones divergentes.

## Apple Notes · capturar primero y organizar después

**Entrada rápida.** En un iPad compatible se puede tocar la pantalla bloqueada con Apple Pencil o invocar una nota rápida. Dentro de una nota el Pencil puede iniciar la escritura directamente. Para el dedo se activa Marcación. Si falta el título, la primera línea manuscrita puede sugerirlo en idiomas compatibles [A1, A3, A5]. El equivalente sencillo en Cuaderno Rust sería abrir una hoja titulada con fecha y hora y permitir renombrarla después.

**Lectura visual e interacción.** La ilustración de la supernova en la guía del iPad separa las acciones generales superiores de una paleta flotante inferior con puntas y colores. Al tocar de nuevo una herramienta se ajustan grosor y opacidad. El lazo rodea trazos, muestra el contorno y ofrece operaciones cerca del contenido. Con selección inteligente, dos toques eligen una palabra y tres una frase. En equipos e idiomas compatibles se puede enderezar, refinar o copiar como texto [A2–A4]. La selección geométrica es viable desde el inicio. Entender dónde termina una palabra exige reconocimiento adicional.

**Recuperación de información.** La galería brinda una pista visual. Las carpetas agrupan y las etiquetas clasifican una misma nota en varios temas. Una carpeta inteligente filtra por reglas sin duplicar el original. Los títulos plegables, enlaces mediante `>>`, listas, tablas, audio, adjuntos y escaneos convierten una nota en un documento mixto. Hay bloqueo, colaboración, menciones e historial de actividad para notas compartidas [A1, A6, A7]. Varias prestaciones dependen de la cuenta, el dispositivo o el idioma.

**Límite de intercambio.** La guía de exportación advierte que al convertir una nota con un PDF o escaneo de varias páginas en PDF, se incluye solo la primera página de ese adjunto [A8]. En un cuaderno académico, confundir ese resultado con una copia completa sería grave. La exportación deberá indicar el intervalo, conservar el orden y comprobar el número de páginas. La copia editable necesitará su propio formato.

## Qué conservar en tres escenarios habituales

| Escenario | Evidencia útil | Decisión para Cuaderno Rust |
| --- | --- | --- |
| Empieza la clase y aún no hay cuaderno | Nota rápida de Notein y captura de Apple [N2, A5] | Crear una hoja en «Apuntes rápidos» con un toque y trasladarla después. |
| Hay que corregir una ecuación rodeada de texto | Ajustes rápidos de StarNote, goma de Notein y lazo de Apple [S1, N3, A4] | Borrado por trazo, selección visible antes de mover y deshacer por acción. |
| Hay que localizar el esquema del tema anterior | Portadas de StarNote, mosaico de Notein y galería de Apple [S1, N5, A1] | Volver a la última página, navegar por miniaturas y buscar títulos. |

## Fuentes

**StarNote**

- S1 · [Google Play, ficha del desarrollador, capturas, novedades y reseñas](https://play.google.com/store/apps/details?id=com.onyx.galaxy.global.note&hl=en).
- S2 · [Sitio oficial de StarNote](https://starnote.ai/).
- S3 · [App Store, StarNote para iPad y su historial de versiones](https://apps.apple.com/us/app/starnote-notes-pdf-markup/id6751570915).
- S4 · [Product Hunt, presentación y opiniones](https://www.producthunt.com/products/starnote). Contexto cualitativo sobre sencillez y personalización.

**Notein**

- N1 · [Descripción general y comparación entre A4 y lienzo infinito](https://notein.ai/).
- N2 · [Primeros pasos, nota rápida, tamaños y guardado](https://help.notein.ai/category/getting-started?lang=en).
- N3 · [Estuche, trazos, resaltador, lazo y goma](https://help.notein.ai/category/handwriting-tools?lang=en).
- N4 · [Editor, modos de entrada, capas, audio y exportación](https://help.notein.ai/category/editor-tools?lang=en).
- N5 · [Gestión de páginas, orientación, zoom y vista dividida](https://help.notein.ai/category/page-management?lang=en).
- N6 · [Gestión de documentos, búsqueda y papelera](https://help.notein.ai/category/document-management?lang=en).
- N7 · [Sincronización, copias e historial](https://help.notein.ai/category/sync-backup?lang=en).
- N8 · [Demostraciones oficiales y novedades del editor](https://www.notein.ai/features).
- N9 · [Google Play, edición internacional de Android en Reino Unido](https://play.google.com/store/apps/details?id=com.orion.notein.global&hl=en&gl=GB).

**Apple Notes**

- A1 · [Uso de Notas, organización, búsqueda y adjuntos](https://support.apple.com/es-es/118442).
- A2 · [Dibujar en Notas y editar con el lazo](https://support.apple.com/es-es/108919).
- A3 · [Guía del iPad, dibujos y escritura en Notas](https://support.apple.com/guide/ipad/add-drawings-and-handwriting-ipada87a6078/ipados).
- A4 · [Guía del iPad, Marcación, selección y borradores](https://support.apple.com/es-es/guide/ipad/ipad6350b8dc/ipados).
- A5 · [Captura rápida con Apple Pencil](https://support.apple.com/guide/ipad/quickly-write-notes-ipad4c83e278/ipados).
- A6 · [Etiquetas y carpetas inteligentes](https://support.apple.com/es-es/102288).
- A7 · [App Store, fondos de papel, búsqueda y colaboración](https://apps.apple.com/es/app/notas/id1110145109).
- A8 · [Exportar o imprimir notas en el iPad](https://support.apple.com/guide/ipad/export-or-print-notes-ipad50c393a8/ipados).
- A9 · [Guardado automático en Notas para Mac](https://support.apple.com/guide/notes/create-and-edit-notes-not9474646a9/mac).
