# vulkan-grid: inicio de SmartTube dibujado con Rust + Vulkan

Esta copia de SmartTube se instala como `org.smarttube.vulkan` (icono "SmartTube Vulkan") y no pisa la
app de uso diario. La pantalla Vulkan es `tv/vulkan/VulkanHomeActivity.java`; datos, miniaturas (Glide) y
reproductor son los de SmartTube; el dibujo esta en `rust/`.

- Compilar, instalar y abrir: `bash vulkan-grid/deploy.sh` (variable `DEVICE` para otra IP).
- Medir: `adb logcat -s VKGRID` (`gfxinfo` no ve superficies Vulkan).

## Entorno
- Challenger: armv7 (solo se compila esa arquitectura), Mali-G52, Vulkan 1.1, 1080p a 60 Hz.
- Rust con toolchain host `stable-x86_64-pc-windows-gnu` + target `armv7-linux-androideabi`, clang del NDK 28.
- En `smarttubetv/build.gradle`: paquete distinto y Google Services/Crashlytics desactivados.

## Resultados (2026-12-28, datos reales sin sesion)
- Navegando con miniaturas reales: 16.7 ms de promedio (60 fps), maximos ~25 ms, pocos cuadros >20 ms.
- Sin sesion, inicio y tendencias vienen vacios: se usan Musica, Juegos, Noticias y Deportes.
- Abrir video y volver funciona.

## Menu, buscador y videos
- Izquierda desde la primera tarjeta abre el menu; Arriba desde la primera fila va a "Buscar".
- Buscar usa el teclado de Android (con voz); los resultados se dibujan en la grilla.
- "Cuenta" abre el inicio de sesion de SmartTube. Probado con sesion: Inicio, Suscripciones, Historial.
- Mantener OK abre el menu de video de SmartTube. Cerca del final de una fila o grilla se pide mas.

- Barra de "ya visto" (de la cuenta + posicion guardada en la caja), puntos suspensivos y "Ajustes" en el menu.

## Sugeridos en el reproductor
- Bajar desde los controles abre una fila Vulkan transparente sobre el video (`SuggestionsOverlay.java`),
  con los mismos grupos que arma SmartTube. Atras, o Arriba en la primera fila, la cierra.
- Con video 1440p reproduciendo: 60 fps de promedio, pero 5-16 cuadros lentos cada 120 (la GPU se comparte).
- Las filas de Leanback siguen existiendo debajo (asoman en los controles).
- Un toque abajo lo abre; al bajar de grupo se ven dos filas. Margen izquierdo propio (`LEFT_OVERLAY` en `scene.rs`).
- Se dibuja a 720p (`setFixedSize` en `VulkanGridView`). Medido con video de fondo: 720p ~17 ms y 4-24 cuadros lentos de 120; 1080p 18-21 ms y 22-43. El usuario lo vio y lo aprobó (2026-12-28).

## Estilo Aero Glass
- Paneles en degradado translucido, brillo en el canto y en la miniatura, esquinas de visor, resplandor cian en el foco (`scene.rs`).
- No usar fondo a pantalla completa ni marcos por tarjeta: bajaban el inicio a 24,7 ms por cuadro (sin ellos, 16,7).
- Para volver al estilo anterior: `rust/src/scene.rs.antes-aero` y `rust/shaders/quad.frag.antes-aero`.
- Titulo largo: se desplaza solo en la tarjeta seleccionada, con 1 s de pausa (`marquee` en `scene.rs`).
- Menu lateral con iconos en pixel art (`ICONS` en `scene.rs`, 11x11).
- Blip al mover el foco (`NavigationBlip.java`, `res/raw/aero_nav_blip.wav`); en los topes no suena porque `nativeKey` devuelve false.
- En Inicio, arriba a la derecha va el logo en pixeles (`LOGO` en `scene.rs`); las otras secciones muestran su nombre.

## Busqueda
- Pantalla propia (`search_screen` en `scene.rs`, estado `Search` en `data.rs`, logica en `VulkanHomeActivity`): teclado, sugerencias del servicio y hasta 8 recientes (prefs `vulkan_search`).
- `MICRO` abre el teclado del sistema, que tiene dictado.
- Version anterior de los archivos en `vulkan-grid/antes-busqueda/`.

## Velocidad
- Abrir: los datos del video enfocado se piden por adelantado (`prefetchFocused`). Primer video: de ~10 s a 2,7 s.
- SponsorBlock revisa cada 250 ms (antes 1 s).
- Saltos: 0,6 a 2 s en volver a reproducir, sobre todo por red; bajar `bufferForPlaybackMs` no mostro mejora y se dejo en 2500. Medir con `vulkan-grid/medir-salto.sh` (log `VKPLAY`).

- La posicion guardada (de la caja o de la cuenta) se fija antes de cargar (`restoreStartPosition`): saltar despues
  descartaba la primera carga. Mismo video, 10 aperturas de cada forma: mediana 3,59 s contra 2,26 s.
- Los sugeridos tambien adelantan el pedido, y se guardan los datos de 3 videos (`FormatInfoWrapper`): con uno solo,
  anotar el historial del anterior borraba el adelantado. Sugerido a primer cuadro: de ~5,5 s a ~2 s.
- El siguiente video ya lo adelanta SmartTube (`preloadNextVideoIfNeeded`). Desglose: `python vulkan-grid/medir-pasos.py`.

## Cabecera y primer tramo juntos
- Al arrancar un video (no en vivo) no se pide la cabecera aparte (`createFirstMediaRequest`, `DefaultSabrChunkSource`). Mediana 2,69 s contra 3,45 s (6 aperturas de cada uno).
- Si el primer tramo falla sin cabecera, se vuelve solo al metodo anterior. Forzarlo: `adb shell setprop log.tag.VKAPARTE DEBUG`. Comparar: `python vulkan-grid/comparar-apertura.py`.
- Version anterior (APK y fuentes SABR): `vulkan-grid/antes-unir/`. No probado: videos en vivo (siguen el metodo anterior), Shorts.

## Reposo y texto
- Solo se dibuja si cambia la escena o llega una miniatura (`renderer.rs`); las animaciones terminan en su destino
  (`approach`) y el titulo largo da 3 vueltas y se detiene. CPU quieto en el inicio: de 14 % a 1 % de un nucleo.
- Los hilos de miniaturas esperan un aviso (`thumbs.rs`) en lugar de preguntar cada 15 ms.
- `VulkanText.clean` cambia comillas, rayas y letras de adorno por Latin-1 y quita los emojis.
- El menu de video quita de la pantalla lo que borra; los canales bloqueados no se muestran.

## Falta
1. Avatar del canal en las tarjetas (descartado por ahora).
2. Emojis y alfabetos fuera de Latin-1 (japones, coreano...) no se muestran.
3. Pantalla de respaldo sin Vulkan (pospuesto).
4. Algunos cambios de Ajustes > Interfaz no aplican a la pantalla Vulkan.
5. La copia se compila como release y solo para armv7.

## Sugeridos y ritmo del video
- Sobre un video de 25 cuadros la caja actualiza la pantalla cada 40 ms (tambien en pausa); con 60, cada 16,7 ms.
  Comprobado el 2026-12-29 con `SurfaceFlinger --latency`: ni el adelanto, ni el ahorro en reposo, ni MAILBOX,
  `setFrameRate(60)` o mas imagenes lo cambian. MAILBOX solo hace que la app dibuje cuadros que no se muestran.
- Al volver al inicio tras un video de 24 o 25 cuadros se reproduce `res/raw/vk_ritmo60.mp4` (0,5 s, 16x10 px, color
  del fondo; `RateReset.java`). Sin el, el inicio se quedaba a ~27 ms por cuadro; con el, 16,8 ms (probado 2026-12-29).
