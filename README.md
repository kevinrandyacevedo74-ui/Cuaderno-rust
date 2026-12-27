# Cuaderno Rust

Cuaderno digital para **tabletas Android con lápiz activo y rechazo de palma**. La meta es que puedas apoyar la mano, escribir una página de apuntes y encontrarla intacta cuando vuelvas a abrir el cuaderno, incluso sin conexión.

**Etapa 1 · Investigación de producto y viabilidad técnica**

Consulta documental del 27 de diciembre de 2026. Este repositorio contiene el estudio previo al desarrollo. Aún no hay aplicación, APK ni resultados de rendimiento en dispositivos.

## Guía de lectura

| Documento | Qué permite decidir |
| --- | --- |
| [01 · StarNote, Notein y Apple Notes](docs/01-investigacion.md) | Qué aporta cada aplicación, qué muestran sus interfaces y qué dudas quedan. Incluye la matriz comparativa y las fuentes. |
| [02 · La primera versión](docs/02-producto.md) | Cómo crear, escribir, corregir y recuperar un cuaderno. Incluye el diseño adaptable y criterios de aceptación por requisito. |
| [03 · Rust en Android](docs/03-android-rust.md) | Cómo distinguir lápiz y mano, conservar la tinta y probar la arquitectura antes de elegir dependencias. |
| [04 · Pruebas y etapas](docs/04-validacion.md) | Qué medir en tabletas físicas, cómo reproducir fallos y cuándo avanzar. |

## Recomendación

Tomar de StarNote los ajustes rápidos del lápiz, de Notein el manejo de páginas y de Apple Notes el acceso inmediato a una nota. Juntos sugieren un editor con cuatro herramientas visibles, páginas de tamaño definido y guardado local automático.

La primera prueba de desarrollo debería responder a una pregunta concreta. **¿Puede una persona apoyar la mano, escribir, borrar y recuperar lo escrito sin que la palma deje marcas, cambie de herramienta o desplace la página?** Antes de añadir funciones de estudio, habrá que demostrarlo en hardware real.

## Estado de las decisiones

- **Confirmado** — Android para tabletas, lápiz con rechazo de palma, código de aplicación en Rust, cuadernos y páginas, tamaños y fondos de papel, dos orientaciones, escritura, resaltado, borrado, selección, interfaz adaptable y autoguardado.
- **Propuesto** — comenzar con páginas A4, A5 y Carta, almacenamiento local y un prototipo técnico de entrada en Rust. Las bibliotecas y la versión mínima de Android quedan sujetas a validación.
- **Pendiente de medir** — compatibilidad por modelo, latencia real, recuperación ante fallos y accesibilidad. Las funciones anunciadas por las aplicaciones de referencia no cuentan como pruebas de este proyecto.
