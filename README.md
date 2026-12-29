# SmartTube Vulkan

Versión personal de [SmartTube](https://github.com/yuliskov/SmartTube) para Android TV, con la pantalla de inicio
dibujada en **Rust + Vulkan** y un estilo propio (Aero Glass con letras e iconos en píxeles). No es una app
oficial.

![Pantalla de inicio, sección Juegos](vulkan-grid/capturas/inicio.png)
![Menú lateral](vulkan-grid/capturas/menu.png)

## Descargar

**[SmartTube-Vulkan-armv7.apk](descargas/SmartTube-Vulkan-armv7.apk)** (unos 28 MB)

### Requisitos

- **Android 7 o superior.** En versiones anteriores puede instalarse, pero no funciona.
- **Vulkan.** Sin él la pantalla de inicio no se dibuja y no hay otra de respaldo.
- **Procesador armv7 (32 bits).** En equipos de 64 bits suele funcionar, salvo los que ya no admiten apps de 32 bits.
- Solo se probó en un equipo (Mali-G52, 1080p a 60 Hz); en otros puede comportarse distinto.

### Instalar

1. Descarga el APK desde el enlace de arriba.
2. Pásalo al televisor con una memoria USB o una app como *Send files to TV* (o usa `adb install -r`).
3. Ábrelo con un explorador de archivos y permite instalar apps de fuentes desconocidas. Si Play Protect avisa,
   elige instalar de todos modos (está firmada con una clave de pruebas).

Se instala como una app aparte ("SmartTube Vulkan"), sin pisar tu SmartTube. Cada quien inicia sesión con su
propia cuenta.

## Qué cambia respecto a SmartTube

- Inicio, menú lateral, buscador y videos sugeridos dibujados con Vulkan.
- Buscador propio con teclado, sugerencias y búsquedas recientes.
- Los títulos largos se desplazan en la tarjeta seleccionada y hay un sonido al navegar.
- Videos que abren más rápido: los datos se piden por adelantado y la cabecera llega con el primer tramo.
- Los videos empezados cargan directamente donde ibas, sin cargar antes el principio.
- Salto de patrocinios (SponsorBlock) más preciso: revisa cada 250 ms.
- En reposo casi no gasta procesador: solo dibuja cuando algo cambia.
- El menú de un video (quitar, bloquear canal) actualiza la pantalla al momento.
- Las filas solo se desplazan si hay más videos a la derecha.
- Animación de carga propia, en píxeles.
- En cajas que se quedan lentas tras un video de 24 o 25 cuadros, el inicio recupera la fluidez solo.

## Más información

- Detalles, compilación y cómo clonar: [vulkan-grid/README.md](vulkan-grid/README.md)
- Análisis y pendientes: [vulkan-grid/ANALISIS.md](vulkan-grid/ANALISIS.md)

---

## Créditos

Basado en [SmartTube](https://github.com/yuliskov/SmartTube), de yuliskov y sus colaboradores. Licencia MIT
([LICENSE](LICENSE)).
