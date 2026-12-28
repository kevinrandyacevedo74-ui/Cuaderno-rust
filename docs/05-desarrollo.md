# 05 · Desarrollo de Cuaderno 0.3.0

[Inicio](../README.md) · [Pruebas](08-version-0.3.0.md)

## Construcción reproducible desde el código fuente

Usar Linux x86-64, Rust 1.91.1, Java 21, Info-ZIP, Android SDK Platform 35, Build Tools 35.0.0 y NDK r27d (27.3.13750724). El manifiesto requiere API 26 como mínimo y declara API 35 como destino. Se utilizan las herramientas del SDK directamente. El proyecto no requiere Gradle, Java o Kotlin como lenguajes de la aplicación.

Las órdenes se ejecutan en la raíz del repositorio. Ajusta las ubicaciones a tu instalación y selecciona una clave de desarrollo fuera del proyecto. Para probar el renderizado en Linux instala Mesa con libEGL.so.1 y soporte OpenGL ES.

```bash
rustup toolchain install 1.91.1 --profile minimal
export RUSTUP_TOOLCHAIN=1.91.1
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
cargo test --locked --lib
EGL_PLATFORM=surfaceless cargo test --locked --lib -- --ignored
```

Si se extrajeron las herramientas manualmente, `BUILD_TOOLS` admite la ruta del directorio con aapt2, zipalign y apksigner. `ANDROID_JAR` admite la ruta del android.jar de API 35. La segunda prueba genera archivos PPM en `target/` sin necesitar una ventana.

### Firma y empaquetado

En la primera compilación local, crea una clave de prueba propia. Guarda la clave y su contraseña por separado. No publiques ninguna de las dos.

```bash
export CUADERNO_KEYSTORE="$HOME/.cuaderno/pruebas.p12"
mkdir -p "$HOME/.cuaderno" target
if [ ! -e "$CUADERNO_KEYSTORE" ]; then
    keytool -genkeypair -keystore "$CUADERNO_KEYSTORE" -storetype PKCS12 \
        -alias cuaderno -keyalg RSA -keysize 3072 -validity 10000 \
        -dname "CN=Cuaderno de pruebas"
fi
read -rs -p 'Contraseña de la clave de prueba ' CUADERNO_PASSWORD
export CUADERNO_PASSWORD
rustc --edition=2024 android/package.rs -o target/package
target/package
unset CUADERNO_PASSWORD
```

El ejecutable de empaquetado escrito en Rust compila las tres arquitecturas con Cargo y el archivo de bloqueo, enlaza los recursos con aapt2, incluye las bibliotecas nativas sin comprimir, alinea las bibliotecas a 16 KiB y verifica la firma y la alineación. El resultado es `target/Cuaderno-0.3.0.apk`. Una clave de prueba diferente no permite actualizar el APK público. Para probar firmas alternativas utiliza otro dispositivo o emulador sin datos importantes.

```bash
adb install -r target/Cuaderno-0.3.0.apk
adb shell am start -n io.github.kevinrandyacevedo74.cuaderno/android.app.NativeActivity
```

## Decisiones que se tomaron al implementar

| Módulo | Responsabilidad |
| --- | --- |
| [android.rs](../src/android.rs) | Actividad nativa, superficie EGL, OpenGL ES 3, escala, área de contenido, cola de entrada y ciclo de vida. |
| [input.rs](../src/input.rs) | Contactos por identificador, prioridad del lápiz, cancelación, goma, lazo, zoom y desplazamiento. |
| [geometry.rs](../src/geometry.rs) | Recorte de segmentos, ajuste de figuras y transformaciones de tinta. |
| [controls.rs](../src/ui/controls.rs) | Deslizadores, selector de color y ubicación de cuadernos. |
| [pdf.rs](../src/pdf.rs) | Escritura secuencial de páginas vectoriales en PDF 1.4, tamaños físicos, plantillas y tinta. |
| [downloads.rs](../src/android/downloads.rs) | Puente JNI desde Rust a las API de Android para publicar archivos en Descargas. |
| [model.rs](../src/model.rs) | Cuadernos, páginas, papel en milímetros, puntos con presión y geometría de selección. |
| [lib.rs](../src/lib.rs) | Operaciones de edición, navegación e historial de hasta 60 acciones por sesión de cuaderno. |
| [ui.rs](../src/ui.rs) | Interfaz, disposición por tamaño, caché de trazos, ancho variable y fondos generados. |
| [store.rs](../src/store.rs) | Cola de guardado, escritor, validación básica y recuperación. |
| [tests.rs](../src/tests.rs) | Secuencias de entrada, edición, persistencia y renderizado en Mesa. |
| [package.rs](../android/package.rs) | Construcción, empaquetado y firma del APK. |

**Entrada.** Los eventos llegan desde android-activity con su tipo de herramienta e ID. El lápiz cancela la operación táctil provisional. El editor ignora los contactos adicionales mientras el lápiz controla la hoja. Una cancelación individual se procesa por ID y una global se aplica al gesto activo. Se aprovechan las muestras históricas disponibles. La presión modifica el ancho de la pluma. La aplicación no necesita conocer el fabricante.

**Renderizado.** egui proporciona formas, fuentes y composición. egui_glow presenta los triángulos en OpenGL ES mediante EGL. Esta ruta reduce las capas necesarias para el primer APK. La malla de cada trazo se calcula en Rust y se reutiliza mientras se conserve la geometría y la vista. Al terminar un trazo se conserva el objeto editable. El resaltador se dibuja bajo la tinta habitual. El bucle espera eventos cuando la pantalla no cambia. En esta versión no se incorporaron wgpu ni Lyon.

**Almacenamiento.** La biblioteca se codifica con Serde y bincode bajo la cabecera CUADERNO y versión 2. El lector importa también la versión 1, con las carpetas y los colores recientes vacíos y las medidas originales de cada plantilla. Un hilo recibe revisiones por copia diferida, agrupa las pendientes y sincroniza un archivo temporal antes de sustituir el principal. La última versión se confirma a la interfaz tras finalizar la escritura. Una revisión anterior facilita la recuperación. Si ambas copias son ilegibles, se bloquea la edición para proteger los originales.

Esta estrategia simplifica la primera versión y reescribe la biblioteca completa. Conviene medir la amplificación de escritura, la memoria y el tiempo de apertura en bibliotecas extensas antes de ampliar el formato. Está pendiente evaluar un almacén por páginas y una copia editable exportable. El almacenamiento limita la serialización a 512 MiB, sin garantía de que todos los dispositivos puedan abrir una biblioteca de ese tamaño.

**Interfaz y teclado.** Los controles y un teclado compacto para títulos en español se dibujan en Rust. No hay integración completa con el teclado del sistema ni con TalkBack. Las imágenes del README son pruebas del renderizador, sin inyección de datos de ejemplo en la aplicación distribuida.

## Cambios en la 0.2.0

**Entrada y ajustes.** Si Android envía eventos de proximidad del lápiz, el editor cancela la operación táctil provisional sobre la hoja y evita iniciar otra durante un máximo de 220 ms desde la última señal. La salida de la punta levanta esa protección. Esta ventana acotada evita bloquear el dedo si el controlador omite la salida. La pluma suaviza únicamente el punto anterior, en tiempo constante por muestra. El filtro respeta el primer y el último punto, los giros de 90° o más y los trazos de resaltador. El ajuste Suave limita cada desplazamiento a 0,12 mm e Intenso a 0,32 mm. Las preferencias de suavizado y presión se guardan en un archivo independiente de dos bytes en el directorio privado. La biblioteca conserva su cabecera y estructura.

**Exportador.** La interfaz toma una instantánea de las páginas mediante referencias compartidas. Un hilo independiente escribe el PDF directamente al archivo, sin rasterizar el cuaderno. La conversión es de 72 puntos por 25,4 mm. Cada hoja tiene su propia caja de página. La transparencia del resaltador se aplica antes de pintar la pluma. El ancho de la pluma se aproxima con la presión media de cada segmento. La escritura utiliza longitudes indirectas para los flujos y conserva los desplazamientos de los objetos para la tabla de referencias cruzadas.

**Destino.** Desde API 29 se crea una entrada pendiente en MediaStore.Downloads, se escribe mediante un descriptor de archivo y se publica al terminar. Si la escritura falla se intenta eliminar la entrada incompleta. En API 26–28 se utiliza la carpeta pública de descargas con el permiso de escritura limitado a esas versiones. El título se sanea y se añade una marca de tiempo para distinguir las copias. No se envían archivos a la red.

## Cambios en la 0.3.0

Los identificadores de carpeta empiezan en 1. El 0 representa la raíz. Cada carpeta puede apuntar solo a la raíz o a una carpeta anterior, lo que impide los ciclos al cargar. Al mover un cuaderno cambia su referencia a la carpeta, sin duplicar páginas. Los colores personalizados se codifican separadamente de los índices de paleta. Pantalla y PDF comparten las dimensiones físicas y los colores.

El borrado parcial calcula la intersección de los segmentos con el área barrida por la goma, interpola los puntos de corte y guarda fragmentos editables. Una cancelación descarta el resultado provisional. El reconocimiento de figuras usa la desviación respecto de una recta, la simplificación de contornos y comprobaciones angulares y radiales. El lazo permite aplicar una transformación proporcional al grupo seleccionado.

El [flujo de pruebas](../.github/workflows/pruebas-cuaderno.yml) comprueba el formato, ejecuta también el renderizado con Mesa y genera un APK de comprobación sin firma con `target/package --unsigned`. La distribución pública se firma por separado. El archivo instalable y su suma se encuentran en [releases/v0.3.0](../releases/v0.3.0).
