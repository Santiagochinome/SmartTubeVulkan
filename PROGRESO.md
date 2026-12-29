# SmartTube Mod — progreso

Fork de [SmartTube](https://github.com/yuliskov/SmartTube) (MIT) para acercar la interfaz a la de la app oficial de YouTube para TV, manteniendo la base de SmartTube (extracción InnerTube vía submódulo `MediaServiceCore`, login con cuenta real ya incluido).

## Entorno de build (confirmado funcionando)
- JDK: **Temurin 17** instalado en `C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot` (el JDK 21 que trae Android Studio NO sirve para este proyecto, Gradle 7.5 no lo soporta).
- Android SDK: `C:\Users\santi\AppData\Local\Android\Sdk` (ya estaba instalado con Android Studio).
- `local.properties` con `sdk.dir` ya configurado (no versionado, hay que recrearlo si se clona de nuevo).
- Submódulos (`MediaServiceCore`, `SharedModules`) inicializados con `git submodule update --init --depth 1`.
- Comando de build que funciona:
  ```
  set JAVA_HOME=C:\Program Files\Eclipse Adoptium\jdk-17.0.21.10002-hotspot
  gradlew.bat assembleStstableDebug
  ```
- APK generado en `smarttubetv\build\outputs\apk\ststable\debug\SmartTube_stable_33.02_universal.apk`.
- Variante usada: `ststable` (la "stable" de SmartTube; las otras son `stbeta` y `stfdroid`).

## Hallazgos clave
- **Login con cuenta real YA EXISTE** en SmartTube (`GoogleSignInPresenter`, flujo de código tipo "entrá a este link y escribí este código"). No requiere modificación.
- **InnerTube (parsing de YouTube) ya resuelto** por el submódulo `MediaServiceCore` — no tocar esa capa salvo para exponer datos que ya vienen en el JSON pero no se usan (como pasó con el avatar del canal).
- El propio mantenedor de SmartTube admite en su FAQ que nadie le dedicó tiempo a clonar visualmente la app oficial — es un hueco real, no algo ya resuelto en otro lado.
- Piezas clave para tocar el look de las tarjetas de video (home): `VideoCardPresenter.java`, `ChannelCardPresenter.java`, `ShortsCardPresenter.java`, `ComplexImageCardView.java`, layout `lb_video_card_view.xml`.

## Cambios hechos

### 1. Avatar circular del canal en las tarjetas de video (hecho)
El JSON de InnerTube ya traía el thumbnail del canal (`VideoItem.getChannelThumbnail()`) pero nunca se propagaba hasta la UI. Se conectó todo el camino:
- `MediaServiceCore/mediaserviceinterfaces/.../MediaItem.java`: + `getChannelThumbnailUrl()`
- `MediaServiceCore/youtubeapi/.../YouTubeMediaItem.java`: + campo/getter, seteado en `from(VideoItem)`
- `MediaServiceCore/youtubeapi/.../BaseMediaItem.kt`: + override (ruta de parsing "V2")
- `common/.../SimpleMediaItem.java`: + campo/getter
- `common/.../Video.java`: + campo `channelThumbnailUrl`, mapeado en `from(MediaItem)` y `from(Video)`
- `smarttubetv/.../ComplexImageCardView.java`: + `getChannelThumbnailView()`
- `smarttubetv/res/layout/lb_video_card_view.xml`: + `ImageView` circular de 20dp junto al nombre del canal
- `smarttubetv/.../VideoCardPresenter.java`: carga con Glide + `CircleCrop()`, oculta si no hay canal (ej. playlists)

### 2. Badge de duración/en vivo con forma de píldora (hecho)
Ya estaba superpuesto sobre la miniatura (no hubo que moverlo, eso ya lo hacía bien `ComplexImageView`/`text_badge_image_view.xml`), pero era un rectángulo negro pegado al borde. Ahora:
- `smarttubetv/res/drawable/badge_background.xml`: nuevo drawable con esquinas redondeadas (4dp)
- `smarttubetv/res/layout/text_badge_image_view.xml`: usa ese drawable, + margen (6dp/4dp) y padding para que no quede pegado al borde
- `smarttubetv/.../ComplexImageView.java`: `setBadgeColor()` ahora tiñe (`DrawableCompat.setTint`) el drawable redondeado en vez de reemplazarlo por un color plano (así sigue funcionando el rojo para "EN VIVO"/contenido nuevo)

### 3. Barra de progreso roja (verificado, no requirió cambios)
Ya existe soporte para `ProgressBarHorizontal.Red` según el tema elegido en ajustes — no hacía falta tocar nada.

### 4. Tipografía del título (hecho)
`lb_video_card_view.xml`: título pasa de `sans-serif-condensed` a `sans-serif-medium`, más parecido al peso de la app oficial.

## Verificado en emulador (Android TV API 33/36, ver sección de entorno)
- Badge de duración en píldora redondeada: **confirmado, se ve bien**.
- Tipografía del título: aplicada sin problemas.
- **Avatar del canal: no se ve en ninguna pantalla probada (Inicio, "videos siguientes"), y no es un bug.** YouTube ya no manda el thumbnail del canal en el JSON de esas pantallas en el formato moderno (`tileRenderer`/V2) — ni la app oficial puede mostrarlo ahí, el dato no llega del servidor. Se decidió **dejar el código como está** (no rompe nada, no cuesta mantenerlo) por si alguna pantalla que no probamos (página de canal, búsqueda) sí trae el dato, o por si YouTube vuelve a incluirlo en el futuro. No esperar que se vea en Inicio.

## Infraestructura de testing (nueva)
Se armó un emulador de Android TV para poder ver los cambios sin depender del Challenger físico:
- AVD `SmartTubeTV64`: Android TV API 36, imagen `x86_64` (la de 32 bits `x86` NO sirve: el reproductor tira `IllegalStateException: J2V8 native library not loaded` porque esa librería no tiene build de 32 bits).
- Comandos útiles (con `adb` del PATH en `AppData\Local\Android\Sdk\platform-tools`):
  ```
  emulator -avd SmartTubeTV64 -no-snapshot -gpu swiftshader_indirect
  adb install -r smarttubetv\build\outputs\apk\ststable\debug\SmartTube_stable_33.02_universal.apk
  adb shell monkey -p org.smarttube.stable -c android.intent.category.LAUNCHER 1
  ```
- **Ojo con git bash (MSYS) y rutas de adb**: para `adb shell`/`adb pull` con rutas del dispositivo (`/sdcard/...`), hay que escribirlas con doble slash inicial (`//sdcard/foo.png`) para que MSYS no las "traduzca" a una ruta de Windows. La ruta LOCAL de destino sí se deja normal (`/c/Users/...`).

## Decisión: NO hacer la barra de navegación superior (replanteado)
Se investigó en la práctica (capturas reales en el emulador) cómo está armado el menú de navegación actual: es un riel lateral izquierdo colapsable con íconos (`ExtendedHeadersSupportFragment` + `lb_browse_fragment.xml` de Leanback, vendorizado en el repo). Este patrón (riel lateral, no barra superior tipo YouTube móvil) **es el mismo que usa la app oficial de Android TV/Google TV** — la idea original de "barra de navegación superior" partía de confundir el diseño de YouTube móvil con el de TV.

Reemplazarlo por una barra horizontal implicaría reescribir lógica del core de Leanback (deslizamientos, anchos, foco con D-pad) que asume todo en eje horizontal en varios archivos vendorizados — alto riesgo de romper la navegación en toda la app, para un beneficio no confirmado. **Se descarta este ítem.**

Si se quiere mejorar el riel lateral, la vía segura es un retoque cosmético (colores, selected-state) sin tocar la lógica de Leanback — ver `IconHeaderItemPresenter.java` / `icon_header_item.xml`.

### 5. Acento rojo en el riel lateral (hecho, confirmado en emulador)
`IconHeaderItemPresenter.onSelectLevelChanged()`: el ítem seleccionado del menú ahora tiñe ícono y texto de rojo (`R.color.dark_red`) en vez de blanco genérico. Confirmado visualmente: se ve muy bien, parecido a la app oficial.

## Instalado y probado en la Challenger real (feedback recibido)
Se instaló el build acumulado vía pendrive en el disco D:. Feedback del usuario:
- Visual: bien.
- Rendimiento: ocasionalmente "se traba" (no todo el tiempo) — pide optimizar sin sacrificar nada.
- Búsqueda: funcional pero "poco intuitiva", preguntó si se pueden mostrar sugerencias tipo autocompletado de YouTube.

### Búsqueda: ya estaba resuelto, no había que hacer nada
`MediaServiceSearchTagProvider` ya llama a la API real de sugerencias de YouTube (`getSearchTagsObserve`), no solo historial. Probado en el emulador escribiendo "karol": aparecen sugerencias relacionadas reales ("karol karol g", "karol karol g tropicoqueta", etc.), igual que la app oficial. **No requirió cambios.**

### Rendimiento: builds debug vs release
Todo lo buildeado y probado hasta ahora era **debug** (sin optimizar). Se generó una build **release** (firmada con la keystore de debug porque el proyecto no tiene `keystore.properties`, ver más abajo) para comparar — debería sentirse notablemente más fluida sin sacrificar funciones, ya que `minifyEnabled` está deshabilitado igual (no hay riesgo de que ProGuard rompa algo).
- Comando: `gradlew.bat assembleStstableRelease` (mismo JAVA_HOME que debug).
- Firma para poder instalarla (no hay keystore propio):
  ```
  build-tools\37.0.0\apksigner.bat sign --ks ~/.android/debug.keystore --ks-pass pass:android --key-pass pass:android --out SmartTube_stable_33.02_universal_signed.apk SmartTube_stable_33.02_universal.apk
  ```
- APK release firmado probado en el emulador: funciona igual que la debug, badges en píldora OK.
- Causa probable adicional (patrón "a veces, no todo el tiempo" encaja mejor acá): la función **"Card preview"** (ajustes) reproduce un mini-video silencioso al quedarse ~2s sobre una miniatura en Inicio — consume CPU real justo quedándose parado, lo cual coincide con el síntoma. Si está activada y molesta, no hay forma de tenerla "gratis" (por naturaleza cuesta recursos); si se quiere fluidez total hay que desactivarla en Ajustes.
- Pendiente: copiar `SmartTube_stable_33.02_universal_signed.apk` al pendrive (no estaba conectado al pedir esto) y que el usuario la pruebe en la Challenger real para confirmar si mejora.

### 6. Tarjetas de video: separar nombre del canal en su propia línea (hecho, en build, pendiente verificar en emulador)
El usuario pasó capturas reales de la app oficial de YouTube TV. Diferencia concreta encontrada: en la oficial el bloque de texto bajo el título tiene **3 líneas** (título, canal, vistas·fecha) en vez de las 2 que tenía SmartTube (título, y una sola línea combinada "canal • vistas • fecha"). El badge de duración en píldora y el reproductor ya eran prácticamente iguales a las capturas, no se tocó nada ahí.
- `common/.../Video.java`: + `getSecondTitleWithoutAuthor()` — reusa la misma lógica de split por "•" que ya existía en `extractAuthor()` (privado), pero devuelve el resto de las partes (vistas/fecha) en vez del canal.
- `smarttubetv/res/layout/lb_video_card_view.xml`: nueva fila `channel_name_text` entre título y `content_text`; el avatar circular del canal (ver sección 1) se reposicionó junto a esta fila en vez de junto a `content_text`.
- `smarttubetv/res/values/dimens.xml`: `lb_basic_card_info_height` 52dp → 78dp (solo crece el área de texto, no la miniatura — `card_height` no se tocó).
- `smarttubetv/.../ComplexImageCardView.java`: + `setChannelNameText()`; `enableContent()` ahora también oculta la fila de canal (para que `TinyCardPresenter`, que desactiva el contenido, siga mostrando una sola línea como antes).
- `smarttubetv/.../VideoCardPresenter.java`: separa `video.getAuthor()` (canal) de `video.getSecondTitleWithoutAuthor()` (vistas/fecha); **si cualquiera de los dos da null, hace fallback al comportamiento viejo** (línea combinada) en vez de arriesgarse a mostrar menos info — así no se sacrifica nada en casos raros que no parseen bien.
- **Verificado en emulador (Inicio):** funciona perfecto — canal en su propia línea, "vistas • fecha" debajo, exactamente como la app oficial. Confirmado con contenido real (noticias, Nat Geo, películas, etc.).
- **Limitación encontrada en Búsqueda:** para algunos resultados de video de búsqueda, SmartTube no expone el canal como dato separado (`video.getAuthor()` da null — su único intento de extraerlo de `secondTitle` choca con un filtro anti-falsos-positivos que descarta resultados que empiezan con un número, como "3.8M"). En esos casos el código cae de vuelta al formato combinado de una sola línea (como era antes) — **no se pierde información, solo no se aplica la mejora ahí**. Mismo patrón que la limitación del avatar del canal (sección 1): se activa donde el dato está disponible, no rompe nada donde no está.
- Dos iteraciones de bugfix en el camino: la primera versión asumía que todo pantalla separaba canal/métricas con "•", pero Búsqueda las junta con espacio simple → se reescribió `getSecondTitleWithoutAuthor()` para ubicar el nombre real del canal (`getAuthor()`) dentro del string combinado y cortarlo ahí, sin asumir un delimitador fijo.

## Botón "YouTube" del control remoto (no es código de SmartTube, resuelto por el usuario)
El control de la Challenger tiene un botón dedicado que abría la app oficial de YouTube en vez de SmartTube. Esto NO se resuelve tocando el código del fork: el botón está mapeado a nivel del firmware/sistema del TV (lo configura el fabricante), no es algo que una app pueda reclamar por sí sola.
- Opción 1 (nativa, revisar en Ajustes > Mandos y accesorios > reasignar botones): no llegamos a confirmar si la caja la tenía.
- **Opción 2, la que funcionó: app "Button Mapper"** (sin root, usa permiso de Accesibilidad para interceptar el botón y redirigirlo a abrir SmartTube). El usuario la probó y ya le funciona.
- Pendiente si algún día deja de andar: opción 3 sería rootear la caja y editar el mapeo de teclas del sistema — no recomendado salvo necesidad real, riesgo de dejar la caja inestable.

## 7. Barra superior rediseñada: pill de búsqueda + logo de YouTube (hecho, confirmado en emulador)
El usuario pasó una foto real de la pantalla de Inicio de la app oficial de YouTube para TV. Se replicó la barra superior:
- **Pill de búsqueda** en vez del botón circular ("orb") de búsqueda: nuevo widget `SearchBarOrbView` (subclase de `SearchOrbView`) en `leanback-1.0.0/.../widget/SearchBarOrbView.java`. Tuvo que vivir en el paquete `androidx.leanback.widget` (no en el paquete de la app) porque necesita sobrescribir `getLayoutResourceId()`, que es package-private en `SearchOrbView` — es el único método que permite cambiar el layout inflado sin tocar la clase base compartida por los demás botones circulares (cuenta, idioma, PIP), que siguen igual.
  - Nuevo layout `leanback-1.0.0/.../res/layout/lb_search_bar_orb.xml`: un contenedor ancho (260dp) con ícono de lupa + texto estático "Search", en vez del círculo chico.
  - Nuevo drawable `lb_search_bar_pill.xml`: la forma de píldora envuelta en un `<inset>` (sin inset real) a propósito — así `getBackground()` deja de ser `GradientDrawable` y la animación de pulso de color de `SearchOrbView` (pensada para el círculo) queda sin efecto, y el fondo se mantiene gris sólido fijo.
  - Solo hizo falta cambiar el nombre de la clase en `lb_title_view.xml` (`SearchOrbView` → `SearchBarOrbView`); `NavigateTitleView.java` no se tocó porque sigue tipado como `SearchOrbView` (la subclase es compatible).
  - **Verificado:** se ve igual que la referencia y al enfocarlo + Aceptar sigue abriendo la pantalla de Search real sin problemas.
- **Logo de YouTube arriba a la derecha**: nuevo drawable vectorial `ic_youtube_logo.xml` (rectángulo rojo redondeado + triángulo blanco) reemplaza el ícono de la app en `BrowseFragment.updateBadge()`, más un `TextView` nuevo "YouTube" (`title_wordmark` en `lb_title_view_logo.xml`) que se muestra al lado, seteado visible desde el mismo método. Ya no se usa el ícono de "bridge"/app propio ahí.
- **Riel lateral: ítem seleccionado con pill blanca** (antes: texto e ícono se teñían de rojo). Cambiado en `IconHeaderItemPresenter.onSelectLevelChanged()`: ahora el fondo del ítem seleccionado es un `GradientDrawable` blanco redondeado (con un pequeño inset horizontal para no tocar los bordes del riel) y el texto/ícono pasan a negro — igual que "Home" en la captura de referencia. Se agregó padding al layout `icon_header_item.xml` para que la pill tenga margen interno.

## 8. Avatar + nombre de cuenta arriba del riel (hecho, confirmado en emulador)
Se agregó una fila fija arriba de la lista de secciones (`browse_headers`) con el avatar circular de la cuenta y su nombre, clickeable para abrir el diálogo de cuentas, como "Titi" en la captura de referencia del usuario.
- Layout override `smarttubetv/.../res/layout/lb_headers_fragment.xml` (antes no existía una versión de la app, se usaba la de `leanback-1.0.0` directo): se agregó `account_header_row` (avatar + nombre + línea divisoria) arriba del `VerticalGridView` (`browse_headers`), reposicionando este último con `layout_below`/`layout_alignParentBottom` en vez de `match_parent` a secas.
- **Problema de posicionamiento encontrado y resuelto**: el panel de headers (`browse_headers_root`) arranca en y=0, la MISMA coordenada que la barra de título — lo que se ve "más abajo" en pantalla (como "Home") no es porque el contenedor esté corrido, sino porque Leanback alinea el contenido de la grilla a una distancia fija del borde superior de su RecyclerView (`setWindowAlignmentOffset`, configurado vía el dimen `lb_browse_rows_margin_top` = 130dp, ya sobreescrito en `dimens.xml` de la app). Cualquier vista estática agregada arriba de la grilla (como nuestro avatar) queda tapada por la barra de título a menos que tenga su propio `marginTop` para "salir" de esa zona. Se ajustó con `android:layout_marginTop="70dp"` en `account_header_row` (suficiente para despejar la barra de título en el emulador probado, densidad 320dpi/1920x1080).
- **Problema de click encontrado y resuelto**: el click normal (`setOnClickListener` + pulsar Aceptar) no disparaba nada — el evento de tecla DPAD_CENTER/Aceptar no llegaba al `View.onKeyUp` por defecto cuando el foco está recién posicionado dentro del panel de headers en transición. Se solucionó agregando un `setOnKeyListener` explícito en la fila que intercepta `KEYCODE_DPAD_CENTER`/`KEYCODE_ENTER` en `ACTION_UP` y llama `performClick()` manualmente. (Nota para quien siga: en pruebas automatizadas con `adb shell input keyevent`, si se manda el click demasiado rápido después de mostrar el panel —antes de que termine la transición de apertura—, el evento se pierde igual; con un control remoto real esto no pasa porque nadie presiona tan rápido.)
- Lógica de datos/click en `ExtendedHeadersSupportFragment.java` (antes solo manejaba long-press de headers): ahora también implementa `MediaServiceManager.AccountChangeListener`, puebla avatar+nombre (`Glide` + `circleCrop()` si hay cuenta, o placeholder "None"/silueta si no), y conecta click → `AccountSelectionPresenter.nextAccountOrDialog()`, long-click → `AccountSettingsPresenter.show()` (mismo comportamiento que el botón circular de cuenta que ya existía en la barra superior).
- Nuevo drawable `circle_grey_bg.xml` (círculo gris sólido) para el placeholder del avatar.
- **Verificado en emulador:** avatar+"None" visible arriba de "Home" (con su pill blanca intacta), navegación con D-pad entre la fila de cuenta y la grilla funciona en ambos sentidos, y el click abre el diálogo "Accounts" (con "Sign in" y las opciones de cuenta) igual que el botón circular original.

## 9. Canales suscritos como ítems individuales del riel (implementado, pendiente de prueba con cuenta real)
Replica el comportamiento de la app oficial donde los canales suscritos aparecen como entradas individuales con avatar justo debajo de "Home" (ej. "MajinPhil", "Lazy Mattman" en la captura de referencia).

**Descubrimiento clave:** la app YA tenía toda la infraestructura necesaria para esto, como una función manual existente: "Pin to sidebar" / "Add channel to the sidebar" (menú contextual de un video/canal, `BaseMenuPresenter.togglePinToSidebar()` → `BrowsePresenter.pinItem(Video)`). Esto ya crea un `BrowseSection` individual con el avatar del canal como ícono (`item.getCardImageUrl()`), lo persiste (`SidebarService`), y registra su contenido (uploads de ese canal) para cuando se selecciona. No hizo falta crear una feature nueva desde cero — solo automatizar esta misma mecánica para que se dispare sola con los canales suscritos del usuario, en vez de requerir que el usuario fije cada canal a mano.

**Cambios:**
- `BrowsePresenter.java`: nuevo método `autoPinSubscribedChannels()`, llamado en `onAccountChanged()` (justo después de `updateSections()`). Solo actúa si el usuario está logueado (`getSignInService().isSigned()`) y **todavía no hay ningún canal fijado** (`hasAnyChannelPinned()` — chequea si algún pin existente tiene `channelId` seteado). Esto evita: (a) ejecutarse en modo invitado, (b) volver a agregar canales que el usuario fijó y luego sacó a mano, (c) duplicar si se dispara más de una vez (es idempotente por diseño, no por un flag persistido aparte).
- Al disparar, pide `getContentService().getSubscribedChannelsObserve()` (el mismo `Observable<MediaGroup>` que ya alimenta la sección "Channels" existente) y fija los primeros `MAX_AUTO_PINNED_CHANNELS = 10` canales suscritos, convertidos a `Video` vía el helper ya existente `Video.from(MediaItem)`.
- **Posición en el riel:** el pin manual existente (`SidebarService.addPinnedItem`) siempre agrega al final de la lista (heurística vieja, pensada para pins manuales). Para que los canales auto-fijados aparezcan justo debajo de "Home" (como en la referencia), se agregó un overload `addPinnedItem(Video item, int atIndex)` en `SidebarService` y `pinItem(Video item, int atIndex)` (privado) en `BrowsePresenter`, que calculan el índice de "Home" (`getSidebarService().getSectionIndex(MediaGroup.TYPE_HOME)`) e insertan ahí. El pin manual del menú contextual sigue usando el comportamiento viejo (se agrega al final) — no se tocó esa ruta para no cambiar el comportamiento ya conocido por el usuario.
- **Bug de color corregido en el camino:** `IconHeaderItemPresenter` (que dibuja cada ítem del riel) le aplicaba un `setColorFilter()` monocromo a TODOS los íconos al seleccionarlos/deseleccionarlos — correcto para los íconos vectoriales genéricos (Home, Shorts, etc.) pero le arruinaba el color a una foto de avatar real de canal (la dejaba teñida de blanco/negro sólido). Se corrigió para que el filtro de color solo se aplique cuando el ítem usa un ícono vectorial (`mIconUrl == null`); además se agregó `.circleCrop()` al cargar la imagen con Glide para que el avatar se vea redondo, como en la referencia.
- **Verificado en emulador:** se probó el camino MANUAL ("Add channel to the sidebar" desde el menú contextual de un video), ya que el emulador no tiene una cuenta real logueada con suscripciones para probar el camino automático. Confirmado: el avatar del canal se ve circular y a color (ya no monocromo), y la sección pineada funciona (al seleccionarla carga el contenido del canal). **Pendiente:** probar el camino automático de verdad con una cuenta logueada con suscripciones (no se pudo en este entorno por no tener credenciales de prueba) — en particular, confirmar que el orden quede justo debajo de "Home" como se espera.

## 10. Riel lateral colapsado tipo ícono-solamente (hecho, confirmado en emulador)
El usuario comparó fotos: en la app oficial el riel lateral queda SIEMPRE visible como una franja angosta solo-íconos mientras se navega por el contenido (no se esconde del todo), y se expande a íconos+texto solo al enfocarlo. SmartTube lo escondía completamente.

**Dos causas encontradas y corregidas** (en `leanback-1.0.0`, vendorizado):
- `HeadersSupportFragment.updateListViewVisibility()` ponía TODOS los ítems del riel en `View.INVISIBLE` vía `GridLayoutManager.setChildrenVisibility()` cada vez que `mHeadersEnabled=false` — y esa visibilidad es "pegajosa" (afecta también a los hijos reciclados después). Por eso el riel colapsado no mostraba ni los íconos. Arreglado en `BrowseSupportFragment.showHeaders()`: ahora siempre llama `setHeadersEnabled(true)` (nunca `false`), dejando las filas visibles sin importar el estado de colapso.
- Aun con eso, los íconos no se veían completos a 56dp de ancho colapsado: el estilo `Widget.Leanback.Headers.VerticalGridView` tiene su propio `paddingStart` (56dp, de `?attr/browsePaddingStart`) que se suma al padding de 10dp de cada fila. Arreglado subiendo `mod_browse_headers_collapsed_width` de 56dp a **104dp** en `leanback-1.0.0/src/main/res/values/values.xml`.
- **Verificado en emulador:** riel colapsado muestra los íconos (Home/Shorts/Kids/Sports/LIVE/Gaming/News) limpios sin texto; al enfocar se expande mostrando texto + pill blanca de selección; navegar a una sección (ej. Kids) carga contenido real y el riel se vuelve a colapsar correctamente; volver atrás reexpande mostrando la sección correcta seleccionada.

## 11. Teclado en pantalla + lista de historial vertical en Búsqueda (hecho, confirmado en emulador)
El usuario comparó una foto de la pantalla de Búsqueda de la app oficial (teclado propio en pantalla + lista vertical de historial/sugerencias con ícono de reloj + fila de video recomendados) contra SmartTube (usaba el teclado del sistema Android + una fila horizontal de tags). Pidió ambas cosas, con fidelidad total al diseño de referencia ("debe ser igual").

### Teclado en pantalla propio (reemplaza el teclado del sistema)
- `mSearchTextEditor.setShowSoftInputOnFocus(false)` en `SearchSupportFragment.java` (vendorizado en `ui/mod/leanback/search/`) suprime el teclado del sistema.
- Nuevo layout `smarttubetv/res/layout/search_keyboard.xml`: grilla de filas (A-G+⌫, H-N+123, Ñ-T+🌐 decorativo, U-Z+guion, y fila final ESPACIO/BORRAR/BUSCAR), estilizado con nuevos drawables/colores (`keyboard_panel_bg.xml`, `keyboard_key_bg.xml`, `keyboard_action_key_bg.xml`, bloque de colores en `colors.xml`, estilo `KeyboardKey` en `styles.xml`).
- `SearchSupportFragment.setupOnScreenKeyboard()`: cablea cada tecla genéricamente (lee el texto del `TextView` al momento del click, no al armar la UI — esto permite reusar el mismo mecanismo para el toggle de símbolos), más listeners dedicados para ⌫ (borra con `Editable.delete()`), ESPACIO, BORRAR (limpia todo) y BUSCAR (`submitQuery`).
- **Toggle de símbolos ("123"/"ABC")**: `toggleKeyboardSymbols()` alterna el contenido de las primeras 7 celdas de cada fila entre letras y un set de símbolos (`1-7`, `8 9 0 @ # $ %`, `& * ( ) _ + =`, `/ : ; " ' ? !`), dejando ⌫/🌐 intactos. El ícono 🌐 es decorativo (no interactivo, no hay teclado de idioma real que mapear).
- **Bug de layout encontrado y corregido:** el `<include>` en `lb_search_fragment.xml` tenía `android:layout_width="wrap_content"` — en Android, cuando un `<include>` especifica `layout_width`/`layout_height`, estos SIEMPRE pisan los del root del layout incluido. Como el panel del teclado declaraba un ancho fijo (620dp) en su propio XML, el `wrap_content` del `<include>` lo anulaba, y las celdas con `layout_width=0dp + weight` se achicaban a su contenido mínimo (parecía un teclado colapsado/angosto). Arreglado dándole al `<include>` un ancho explícito igual al deseado (460dp) en vez de `wrap_content` — además esto es necesario para que el propio `<include>` respete `layout_marginStart`/`layout_marginTop` (si no se especifica `layout_width` ahí, Android ignora TODOS los demás atributos de layout puestos en el `<include>`, no solo el ancho).

### Lista de historial/sugerencias vertical
- Nuevos layouts `search_history_item.xml` (ícono "↺" + texto) y `search_history_panel.xml` (contenedor vertical, 260dp, sin fondo propio — flota sobre el negro, como en la referencia).
- `SearchTagsFragmentBase.java`: se reemplazó el renderizado por fila horizontal de Leanback (`ListRow`/`TagPresenter`) por un `renderHistoryList()` que reconstruye el panel vertical a mano (`LinearLayout.addView` con vistas infladas) a partir del mismo `mSearchTagsAdapter` que ya traía los datos (historial Y sugerencias en vivo — es el mismo mecanismo, así que el panel sirve para ambos casos sin código extra). Click → `onItemViewClicked`, foco → `onItemViewSelected`, long-press → mismo diálogo de siempre ("Quitar del historial"/"Borrar historial", vía `OnItemLongPressedListener` guardado en un campo en vez de pasado al presenter viejo).
- `smarttubetv/res/values/dimens.xml`: `lb_search_browse_rows_align_top` subido de 147dp (default Leanback) a 580dp, para que la fila de resultados/recomendados no se superponga con el bloque teclado+historial.
- **Verificado en emulador, extremo a extremo:** letras insertan texto correctamente, ⌫/BORRAR funcionan, toggle 123↔ABC funciona (números y símbolos se ven y vuelven a letras sin perder el resto del layout), historial muestra sugerencias reales en vivo mientras se escribe ("ricardo arjona", "arjona exitos", etc. — mismo dato que ya traía `MediaServiceSearchTagProvider`), click en un ítem del historial actualiza la búsqueda y dispara nuevas sugerencias, long-press abre el menú "Quitar del historial"/"Borrar historial", y BUSCAR ejecuta la búsqueda real y reproduce un video de los resultados.
- **Fila de "recomendados" en búsqueda vacía**: se activó `SearchPresenter.loadRecommendedVideos()` (mismo `getRecommendedObserve()` que alimenta la sección Home) en vez de reactivar un camino viejo deshabilitado a propósito ("Don't show suggested videos... inaccurate and usually have problems with layout"). Dispara correctamente (confirmado por logcat), pero **no se pudo verificar visualmente**: el emulador no tiene cuenta logueada (la sección Home también aparece vacía por el mismo motivo) — pendiente de confirmar con cuenta real.
- Build release firmada generada y verificada (`apksigner verify` → `V3.0 Signer` presente) con todos los cambios de esta sesión (riel colapsado + teclado/historial). Queda en local (`smarttubetv/build/outputs/apk/ststable/release/SmartTube_stable_33.02_universal_signed.apk`); el pendrive D: se desconectó durante la sesión y el usuario pidió dejarlo en local por ahora.

### Ajuste fino de fidelidad vs. foto real del dispositivo (hecho, confirmado en emulador)
El usuario pasó una foto de la pantalla de Búsqueda real (Challenger) junto a una captura del emulador para comparar directamente. Se encontraron 5 diferencias concretas y se corrigieron:
1. **BORRAR/BUSCAR eran rojos, deben ser grises** (mismo color que el resto de las teclas) — se les sacó el `background`/`textColor` que los pisaba a rojo en `search_keyboard.xml`, ahora heredan el estilo `KeyboardKey` normal.
2. **Los ítems del historial tenían una caja gris de fondo** — en el original flotan como texto plano sobre negro. Nuevo drawable `history_item_bg.xml`: transparente en reposo, solo un fondo blanco redondeado cuando el ítem tiene foco (reemplaza a `keyboard_key_bg` en `search_history_item.xml`).
   - **Bug encontrado al cambiar esto**: el primer intento usó `<item android:color="@android:color/transparent"/>` como ítem por defecto del selector — esto rompía el inflado del layout en runtime (`MediaServiceSearchTagProvider: Error inflating class <unknown>`, tragado silenciosamente, lo que hacía que la lista de sugerencias/historial directamente no apareciera nunca, sin otro síntoma visible). Se arregló envolviendo ese color en un `<shape><solid .../></shape>` igual que el ítem "focused", que sí es válido.
3. **"123" debe decir "&123"** — se había sacado el "&" antes porque no entraba; ahora entra con `textSize=11sp`.
4. **Separación vertical entre la barra de búsqueda y el teclado era enorme** — el `marginTop` de los dos `<include>` (historial y teclado) en `lb_search_fragment.xml` estaba en 230dp; bajado a 110dp (barra de búsqueda mide 27dp de margen + 60dp de alto, así que 110dp deja un hueco chico, como en la foto real). `lb_search_browse_rows_align_top` bajado de 580dp a 460dp en consecuencia, para que la fila de resultados/recomendados siga sin pisar el bloque teclado+historial.
5. **Falta el acento "Á" chiquito arriba de la tecla "A"** — en vez de convertir la tecla en un layout compuesto (que hubiera roto el cableado genérico de clicks y el toggle de símbolos), se usó un solo `TextView` con un `SpannableString` de dos líneas ("Á" chico arriba, "A" grande abajo vía `RelativeSizeSpan`); el click sigue insertando "a" (o "1" en modo símbolos) leyendo de los arrays `KEYBOARD_LETTER_ROWS`/`KEYBOARD_SYMBOL_ROWS` en vez de leer el texto mostrado (que ahora incluye el acento decorativo). Al volver del modo símbolos, se reaplica la decoración manualmente (el toggle genérico la pisa con "A" plano al togglear).
- **Verificado en emulador, con capturas lado a lado contra la foto real**: layout prácticamente idéntico — historial sin cajas, teclado pegado a la barra de búsqueda, BORRAR/BUSCAR grises, "&123", "Á/A". Probado también que el toggle de símbolos sigue funcionando ida y vuelta sin romper nada.
- Nueva build release firmada generada con estos 5 ajustes, verificada (`VERIFIED OK`). Reemplaza la build anterior en el mismo path local.

### Título de la fila "recomendados" en búsqueda vacía
- `SearchPresenter.loadRecommendedVideos()` ahora usa un string propio `search_recommended_header` ("← De las búsquedas recomendadas" / "← From your recommended searches") en vez de reutilizar el genérico `recommended` (que también usa Home y otras partes, así que cambiarlo directamente habría afectado esos lugares). La flechita "←" es un sustituto simple del ícono circular de la foto real — no se implementó un `RowHeaderPresenter` custom con ícono real porque: (a) es puramente decorativo y de bajo impacto, (b) **no se puede verificar visualmente en el emulador** porque esa fila solo aparece con una cuenta logueada con historial real (mismo problema que la sección "Recomendados" de Home, documentado más abajo). Queda listo para cuando se pruebe con una cuenta real.

### Riel lateral (sidebar) — espaciado demasiado grande vs. la app oficial (corregido)
El usuario comparó una foto de su Challenger real contra el emulador y señaló que el estilo del menú lateral no coincidía: en el original los íconos están muy pegados entre sí y arrancan justo debajo de la barra de búsqueda, mientras que en la build había un hueco enorme antes del primer ícono y mucho espacio entre cada uno (por eso solo entraban 5 secciones en pantalla contra ~9 en el original). Causas encontradas y arregladas:
1. `lb_browse_rows_margin_top` (en `smarttubetv/res/values/dimens.xml`) estaba en 130dp — este valor lo usa Leanback tanto para alinear la grilla de contenido (Home) como el riel de headers (`BrowseSupportFragment.mContainerListAlignTop` → `mHeadersSupportFragment.setAlignment(...)`), así que also empujaba el riel mucho más abajo de lo necesario. Bajado a 60dp.
2. Se encontró un override YA EXISTENTE pero mal cableado: `styles.xml`'s `BrowseHeaderStyle` (aplicado al `VerticalGridView` del riel) apunta a `@dimen/browse_headers_vertical_spacing` (nombre propio, sin "lb_"), pero `dimens.xml` tenía ese valor comentado y en su lugar definía por error `lb_browse_headers_vertical_spacing` (el nombre de Leanback, que esa style en particular NO usa) — es decir, el intento de ajuste de una sesión anterior nunca había surtido efecto. Corregido definiendo `browse_headers_vertical_spacing = 8dp` (antes 21dp por default de Leanback, sin aplicarse realmente).
3. `icon_header_item.xml`: `paddingTop`/`paddingBottom` del ícono bajado de 8dp a 4dp cada uno, para achicar más cada fila.
- **Verificado en emulador**: con estos tres cambios combinados, el riel ahora arranca pegado a la barra de búsqueda (sin hueco) y caben 7 secciones en pantalla (Home, Shorts, Kids, Sports, LIVE, un ícono de control/gamepad y uno de noticias) en vez de 5 — mucho más parecido a la foto de referencia. Quedó pendiente de ajuste fino si el usuario todavía lo ve distinto (ej. seguir reduciendo espaciado, o agregar el ícono de "Buscar"/"Ajustes" al riel si corresponde — eso último depende de qué secciones tiene habilitadas el usuario en Configuración, no es necesariamente un bug).
- Nueva build release firmada generada con este cambio, verificada (`VERIFIED OK`).

### Reordenar barra superior (cuenta antes que buscador) y quitar el ícono de cuenta duplicado
Comparando la misma foto real, el usuario notó que en el original el orden de la barra superior es [avatar de cuenta] → [mic/buscar], al revés de la build (mic/buscar primero, cuenta después), y además preguntó por qué había dos íconos de persona en pantalla a la vez.
- **La duplicación**: con `uiautomator dump` se confirmó que existían DOS elementos de cuenta simultáneos: (1) `account_orb` en la barra superior (`lb_title_view.xml`, parte de `NavigateTitleView`, con click para cambiar de cuenta y long-press para ajustes), y (2) `account_header_row` en el propio riel lateral (`lb_headers_fragment.xml` + `ExtendedHeadersSupportFragment.java`), agregado en una sesión anterior para imitar al riel oficial pero que terminó siendo un segundo punto de entrada redundante (mismo ícono, mismas acciones) — es el chip "None" que aparecía flotando justo debajo de la barra de búsqueda. Se resolvió ocultando `account_header_row` (`android:visibility="gone"`, sin tocar su lógica Java por si se quiere reactivar) y dejando el cambio de cuenta solo en `account_orb` de la barra superior.
- **El reordenamiento**: `title_orb` (ícono de lupa + texto "Search", que es en realidad un único `SearchBarOrbView` con icono+label internos, no un widget de pill separado) y `account_orb` son hermanos dentro del mismo `LinearLayout` en `lb_title_view.xml`; como el layout es horizontal, el orden en el XML determina el orden visual. Se intercambiaron (cuenta primero, luego buscador) junto con sus márgenes (`layout_marginStart` pasó del ítem de cuenta al de búsqueda) y sus atributos `nextFocusLeft`/`nextFocusRight` para que la navegación con D-pad seguiera siendo coherente con el nuevo orden visual.
- **Efecto secundario y su arreglo**: al ocultar `account_header_row` (que antes empujaba el riel 70dp+contenido hacia abajo), el primer ícono del riel (Home) quedó pisando el borde inferior de la barra superior. Se intentó agregar `paddingTop` al `VerticalGridView` del riel, pero no tuvo efecto (Leanback ignora el padding al calcular dónde alinea el ítem seleccionado; usa en cambio el offset de `BrowseSupportFragment.mContainerListAlignTop`, que es el mismo `lb_browse_rows_margin_top` que ya se había bajado a 60dp). Se quitó el `paddingTop` (inútil) y en su lugar se subió `lb_browse_rows_margin_top` de 60dp a 90dp, suficiente para que el primer ícono del riel quede justo debajo de la barra superior sin superponerse.
- **Verificado en emulador**: orden correcto (avatar de cuenta primero, buscador después), un solo ícono de cuenta visible, sin superposición con la barra superior, 11 secciones visibles en pantalla de una vez. Se probó que el click en la cuenta sigue abriendo el diálogo "Accounts" (Sign in / Protect this account / Use separate settings / Show account selection on boot) y que el buscador sigue abriendo la pantalla de búsqueda con teclado e historial con normalidad — nada se rompió funcionalmente.
- Nueva build release firmada generada con estos cambios, verificada (`VERIFIED OK`).

### Fondo gris del menú lateral desplegado (clasheaba con la barra de búsqueda)

Al desplegar el riel lateral (mostrar íconos + texto), `HeadersSupportFragment`
pintaba su `VerticalGridView` completa (desde arriba del todo, detrás incluso
de la barra de búsqueda) con el color `brandColor` del tema activo (`#181818`
en los temas grises/teal, ligeramente más claro que el `windowBackground`
`#000000`/`#131313`). Como la barra de búsqueda es más ancha que el panel
lateral, quedaba medio pegada sobre ese rectángulo gris y medio sobre negro
puro, dando un aspecto "cortado"/asimétrico — justo lo que reportó el usuario
("se ve mal la barra de búsqueda... no tiene como simetría").

- `smarttubetv/src/main/java/.../tv/ui/browse/BrowseFragment.java` — en
  `setupUi()`, se eliminó la variable `brandColorRes` y la llamada
  `setBrandColor(ContextCompat.getColor(getContext(), brandColorRes))` se
  cambió a `setBrandColor(Color.TRANSPARENT)` (import `android.graphics.Color`
  añadido). Así el panel del riel ya no pinta un color propio: siempre se ve
  igual que el fondo de la ventana, tanto colapsado (solo íconos) como
  desplegado (íconos + texto), sin ningún rectángulo visible detrás.
- Esto no afecta a `setSearchAffordanceColor` (color del ícono de búsqueda),
  que sigue usando `brandAccentColor` del tema sin cambios.
- Verificado en el emulador en ambos estados del riel (colapsado e icono+texto
  desplegado, forzado con `adb shell input tap` sobre el ícono "Home"): fondo
  totalmente uniforme en los dos casos, sin franja gris, barra de búsqueda con
  forma de píldora completa y simétrica. Nueva build release firmada generada
  y verificada (`VERIFIED OK`).

### Píldora del ítem seleccionado del menú lateral (no abrazaba el contenido)

El usuario señaló que el ítem activo del riel (la "píldora" blanca, p. ej.
"Home") no se veía simétrico/limpio. Causa: `IconHeaderItemPresenter` ponía
el fondo seleccionado (`mSelectedBackground`, un `GradientDrawable` blanco
envuelto en un `InsetDrawable` con 6dp de inset) sobre `holder.view`, que es
la fila raíz completa (`match_parent`, ancho de toda la columna del riel).
Con textos cortos ("Home", "LIVE") eso dejaba un bloque blanco ancho con un
hueco vacío grande después del texto; con textos largos ("Subscriptions")
casi lo llenaba — aspecto despareja según la etiqueta.

- `smarttubetv/src/main/res/layout/icon_header_item.xml` — se quitó el
  padding horizontal de la fila raíz (`NonOverlappingLinearLayout`, ahora
  sin `paddingStart`/`paddingEnd`) y se envolvió el ícono + texto en un
  nuevo `LinearLayout` interno `wrap_content` (id `header_pill`,
  `paddingStart="10dp"` `paddingEnd="16dp"`, `gravity="center_vertical"`).
  Así el contenedor que recibe el fondo tiene exactamente el ancho del
  ícono+texto, no el de toda la columna.
- `smarttubetv/src/main/java/.../tv/presenter/IconHeaderItemPresenter.java`
  — se quitó el `InsetDrawable` (ya no hace falta, el contenedor ya está
  ajustado) y el fondo seleccionado ahora se aplica sobre
  `findViewById(R.id.header_pill)` en vez de sobre `holder.view` (con
  fallback a `holder.view` si no se encuentra la vista, por seguridad).
- Verificado con `uiautomator dump`: los bounds de `header_pill` cambian de
  ancho según la etiqueta (p. ej. "Home" ~230px, "Subscriptions" ~351px),
  confirmando que la píldora siempre abraza su contenido. Verificado también
  visualmente en el emulador navegando a "Shorts": la píldora blanca ahora
  tiene el mismo margen a ambos lados del ícono+texto, sin espacio sobrante.
  Nueva build release firmada generada y verificada (`VERIFIED OK`).

### Ícono y texto del menú lateral desalineados y muy separados

El usuario notó que, dentro de cada ítem del riel, el ícono y la palabra no
estaban alineados verticalmente y quedaban un poco separados. Medí los
píxeles sobre una captura (`header_icon` vs. el glyph real de
`header_label`): el ícono quedaba centrado en Y≈218 pero el texto, por un
`layout_marginTop="3dp"` que tenía la label, quedaba centrado en Y≈224 (6px
más abajo, justo el equivalente a esos 3dp a densidad 2x) — confirmando el
desalineamiento a simple vista.

- `smarttubetv/src/main/res/layout/icon_header_item.xml` — se quitó el
  `layout_marginTop="3dp"` de `header_label` (ya no hace falta, ahora
  `gravity="center_vertical"` del contenedor `header_pill` los centra a los
  dos por igual) y se redujo `layout_marginStart` de `10dp` a `8dp` para un
  espacio más ajustado entre ícono y texto.
- Verificado con captura + recorte ampliado (zoom x3) en el emulador: ícono
  y texto quedan alineados y con un espacio más compacto, en todas las filas
  (Home, Shorts, Kids, etc.). Nueva build release firmada generada y
  verificada (`VERIFIED OK`).

### Teclado/sugerencias de Búsqueda se quedaban superpuestos sobre los resultados

El usuario probó la búsqueda en su TV real y mandó fotos: al escribir una
consulta, confirmarla y navegar hacia los resultados (p. ej. bajar a la fila
"Shorts"), el teclado en pantalla y la lista vertical de sugerencias/historial
se quedaban visibles y superpuestos encima de las miniaturas de video, dando
un aspecto "trabado"/feo con texto e imágenes mezclados.

Causa: `search_keyboard_panel` (el teclado) y `search_history_panel`
(sugerencias/historial) son vistas superpuestas con posición fija dentro de
`lb_search_fragment.xml` (ver sección "Teclado en pantalla para Búsqueda").
Nunca se ocultaban al navegar — `search_history_panel` solo se ocultaba si
no había sugerencias (tamaño 0), y el teclado no se ocultaba nunca. La barra
de búsqueda sí se ocultaba correctamente al bajar de fila
(`SearchSupportFragment.updateSearchBarVisibility()`, basado en
`mRowsSupportFragment.getSelectedPosition()`), pero esa misma señal no se
reusaba para el teclado ni el panel de sugerencias.

- `smarttubetv/.../ui/mod/leanback/search/SearchSupportFragment.java`:
  `updateSearchBarVisibility()` ahora también oculta `search_keyboard_panel`
  cuando el usuario deja de "componer" la consulta (baja de la fila 0 con
  resultados ya cargados), y llama a un nuevo hook protegido
  `onComposingStateChanged(boolean composing)` para que las subclases hagan
  lo mismo con sus propios paneles.
- `smarttubetv/.../ui/search/tags/vineyard/SearchTagsFragmentBase.java`:
  sobreescribe `onComposingStateChanged()` para combinar ese estado con el
  tamaño de la lista de sugerencias (`mHistoryPanel` visible solo si hay
  sugerencias **y** se está componiendo la consulta).
- Verificado que compila. Al probar en el emulador, esta vez sí hubo red y
  aparecieron varias filas reales (Videos, "Recently uploaded", "Shorts"),
  pudiendo confirmar visualmente: en la fila 0 el teclado/sugerencias se
  comportan igual que antes (se ven, mientras se compone la consulta); al
  bajar a la 2da fila o más, el teclado, la barra de búsqueda y el panel de
  sugerencias desaparecen por completo, dejando solo los resultados —
  confirma que la corrección (reusar `getSelectedPosition() > 0`) funciona
  en el escenario real reportado por el usuario. Nueva build release firmada
  generada y verificada (`VERIFIED OK`).

### Lista de sugerencias/historial de Búsqueda sin límite de alto (se metía encima de los resultados)

El usuario mandó otra foto: incluso **en la fila 0** (sin haber bajado a
resultados todavía), la columna vertical de sugerencias ("ricardo arjona",
"ricardo arjona karaoke", ... "ricardo arjona letra") se extendía hacia abajo
lo suficiente como para pisar el texto "Search results for ricardo arjona" y
la fila de miniaturas.

Causa: `search_history_panel.xml` es un `LinearLayout` sin alto máximo ni
scroll — crece tanto como sugerencias haya. Con 8-9 sugerencias (lo normal
para una búsqueda con historial), su alto final supera el punto donde
Leanback empieza a dibujar la primera fila de resultados, sin importar si
el teclado/barra de búsqueda están en el estado "componiendo" correcto o no
(esto es un bug de layout, no de visibilidad/z-order como el anterior).

- `smarttubetv/.../ui/search/tags/vineyard/SearchTagsFragmentBase.java`:
  `renderHistoryList()` ahora limita cuántas sugerencias se agregan al panel
  (`MAX_HISTORY_ITEMS = 6`), aproximadamente la misma altura que el teclado
  en pantalla (328dp ≈ 6 filas de 48dp), para que nunca llegue a invadir el
  espacio de los resultados.
- Verificado en el emulador: la lista ahora corta en 6 ítems
  ("...ricardo arjona y grupo fir...") y deja completamente libre el header
  "Search results for..." y las miniaturas debajo. Nueva build release
  firmada generada y verificada (`VERIFIED OK`).

### Investigación: espacio en blanco a la izquierda en todas las pantallas (riel del menú colapsado)

El usuario pidió recortar, si se podía sin romper nada, el espacio en blanco
que queda entre el ícono del menú lateral (colapsado) y el contenido
(tarjetas de video) en todas las pantallas.

- Causa encontrada: `mod_browse_headers_collapsed_width` (104dp, controla el
  ancho del riel cuando el menú está colapsado a solo íconos —
  `BrowseSupportFragment.expandMainFragment()`/`setHeadersOnScreen()` en
  `leanback-1.0.0`) no es el único factor. La lista de ítems del menú
  (`browse_headers`, `VerticalGridView`) tiene además un `paddingStart` de
  **56dp** heredado de `Widget.Leanback.Headers.VerticalGridView` (vía
  `BrowseHeaderStyle` en `styles.xml`, que no lo sobreescribe) — el mismo
  padding que, en el menú **expandido**, separa la píldora del borde
  izquierdo (el look que el usuario ya había aprobado). Entre ese padding
  (56dp) + el padding propio de `header_pill` (10dp) + el ancho del ícono
  (32dp) = 98dp — por eso el riel colapsado necesita ~104dp como mínimo: no
  hay forma de angostarlo más sin empezar a cortar el ícono, a menos que se
  achique ese padding de 56dp.
- Intenté bajar `mod_browse_headers_collapsed_width` a 64dp sin tocar el
  padding → el ícono quedó completamente recortado/invisible en el menú
  colapsado (regresión, detectada y revertida antes de pasarla a release).
- Se le preguntó al usuario si quería recortar ese padding de 56dp (lo que
  sí permitiría angostar el riel de verdad, a costa de que el menú
  **expandido** quede más pegado al borde izquierdo) — eligió **no
  tocarlo** ("sin cambios, recomendado"). Se revirtió
  `mod_browse_headers_collapsed_width` a su valor original (104dp, igual
  que antes de esta investigación) — sin cambios netos en el espacio
  lateral, pero confirmado que el menú colapsado sigue mostrando el ícono
  correctamente.

### Vuelta atrás: sí se recortó el espacio del riel colapsado + separación avatar/búsqueda

El usuario insistió (con otra captura) en que ese espacio en blanco sí le
quita lugar útil a las miniaturas de video, y de paso notó que el avatar de
usuario quedaba muy pegado a la barra de búsqueda. Se decidió aplicar el
recorte "moderado" que se le había planteado (en vez de dejarlo sin tocar):

- `smarttubetv/src/main/res/values/styles.xml` (`BrowseHeaderStyle`): se
  agregó `android:paddingStart` = **32dp** (antes heredaba 56dp de
  `Widget.Leanback.Headers.VerticalGridView`/`lb_browse_padding_start`, sin
  sobreescribirlo). Esto afecta solo la lista de ítems del menú (no los
  controles de reproducción, que usan el mismo atributo compartido
  `?attr/browsePaddingStart` directo en su layout, sin pasar por este
  estilo).
- `smarttubetv/src/main/res/values/dimens.xml`:
  `mod_browse_headers_collapsed_width` bajó de 104dp a **78dp** (32dp
  padding + 10dp padding propio de `header_pill` + 32dp ícono = 74dp de
  mínimo; 78dp deja 4dp de margen sin llegar a destapar el borde de la
  primera letra de la etiqueta, que arranca a los 82dp — un primer intento
  con 84dp dejaba asomar un pixel/hilo del borde de la letra, se ajustó).
- Probado en el emulador: el riel colapsado ahora deja ~26dp más de
  contenido visible que antes (de 104dp a 78dp), el ícono se sigue viendo
  completo y sin ningún resto de texto asomando, y el menú expandido
  (íconos + etiquetas) se ve bien, solo un poco más cerca del borde
  izquierdo que antes (compensación esperada y aceptada).
- `smarttubetv/src/main/res/layout/lb_title_view.xml`: se agregó
  `android:layout_marginEnd="24dp"` a `account_orb` (el avatar), que antes
  no tenía margen propio y dependía del mismo `search_bar_right_items_margin`
  (20dp) usado entre los botones de la derecha (ajustes, PiP, etc.) — ahora
  el avatar y la barra de búsqueda quedan con una separación más clara
  (24dp + 20dp ≈ 44dp en total), sin tocar el espaciado entre esos otros
  botones.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).

### Segunda vuelta: recorte adicional + alineación del avatar con los íconos

El usuario pidió recortar un poco más el espacio y, de paso, notó (con otra
captura) que el avatar no quedaba alineado horizontalmente con la columna de
íconos del menú (ni colapsado ni expandido) — se veía corrido hacia la
derecha.

- `BrowseHeaderStyle`: `paddingStart` bajó de 32dp a **24dp**.
- `mod_browse_headers_collapsed_width` (dimens.xml): bajó de 78dp a **70dp**
  (24dp padding + 10dp padding de `header_pill` + 32dp ícono = 66dp mínimo;
  70dp deja margen sin destapar la etiqueta, que ahora arranca a los 74dp).
- Causa de la desalineación: la fila del título (avatar + buscador) usa su
  propio padding (`Widget.Leanback.TitleView`, estilo de Leanback), que
  también apuntaba al mismo `browsePaddingStart` compartido (56dp) — nunca
  se había sobreescrito para esta fila. Se agregó un estilo propio
  (`BrowseTitleViewStyle`, en `styles.xml`) con `paddingStart` = **24dp**,
  registrado vía el atributo `browseTitleViewStyle` en
  `App.Theme.Leanback.Browse`. Los 24dp se eligieron para que el centro
  horizontal del avatar (diámetro 52dp) coincida exactamente con el centro
  del ícono de cada fila del menú (24+26 = 24+10+16 = 50dp desde el borde
  izquierdo), en vez de solo copiar el valor del menú lateral.
- Probado en el emulador: avatar e íconos quedan en la misma columna, tanto
  con el menú colapsado como expandido; sin recortes ni restos de texto
  visibles; ganancia de espacio adicional confirmada.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).

### Tercera vuelta: todo un poco más pegado al borde izquierdo

El usuario pidió recortar un poco más, para que el conjunto (avatar + menú)
quede más pegado al borde de la pantalla.

- `BrowseHeaderStyle`: `paddingStart` bajó de 24dp a **16dp**.
- `BrowseTitleViewStyle`: `paddingStart` bajó de 24dp a **16dp** (mismo
  cálculo de alineación: 16+26 = 16+10+16 = 42dp de centro).
- `mod_browse_headers_collapsed_width` (dimens.xml): bajó de 70dp a **62dp**
  (16dp padding + 10dp padding de `header_pill` + 32dp ícono = 58dp mínimo;
  62dp deja margen sin destapar la etiqueta, que ahora arranca a los 66dp).
- Probado en el emulador: ícono completo sin recortes, avatar sigue alineado
  con la columna de íconos, conjunto visiblemente más cerca del borde
  izquierdo.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).
- Nota: si en el futuro se pide recortar aún más, revisar antes que no
  quede tan pegado al borde como para chocar con el "overscan" de TVs reales
  (la app ya usa `android:windowOverscan=true`, pero eso no genera margen
  automático — lo tiene que dejar el layout). 16dp se ve bien en el
  emulador; falta confirmar en la Challenger real.

### Bug encontrado en la Challenger real: un ícono del menú se asomaba sobre el avatar

El usuario mandó una foto de la TV real: con el menú colapsado y navegado a
la sección "Music", se veía una forma rara (parte del ícono de "Gaming")
asomando justo encima del avatar, como si flotara ahí. Se reprodujo igual
en el emulador navegando el menú hasta "Music".

- Causa: el menú lateral (`browse_headers`, un `VerticalGridView`) se
  desplaza para que el ítem SELECCIONADO quede siempre a una altura fija
  (90dp desde arriba, `lb_browse_rows_margin_top`/`mContainerListAlignTop`
  en `BrowseSupportFragment.java` de Leanback — confirmado leyendo
  `WindowAlignment.calculateKeyline()`, que calcula esa altura a partir del
  alto total de la vista, sin tener en cuenta ningún padding). Si el ítem
  seleccionado está varias posiciones más abajo en la lista (como "Music",
  8va posición), los 1-2 ítems justo arriba de él (p. ej. "Gaming") quedan
  desplazados por encima del borde superior de la pantalla — y como nada
  recortaba esa zona verticalmente (a diferencia del recorte horizontal del
  riel colapsado, que sí existe), un trocito del ícono quedaba visible,
  flotando sobre el avatar/la barra de título.
- Fix: se agregó `android:paddingTop` = `@dimen/lb_browse_rows_margin_top`
  (90dp, el mismo valor que ya se usaba para la altura de anclaje) al
  `BrowseHeaderStyle`. Como `VerticalGridView` recorta su contenido al área
  de padding por defecto (`clipToPadding=true`), y la altura de anclaje del
  ítem seleccionado no depende del padding (confirmado en el código de
  Leanback), esto recorta cualquier ítem que intente dibujarse por encima
  de esa línea sin mover ni un pixel la posición del ítem seleccionado.
- Probado en el emulador: navegando hasta "Music" (con el menú expandido o
  colapsado), ya no se ve ningún resto de ícono por encima de "Music" ni
  sobre el avatar.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).

### La app abría directo en "Music" en vez de "Home" (así se descubrió el bug anterior)

El usuario notó que al iniciar la app "parecía que el menú empezaba desde
abajo" — en realidad abría directo en la sección "Music" en vez de "Home".

- Causa: en `BrowsePresenter.refreshSections()` (`common` module) había un
  fallback — "Empty Home on first run fix" — que, si el usuario NO está
  logueado Y el historial está vacío, fuerza el arranque en
  `MediaGroup.TYPE_MUSIC` en vez de la sección configurada (Home por
  defecto), para no mostrar un Home completamente vacío. Como ni el
  emulador ni (aparentemente) la Challenger real tienen sesión iniciada
  todavía, la app siempre abría en Music — que fue justo donde se notó el
  bug del ícono superpuesto.
- Fix: se eliminó ese fallback por completo. Ahora la app siempre respeta
  la sección configurada en Ajustes (Home por defecto), sin importar si hay
  sesión iniciada o el historial está vacío.
- Probado en el emulador: arranque en frío ahora muestra "Home" (con el
  prompt de "Sign in" normal), igual que antes de tener historial.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).

### Avatar y buscador desaparecían al navegar el menú lateral

El usuario notó que, al navegar con el control entre las secciones del
menú lateral, el avatar y la barra de búsqueda desaparecían por completo
(mientras el reloj y el logo de YouTube seguían ahí) — se veía
inconsistente. Propuso dejarlos fijos, como el logo, y darles un fondo
para que no se vean "flotando" sin nada detrás si algo del contenido pasa
cerca.

- Causa: es el comportamiento por defecto de Leanback
  (`BrowseSupportFragment.updateTitleViewVisibility()`): cuando el menú
  lateral está expandido, el buscador (`SEARCH_VIEW_VISIBLE`) solo se
  muestra si la sección seleccionada es exactamente la primera (Home) —
  a diferencia del logo/reloj (`BRANDING_VIEW_VISIBLE`), que por una
  particularidad de cómo esta app arma sus secciones (todas como
  `PageRow`, no `ListRow` clásico) termina mostrándose siempre,
  sin importar la sección.
- Fix: en `NavigateTitleView.updateComponentsVisibility()` (que es quien
  recibe esos flags y controla los íconos de verdad) se desacoplaron el
  buscador (`title_orb`), el avatar (`account_orb`) y el selector de
  idioma (`language_orb`) de ese flag — ahora quedan siempre visibles
  (si están habilitados en Ajustes), igual que el reloj/logo, en vez de
  ocultarse según la sección seleccionada.
- Además se agregó un fondo degradado sutil detrás de toda la fila
  superior (`title_bar_scrim.xml`, aplicado como `android:background` en
  `BrowseTitleViewStyle`): negro semitransparente arriba que se desvanece
  hacia abajo, para que la barra se vea como un panel fijo "al frente"
  en vez de flotando directamente sobre miniaturas de video brillantes.
- Probado en el emulador: navegando hasta "Music" con el menú expandido,
  avatar y buscador ya no desaparecen; con el menú colapsado sobre
  miniaturas de música con colores/brillos fuertes, el degradado se nota
  sutilmente y mantiene legible la fila superior.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).

### Teclado en pantalla de búsqueda: flecha izquierda secuestraba el foco, y la "A" salía en mayúscula sin querer

El usuario reportó dos fallas probando el teclado en pantalla de la
búsqueda: (1) al presionar la flecha izquierda en cualquier tecla, el
foco saltaba directo a la barra de búsqueda en vez de moverse a la tecla
de al lado; (2) todas las letras se escriben en minúscula excepto la
"A", que siempre salía en mayúscula — y pidió que además exista una
forma de pasar a mayúsculas cuando se quiera.

- Causa del salto de foco: `SearchTagsActivity.onKeyDown()` interceptaba
  **todas** las pulsaciones de flecha izquierda mientras no hubiera
  resultados de búsqueda (`!mFragment.hasResults()`), sin importar en
  qué tecla estuviera el foco, y forzaba el foco de vuelta al campo de
  búsqueda. La intención original (comentario en el código) era solo un
  atajo para cuando no hay nada más a la izquierda (ej. la primera
  columna del teclado), pero la condición no distinguía eso y rompía la
  navegación normal dentro de la grilla (de "C" no iba a "B", iba
  directo al buscador). Fix: ahora solo se activa el atajo si
  `focusSearch(View.FOCUS_LEFT)` de la vista enfocada no encuentra nada
  (es decir, si de verdad no hay a dónde ir); si hay una tecla vecina,
  la navegación normal de Android se deja hacer su trabajo.
- Causa de la "A" en mayúscula: todas las teclas de letra insertaban su
  texto con `.toLowerCase()` menos la tecla especial de la "A" (que
  tiene lógica aparte porque además muestra la "Á" chiquita arriba, como
  en la app oficial) — a esa le faltaba la conversión.
- Función nueva agregada (pedida por el usuario): botón de mayúsculas.
  Se reutilizó la tecla del globo 🌐 de la fila de la "Ñ", que no hacía
  nada (`focusable="false"`, decorativa), y ahora es el botón de
  mayúsculas (⇧ normal / ⇪ activado). Con esto activado, todas las
  teclas —incluida la "A"— insertan la letra en mayúscula; desactivado
  (por defecto), todo se escribe en minúscula.
- Probado en el emulador paso a paso con `uiautomator dump` para
  confirmar el foco exacto en cada tecla: de "C" la flecha izquierda ya
  va a "B"; escribir "A" y luego "B" da "ba" (minúscula); activar el
  botón de mayúsculas y escribir "A" y "B" da "AB" (mayúscula).
- Ajuste pedido por el usuario tras ver la primera versión: que el
  teclado se vea en minúscula/mayúscula igual que lo que realmente
  escribe, no solo que funcione "por dentro" — antes todas las teclas
  se veían siempre en mayúscula sin importar el modo (por
  `android:textAllCaps="true"` en el estilo `KeyboardKey`, que fuerza el
  render a mayúscula aunque el texto interno sea otro), lo cual iba a
  confundir con un botón de mayúsculas que no cambiaba nada a la vista.
  Se quitó ese `textAllCaps`, las teclas de letra ahora arrancan en
  minúscula en el layout, y se agregó `updateKeyboardLabels()` que
  redibuja la etiqueta real de cada tecla (y la "Á/á" decorada de la
  tecla especial) cada vez que se activa/desactiva mayúsculas o el modo
  de símbolos — así la tecla siempre muestra exactamente lo que va a
  escribir.
- Confirmado visualmente en el emulador con capturas de pantalla: por
  defecto todo el teclado se ve en minúscula; al tocar ⇧ cambia a ⇪ y
  todas las letras pasan a verse en mayúscula; tocar una tecla en ese
  modo escribe la mayúscula correspondiente en el campo de búsqueda.
- Nueva build release firmada generada y verificada (`VERIFIED OK`).

## Resultados de búsqueda: segunda fila cortada abajo, sin poder bajar más
- Reporte del usuario: al buscar algo (ej. "spiderman"), la fila
  "Subidas recientes"/"Recently uploaded" (la segunda) quedaba
  literalmente cortada contra el borde inferior de la pantalla, y la
  flecha abajo no hacía nada más — no se podía ver la fila completa.
- Causa raíz: esta pantalla usa un "keyline" (punto fijo de alineación
  vertical de Leanback) mucho más grande de lo normal (460dp, en vez de
  los 147dp por defecto — `lb_search_browse_rows_align_top` en
  `dimens.xml`), puesto así a propósito para que la primera fila de
  resultados no quede tapada por la barra de búsqueda + teclado en
  pantalla mientras se está escribiendo. El problema: con pocas filas
  de resultados (lo normal, 1-2), no hay contenido suficiente arriba
  para que la grilla pueda "desplazar" la última fila hasta ese punto
  tan bajo — se queda pegada ahí, cortada, sin más margen para scrollear.
- Se probaron a tientas varias combinaciones de modo de alineación de
  Leanback (`WINDOW_ALIGN_HIGH_EDGE`, `WINDOW_ALIGN_BOTH_EDGE`,
  `setWindowAlignmentPreferKeyLineOverHighEdge(false)`) sin éxito real:
  visualmente no cambiaba nada. Investigando por qué, se descubrió que
  ninguno de esos intentos se había compilado nunca — el build fallaba
  silenciosamente cada vez (`cannot find symbol`) porque este archivo
  importa `androidx.leanback.R` (el R de la librería Leanback, no el de
  la app), así que un recurso nuevo (`lb_search_browse_rows_align_top_browsing`)
  solo definido en el `dimens.xml` de la app no se podía referenciar como
  `R.dimen.algo` sin más — hacía falta el nombre completo
  `com.liskovsoft.smartyoutubetv2.tv.R.dimen...`. El script de
  build+install seguía reinstalando igual el APK viejo sin darse cuenta
  del fallo de compilación, por eso ninguna prueba mostraba cambios.
- Solución final (ya funcionando, confirmado con capturas y logs en el
  emulador): en `SearchSupportFragment.updateSearchBarVisibility()`, que
  ya se ejecuta cada vez que cambia la fila seleccionada, se achica
  dinámicamente el keyline de 460dp a 147dp (normal) en el momento en
  que el teclado/barra de búsqueda se ocultan (`composing == false`), y
  se vuelve a 460dp si el usuario regresa a la primera fila. Con el
  keyline chico ya hay sobra de contenido para desplazar la última fila
  completamente a la vista, sin necesidad de ningún modo de alineación
  especial (se dejó `WINDOW_ALIGN_NO_EDGE`, el original).
- Verificado paso a paso con `adb logcat` (`onItemSelected 0` → `1`) y
  capturas de pantalla: con el teclado visible (fila 0 seleccionada) todo
  se ve igual que antes; al bajar a la fila 1, el teclado se oculta y la
  fila "Recently uploaded" se ve completa, sin cortes; al volver a subir,
  todo vuelve a la normalidad.
- Pendiente: build release firmada con este cambio (se generó y probó
  solo en debug hasta ahora).
- Pendiente (pregunta del usuario sin responder todavía): es poco
  probable que el corte de fila ocurra en Home, porque ahí el keyline es
  chico (90dp) y normalmente hay bastantes filas con contenido de sobra,
  pero el mecanismo de fondo es el mismo si alguna vez Home tuviera muy
  poco contenido.

## Resultados de búsqueda en una sola fila: pedido de cuadrícula de 2 filas
- El usuario insistió en que no le gusta que cada categoría de
  resultados (p.ej. "Search results for X", "Recently uploaded") se vea
  como una sola fila horizontal — quiere una cuadrícula de 2-3 filas por
  categoría.
- Esto es sencillo con Leanback: `ListRowPresenter` ya soporta
  `setNumRows(n)` de fábrica — la `HorizontalGridView` interna de cada
  fila pasa a mostrar n filas apiladas, con scroll horizontal por
  bloques de n tarjetas en vez de una sola fila infinita. Se activó con
  `mResultsPresenter.setNumRows(2)` en `SearchTagsFragmentBase.onCreate()`
  (este `mResultsPresenter` es compartido por todas las categorías de
  resultados en la pantalla de búsqueda, así que el cambio aplica a
  todas por igual).
- Al duplicar la altura de cada categoría, el corte de la última fila
  (ver sección anterior) volvió a aparecer, porque el keyline chico de
  "navegando" (147dp) ya no dejaba espacio suficiente para 2 filas de
  tarjetas completas. Se redujo ese keyline a 60dp
  (`lb_search_browse_rows_align_top_browsing` en `dimens.xml`) y quedó
  resuelto: la última fila de "Recently uploaded" se ve completa, sin
  texto cortado ni superpuesto.
- Probado en el emulador navegando con D-pad real hasta el final de los
  resultados y de vuelta al principio: 2 filas por categoría, sin
  cortes, teclado/barra de búsqueda se ocultan y reaparecen igual que
  antes.
- Pendiente: build release firmada con este cambio.

## Resultados de búsqueda: teclado/historial reaparecían al volver a la fila 0 (corte en TV real)
- Reporte del usuario (probado en la Challenger real, no reproducido en
  emulador): al bajar entre filas de resultados todo bien, pero al subir
  de vuelta a la primera fila, el teclado y el historial reaparecían y
  se veía un corte/daño visual — porque `updateSearchBarVisibility()`
  decidía si mostrar el teclado/historial según **la fila seleccionada**
  (`position <= 0`), así que apenas la fila 0 quedaba seleccionada (aunque
  el foco real todavía estuviera dentro de una tarjeta de esa fila, no en
  la barra de búsqueda) el teclado ya volvía a aparecer encima.
- El usuario propuso la solución: ocultar teclado/historial apenas se
  presiona "Buscar" (sin importar qué fila quede seleccionada), y
  mostrarlos de nuevo solo cuando el foco vuelve realmente a la barra de
  búsqueda — no solo a la fila 0.
- Implementado: `updateSearchBarVisibility()` ahora calcula `composing`
  según **dónde está el foco real de Android** (`getCurrentFocus()`), no
  según la fila seleccionada — con un
  `ViewTreeObserver.OnGlobalFocusChangeListener` en la raíz de la
  pantalla que la vuelve a llamar en cada cambio de foco. Si el foco está
  dentro de la grilla de resultados (`VerticalGridView`), `composing =
  false` (oculto); si no (barra de búsqueda, teclado en pantalla,
  historial), `composing = true`. El panel de historial, que ya se
  ocultaba/mostraba a través de este mismo valor (`onComposingStateChanged`
  en `SearchTagsFragmentBase`), quedó resuelto automáticamente sin tocar
  nada más ahí.
- Esto resuelve también otro problema chico: antes el teclado no se
  ocultaba hasta que una fila distinta de la 0 quedaba seleccionada; ahora
  se oculta en el instante en que el foco realmente entra a la grilla
  (justo al presionar "Buscar"), igual que pidió el usuario.
- Como la barra de búsqueda/teclado quedan con `View.GONE` (no
  enfocables) mientras se navegan resultados, hacía falta una forma
  explícita de volver: en `SearchTagsActivity.onKeyDown()` se agregó manejo
  de la flecha arriba — si al presionar arriba no hay ningún foco
  siguiente real (`focusSearch(FOCUS_UP)` da `null`, o devuelve la misma
  vista: así señaliza Leanback que ya no hay más adónde ir, en vez de
  `null` como una vista normal), se llama a `focusOnSearchField()`, que
  ahora primero vuelve a mostrar la barra/teclado (`setVisibility(VISIBLE)`)
  y recién después les da foco (antes solo intentaba el foco directo, que
  no funciona en una vista oculta).
- Verificado a fondo en el emulador con `adb logcat` (rastreando el foco
  real view por view) y capturas de pantalla: el teclado se oculta apenas
  se presiona "Buscar"; se mantiene oculto bajando y subiendo por todas
  las filas, incluida la primera; solo reaparece —sin cortes ni
  superposición— al presionar arriba desde la fila 0 y no haber más
  adónde ir, devolviendo el foco al campo de texto.
- Build release firmada (universal) generada, verificada (`apksigner verify`
  → exit 0, `VERIFIED OK`) y copiada al pendrive (`D:\`, "Contreras"). Pendiente
  únicamente: confirmación del usuario probando en la Challenger real (donde
  se había reportado originalmente).

## Resultados de búsqueda en grilla de 2 filas: la tarjeta seleccionada tapaba la fila de abajo
- Reporte del usuario con capturas: al seleccionar una tarjeta de la fila
  de arriba, la "pastilla blanca" de info (título + vistas, el panel que
  se pone blanco cuando la tarjeta está seleccionada) quedaba demasiado
  pegada — tapando un poco — las miniaturas de la sub-fila de abajo.
- Causa: `RowViewStyle` (el estilo que usa cada fila de resultados,
  incluida su propia grilla interna de 2 sub-filas por `setNumRows(2)`)
  solo definía `android:horizontalSpacing`, nunca `android:verticalSpacing`
  — así que las 2 sub-filas de una misma categoría quedaban prácticamente
  pegadas entre sí. Al seleccionar una tarjeta, el efecto de zoom de foco
  de Leanback (`ZOOM_FACTOR_SMALL`, ya usado en toda la app) la agranda
  un poco en todas direcciones, y sin espacio vertical de sobra ese
  agrandamiento (con su pastilla blanca) se montaba sobre la sub-fila de
  abajo.
- Solución: nuevo dimen `row_vertical_spacing` (28dp, en `dimens.xml`) +
  `android:verticalSpacing` agregado a `RowViewStyle` (`styles.xml`). Este
  estilo es específico de la grilla horizontal de cada fila (incluidas
  sus sub-filas internas), así que el cambio queda acotado a los
  resultados de búsqueda — no afecta el espaciado entre filas distintas
  en Inicio ni en ninguna otra pantalla (eso lo maneja un mecanismo
  aparte).
- Verificado en el emulador: con una tarjeta de la fila de arriba
  seleccionada, ahora hay un espacio limpio antes de la sub-fila de
  abajo, sin ninguna superposición. Se confirmó también que Inicio se ve
  igual que antes (sin cuenta logueada no hay filas de contenido para
  comparar, pero el mecanismo de este cambio no le aplica de todos modos).
- Build release firmada (universal) generada, verificada (`apksigner verify`
  → exit 0, `VERIFIED OK`) y copiada al pendrive (`D:\`, "Contreras"), junto
  con el fix de la sección anterior (es la misma build, incluye ambos
  cambios). Pendiente únicamente: confirmación del usuario probando en la
  Challenger real.

## Cambio de rumbo (2026-12-27): identidad visual propia en vez de clon de YouTube

El usuario decidió dejar de perseguir el "clon pixel-perfect de YouTube TV" como objetivo final y pasar a una identidad visual propia, con libertad creativa. Dirección elegida: **neo-skeuomorfismo / glassmorphism, revival de Frutiger Aero** (paneles de vidrio esmerilado, sombras suaves, acentos brillantes), nombrada internamente "Aero Glass".

### Paso 1: paleta y tipografía (hecho, confirmado en emulador)

**Implementado como un 9no esquema de color seleccionable** ("Aero Glass" en Ajustes > User interface > Color scheme), en vez de reemplazar el tema por defecto — así es reversible, comparable A/B contra los esquemas existentes (Teal, Dark Grey, Red, Dark Blue, etc.) desde el propio dispositivo, sin arriesgar la experiencia ya pulida.

- **Paleta** (`colors.xml`): fondo degradado azul-noche (`scheme_aero_background` `#0B1220` → `scheme_aero_background_dark` `#0F1F2E`), acento cian brillante (`scheme_aero_accent` `#38BDF8`), superficie/borde de "vidrio" (`scheme_aero_glass_surface` blanco @8%, `scheme_aero_glass_border` blanco @18%, para uso futuro en paneles), tarjeta seleccionada con tinte cian clarito (`card_selected_background_aero` `#D7F3FF`) en vez del blanco plano de los otros esquemas.
- **Tema** (`styles.xml` + `MainUIData.java`): nuevo `App.Theme.AeroGlass.{Player,Browse,Preferences,GuidedStep}` siguiendo el mismo patrón que los esquemas existentes (DarkGrey, Red, Blue), registrado como 9no `ColorScheme` en `MainUIData.initColorSchemes()`. String `color_scheme_aero_glass` ("Aero Glass") agregado en `strings.xml` (en y es).
- **Nota de performance:** no se implementó blur en tiempo real (glassmorphism "de verdad") — es costoso en hardware Android TV más viejo. Por ahora el "vidrio" es solo paleta (colores translúcidos listos para paneles futuros); el efecto de vidrio esmerilado real, si se quiere, debería simularse con capas semitransparentes + gradientes precalculados, reservando blur real (API 31+) solo para paneles estáticos.
- **Tipografía**: se descargaron las fuentes variables **Outfit** y **Inter** (Google Fonts, licencia OFL, en `smarttubetv/src/main/res/font/{outfit,inter}_variable.ttf`, licencias en `licenses/fonts/`). Se crearon 4 font-families de peso fijo vía `fontVariationSettings`: `outfit_semibold` (600, títulos), `outfit_medium` (500, menús/wordmark), `inter_regular` (400, metadatos), `inter_medium` (500, nombre de canal). Aplicadas en:
  - `lb_video_card_view.xml`: título → Outfit semibold, nombre de canal → Inter medium, vistas/fecha → Inter regular (antes: `sans-serif-medium`/`sans-serif-condensed`).
  - `icon_header_item.xml`: etiquetas del riel lateral (Home, Shorts, etc.) → Outfit medium.
  - `lb_title_view_logo.xml`: wordmark "YouTube" junto al logo → Outfit semibold (el wordmark/logo en sí no se tocó, ver pendientes).
  - Estos cambios de tipografía son globales (afectan a todos los esquemas de color, no solo Aero Glass) — es una mejora tipográfica independiente del color.
  - Nota de compatibilidad: `fontVariationSettings` requiere API 26+; en dispositivos más viejos (el flavor permite `minSdkVersion 21`) cae de vuelta al peso por defecto de la fuente variable (no crashea, solo se ve sin la variación de peso).
- **Verificado end-to-end en emulador:** build debug compila limpio, instalada, "Aero Glass" aparece y se puede seleccionar en Ajustes > User interface > Color scheme, tras reiniciar la app (la propia app lo pide) el tinte azul-marino y la tarjeta seleccionada cian se aplican en toda la UI (confirmado en pantalla de Búsqueda con tarjetas reales — título en Outfit, metadatos en Inter, fondo navy, pill de tarjeta seleccionada cian). El esquema por defecto (Dark Grey) queda intacto para quien no cambie nada.

### Pendiente / decisiones para las próximas rondas
- Logo/wordmark: sigue mostrando el logo+texto "YouTube" (heredado de la fase "clon"). Ahora que el objetivo cambió, probablemente haya que reemplazarlo por un nombre/logo propio del mod — no se tocó todavía porque es una decisión de marca aparte de paleta/tipografía.
- El acento del riel lateral (pill de selección) sigue siendo blanco fijo (hardcodeado en `IconHeaderItemPresenter`, no atado a `brandAccentColor`) — podría pasar a cian para que combine con Aero Glass.
- Si el usuario confirma que esta dirección le gusta en su Challenger real, se podría promover "Aero Glass" a default (cambiar el índice por defecto en `MainUIData`) en vez de dejarlo como opción.

### Paso 2: rediseño de las tarjetas de video (hecho, confirmado en emulador)

El usuario pidió continuar la línea "Nothing" (minimalismo industrial retro-futurista, transparencias) para las tarjetas de Video/Shorts/Tiny (`VideoCardPresenter` + `lb_video_card_view.xml` + `ComplexImageView`/`text_badge_image_view.xml` — Channel/Settings usan layouts separados y no se tocaron). Tras ver una captura de referencia de YouTube web, confirmó explícitamente **"sacarlas del todo"**: quitar vistas/fecha de la tarjeta por completo, dejando solo miniatura + título + canal.

Cambios, acotados a Aero Glass salvo donde se indica "global":
- **Vistas/fecha eliminadas (global):** se quitó el `TextView` `content_text` de `lb_video_card_view.xml` y su lógica de binding en `VideoCardPresenter.onBindViewHolder` (ya no se arma el combinado canal+metadata). `lb_basic_card_info_height` bajó de 78dp a 56dp (de 3 líneas a 2). Afecta a todos los esquemas, no solo Aero Glass — es la misma decisión de contenido para toda la app.
- **Panel de info tipo "vidrio" (solo Aero Glass):** nuevos drawables `card_info_glass_default.xml`/`card_info_glass_selected.xml` (relleno translúcido + borde, el segundo con borde cian de foco) usando `scheme_aero_glass_surface`/`border`/`accent`. Dos nuevos theme-attrs `cardInfoDefaultBackground`/`cardInfoSelectedBackground` (`format="reference"`, solo definidos en `App.Theme.AeroGlass.*`) resueltos en `VideoCardPresenter.onCreateViewHolder` vía `Helpers.getThemeAttr`; si no están definidos (0, los otros 8 esquemas) cae al relleno sólido de siempre sin cambios.
- **Esquinas tipo visor de cámara (solo Aero Glass):** nuevo drawable vectorial `ic_corner_bracket.xml` (una sola "L" cian, reutilizada con `scaleX="-1"` para la esquina espejada en vez de 2 drawables separados), agregado como 2 `ImageView` nuevas (`corner_bracket_top_start`/`top_end`) en `text_badge_image_view.xml` — solo arriba (abajo ya está ocupado por el badge/barra de progreso). Controladas por un 3er theme-attr `cardCornerBracket`, resuelto y aplicado dentro de `ComplexImageView.init()` (no hace falta tocar el Presenter para esto).
- **Badge de duración rediseñado:** fuente monoespaciada **Space Mono** (Google Fonts, OFL, licencia en `licenses/fonts/OFL_spacemono.txt`) aplicada al badge para todos los esquemas ("lectura técnica"); para Aero Glass específicamente, un 4to theme-attr `cardBadgeBackground` cambia el fondo sólido negro (`badge_background.xml`) por uno translúcido con borde (`badge_background_glass.xml`). Se agregó `ComplexImageView.clearBadgeTint()` y `VideoCardPresenter` ahora solo tiñe de rojo para LIVE/nuevo/próximo, y si no, limpia el tinte en vez de teñir de negro — antes `setBadgeColor()` siempre aplicaba un tinte sólido (incluso negro) vía `DrawableCompat.setTint()`, lo que aplanaba cualquier drawable de 2 tonos (relleno+borde) a un solo color y habría tapado el look de vidrio del badge.
- **Bug de layout encontrado y resuelto** (import ante para cualquier futuro elemento decorativo dentro de `ComplexImageView`): el corner-bracket derecho no aparecía pese a varios intentos (`layout_alignParentEnd`/`Right`, envolver en `FrameLayout` con gravity, forzar `layoutDirection="ltr"`, reordenar el XML). Causa real, encontrada leyendo el Java vendorizado de Leanback: `BaseCardView.onMeasure()` (`leanback-1.0.0/.../BaseCardView.java`) mide la región "main" (todo `ComplexImageView`) con `MeasureSpec.UNSPECIFIED`, así que cualquier regla `alignParent*`/`match_parent` dentro de `ComplexImageView` no tiene un ancho de padre real contra el cual resolverse y colapsa en silencio (se confirmó con fondos de depuración de colores sólidos: el contenedor "full width" terminaba midiendo lo mismo que el bracket izquierdo, unos 14dp). Solución: anclar ambos corner-brackets a `main_image` directamente (`layout_alignTop`/`alignLeft`/`alignRight="@id/main_image"`) en vez de al padre — `main_image` sí tiene un tamaño resuelto concreto (lo determina su propio bitmap), así que alinear contra él evita la ambigüedad por completo.
- **Verificado end-to-end en emulador:** build debug compila limpio, instalada sobre una instalación limpia (sin datos previos) con Aero Glass seleccionado desde Ajustes tras reiniciar la app. Confirmado en pantalla de Búsqueda ("musica") con tarjetas Video y Shorts reales: esquinas cian visibles en ambos lados de cada miniatura, panel de info translúcido con borde (borde cian más marcado en la tarjeta con foco), tarjeta sin línea de vistas/fecha, badge de duración con fondo de vidrio y fuente monoespaciada.

### Paso 3: feedback del usuario sobre el rediseño — 3 fixes (hecho, confirmado en emulador)

El usuario vio capturas del rediseño del Paso 2 y marcó 3 problemas: "yo los veo igual solo con colores distinto", "la letra no se nota" (el badge), y "mucho espacio innecesario" en las tarjetas.

- **Causa real del "espacio innecesario"** (el hallazgo importante de esta ronda): no era un problema de layout vacío sino de **contraste de texto roto**. `cardSelectedTextColor` (gris oscuro `#343434`) está pensado para el fondo claro/blanco de los otros 8 esquemas al seleccionar una tarjeta — pero el panel seleccionado de Aero Glass es oscuro (vidrio translúcido), así que el título quedaba casi invisible (gris oscuro sobre navy oscuro), dando la sensación de "panel vacío". Se confirmó haciendo zoom a la captura: el texto SÍ estaba ahí, solo ilegible. Fix: nuevo theme-attr `cardSelectedTextColor` (`format="reference"`), definido solo en `App.Theme.AeroGlass.*` apuntando a un color casi blanco nuevo (`scheme_aero_selected_text` `#F2FBFF`); `VideoCardPresenter.onCreateViewHolder` lo resuelve y usa en vez del gris si está definido (fallback al gris de siempre para los otros esquemas).
- **Espacio vacío real, adicional**: `info_field` en `lb_video_card_view.xml` tenía altura fija (`@dimen/lb_basic_card_info_height`, 56dp) — si el título entraba en 1 línea en vez de 2, o no había nombre de canal, sobraba espacio en blanco debajo. Cambiado a `wrap_content`: el panel ahora se ajusta exactamente al contenido de cada tarjeta (cambio global, no solo Aero Glass).
- **Fuente del badge "no se nota"**: pasó de `space_mono` (regular, vía font-family) a `space_mono_bold` directo, + `android:letterSpacing="0.06"` para un look más "lectura digital". Confirmado con zoom que ahora se distingue claramente de una fuente sans normal.
- **"Se ve igual, solo colores"**: se subió la opacidad del panel y borde de vidrio (`scheme_aero_glass_surface` 8%→15% blanco, `scheme_aero_glass_border` 18%→30%) y del badge (`scheme_aero_badge_glass`/`border` también más opacos), y las esquinas tipo visor de cámara pasaron de 14dp/stroke 3 a 18dp/stroke 4 (más grandes y gruesas, más presencia visual).
- **Verificado en emulador** con captura + zoom de pixeles: texto del título legible en la tarjeta seleccionada, sin espacio en blanco sobrante en ninguna tarjeta de la grilla, esquinas cian notoriamente más grandes, badge "3:18" en Space Mono bold claramente monoespaciado.

### Paso 4: "le falta alma" — profundidad real (hecho, confirmado en emulador, aprobado por el usuario)

Tras ver el Paso 3, el usuario dijo que lo ve "muy plano" y que "le falta alma, sentimiento" — no un bug puntual sino una sensación general de chatura. Antes de tocar nada más se le preguntó qué era concretamente, y entre varias rondas se identificó: profundidad real (sombra/relieve), no color ni jerarquía de texto.

- **Esquinas redondeadas reales**: `ViewOutlineProvider` + `setClipToOutline(true)` en el `ComplexImageCardView` raíz (nativo, no el viejo truco de foreground drawable que tenía un bug conocido — comentario ya existía en el código: `// NOTE: has visual bug with rounded corners`). Radio 16dp. Clippea TODO el stack vertical (miniatura+panel info) a una sola forma redondeada consistente.
- **Sombra nativa (elevation)**: `view.setElevation()`, 3dp sin seleccionar / 16dp seleccionada. Es la sombra "outline" nativa de Android (acelerada por hardware, NO blur en tiempo real) — mismo criterio de performance que ya se había aplicado al descartar el glassmorphism real.
- **Degradé en vez de relleno plano**: el panel de info (`card_info_glass_default/selected.xml`) y el fondo general (`aero_shelf_background.xml`, nuevo) pasaron de `<solid>` a `<gradient>` — un sutil brillo arriba oscureciendo hacia abajo, como luz agarrando una superficie de vidrio, en vez de un color chato.
- **Brillo (gloss) en la miniatura**: nueva `ImageView` `thumbnail_gloss` (banda de 56dp, gradiente blanco→transparente) superpuesta en la parte superior de cada miniatura, mismo mecanismo de theme-attr que las esquinas/badge (`cardThumbnailGloss`, solo Aero Glass). Mismo truco de anclaje a `@id/main_image` (no alignParent) que ya se usó para los corner brackets.
- Todo esto son theme-attrs nuevos (`aeroCardCornerRadius`, `aeroCardElevation`, `aeroCardElevationSelected`, `cardThumbnailGloss`) resueltos vía `Helpers.getThemeAttr` en `VideoCardPresenter`, 0 para los otros 8 esquemas (sin cambio de comportamiento ahí). **Importante (bug encontrado durante esta ronda):** los nombres iniciales `cardCornerRadius`/`cardElevation`/`cardElevationSelected` chocaban con atributos ya definidos por `androidx.cardview` (dependencia transitiva vía el módulo `slidableactivity`) con `format="dimension")`, rompiendo el merge de recursos (error críptico de AAPT2: *"Illegal char <:> at index..."*, que en realidad era un conflicto de formato de atributo, no un error de sintaxis). Se resolvió prefijando los nombres con `aero*`.
- **Investigación del espacio vacío persistente** (el usuario siguió viéndolo en la tarjeta seleccionada tras el Paso 3): se confirmó empíricamente vía `uiautomator dump` que **todas las tarjetas de una misma fila comparten exactamente la misma altura** (Leanback sincroniza la altura de fila al máximo necesario entre las tarjetas de esa fila) — no es un bug de nuestro layout ni algo resoluble solo con `wrap_content`/`minHeight`. Cuando una fila mezcla un título corto (1 línea, sin canal) con títulos largos (2 líneas + canal), la tarjeta corta queda con hueco abajo porque la fila entera se estiró a la altura que necesitan sus vecinas. Se explicó esto al usuario con el trade-off (achicar el hueco a la fuerza arriesgaría recortar el texto de las tarjetas con título largo); por ahora se dejó el panel en `wrap_content` + `minHeight=@dimen/lb_basic_card_info_height` (56dp), que es seguro (nunca recorta contenido) aunque no elimina el hueco en filas mixtas.
- **Verificado en emulador** y **aprobado por el usuario** ("Sí, va bien, seguir por acá") tras pregunta explícita comparando el antes/después.

### Paso 5: el hueco vacío SÍ tenía arreglo — la explicación del Paso 4 estaba mal (hecho, confirmado en emulador)

El usuario no se conformó con la explicación de "limitación de Leanback" y pidió mirar de nuevo si se podía arreglar. Dump de `uiautomator` + lectura de código revelaron la causa real, que no tenía nada que ver con el sincronizado de altura de fila de `GridLayoutManager` (esa teoría del Paso 4 era incorrecta):

- **`lb_video_card_view.xml` nunca se usó.** Es un layout muerto: `ComplexImageCardView extends ImageCardView` (clase estándar de Leanback) y el layout que de verdad se infla es `lb_image_card_view.xml`, donde `info_field` es un contenedor VACÍO que `ImageCardView` llena en tiempo de ejecución con `lb_image_card_view_themed_title.xml` (`title_text`) y `lb_image_card_view_themed_content.xml` (`content_text`) — IDs de stock Leanback, no `channel_name_text`/`channel_thumbnail` como creíamos. Confirmado con `uiautomator dump`: en la jerarquía real NUNCA aparece `channel_name_text`, solo `title_text` y `content_text`.
  - Consecuencia 1: **el nombre del canal nunca se mostró en toda la sesión** — `cardView.setChannelNameText(video.getAuthor())` llamaba a un método que busca `R.id.channel_name_text`, que en el árbol real no existe (`findViewById` devuelve null, no-op silencioso).
  - Consecuencia 2: las fuentes Outfit/Inter que se habían puesto en `lb_video_card_view.xml` para `title_text`/`channel_name_text` tampoco se vieron nunca — el `title_text`/`content_text` reales usaban la tipografía de stock Leanback.
  - Consecuencia 3 (la causa del hueco): como dejamos de llamar al método real `cardView.setContentText(...)` (reemplazado por el método muerto `setChannelNameText`), el `content_text` de stock se quedó **visible pero vacío** — y `ImageCardView.setContentText()` de stock solo cambia el texto, nunca la visibilidad, así que esa línea vacía seguía reservando su alto en cada tarjeta.
  - Un segundo contribuyente menor: `setTitleLinesNum`/`setContentLinesNum` (en `ComplexImageCardView`) llamaban a `TextView.setLines(n)` además de `setMaxLines(n)` — `setLines` fija también `minLines`, forzando SIEMPRE el alto de 2 líneas aunque el título real entre en 1.
- **Arreglo:**
  - `VideoCardPresenter.onBindViewHolder`: `cardView.setContentText(video.getAuthor())` en vez de `setChannelNameText(...)` — ahora el nombre del canal se muestra de verdad, en el `content_text` real.
  - `ComplexImageCardView.setContentText(...)`: override que, además de llamar a `super`, oculta la vista (`GONE`) cuando el texto es null/vacío, para no reservar espacio en blanco.
  - `ComplexImageCardView.setTitleLinesNum`/`setContentLinesNum`: se sacó el `setLines(n)`, queda solo `setMaxLines(n)` — el título ocupa 1 línea si entra en 1, 2 si necesita 2.
  - `VideoCardPresenter.updateCardBackgroundColor`: el color de texto seleccionado/no-seleccionado ahora se aplica a `R.id.content_text` (el real) en vez de `R.id.channel_name_text` (muerto).
  - Fuentes: se agregaron `imageCardViewTitleStyle`/`imageCardViewContentStyle` (atributos de tema que consume `ImageCardView` de stock) apuntando a estilos nuevos `Widget.App.ImageCardView.TitleStyle`/`ContentStyle` con Outfit semibold / Inter, puestos en el tema raíz `App.Theme.Leanback.Browse`/`.Player` — así sí aplican de verdad, y a los 9 esquemas de color (antes el plan era que fuera global, ahora lo es de verdad).
- `lb_video_card_view.xml` y los métodos `setChannelNameText`/`getChannelThumbnailView`/`channel_thumbnail` en `ComplexImageCardView` quedan como código muerto (no se tocaron todavía, para no ampliar el alcance de este arreglo) — candidatos a limpieza en una pasada futura.
- **Verificado en emulador**: captura de la fila "Over 20 minutes" muestra el hueco prácticamente eliminado (antes ocupaba la mitad de la tarjeta, ahora el panel se ajusta al contenido real) y, por primera vez, el nombre del canal visible ("Sentir Vallenato", "Reggaeton Urbano latin", "Deep Inovation", etc.) con tipografía Outfit/Inter visiblemente distinta a la de stock.
- Queda un hueco menor y específico: en la tarjeta **seleccionada**, cuando el título activa marquee (scroll horizontal), a veces se ve un resto de espacio entre título y canal — parece un artefacto de que el alto del título se midió en el layout inicial (sin marquee, texto quizás envuelto a 2 líneas) y no se re-mide al activarse el marquee en el foco. Mucho menor que el bug original; no bloqueante.

### Paso 6: tipografía VT323 para título/canal + sonido de navegación (hecho, confirmado en emulador)

- **Tipografía VT323**: el usuario pidió probar algo "tipo VT323" para título y nombre de canal (el badge en Space Mono ya le gustaba tal cual). Se bajó la fuente VT323 (Google Fonts, OFL, `licenses/fonts/OFL_vt323.txt`) y se aplicó en `Widget.App.ImageCardView.TitleStyle`/`ContentStyle` (los estilos reales del Paso 5) en vez de Outfit/Inter. Como VT323 es visualmente mucho más chica que su tamaño nominal (fuente de píxeles/CRT), se subió el `textSize` de 14sp→19sp (título) y 12sp→16sp (contenido/canal). Confirmado en emulador y aprobado por el usuario ("por el momento me gusta como se ve") — pendiente de confirmar legibilidad a la distancia real de un TV (solo se vio de cerca en el emulador).
- **Sonido de navegación**: blip corto (chirp ascendente 950→1500Hz, ~75ms, generado por síntesis con `numpy`/`wave` para no depender de ningún asset de terceros/licencia) que suena cada vez que una tarjeta de video recibe foco, para reforzar la identidad "terminal/HUD" (combina con VT323 + Space Mono). Implementación:
  - Archivo en `res/raw/aero_nav_blip.wav`.
  - Nuevo theme-attr `cardNavigationSound` (mismo patrón que el resto de Aero Glass: 0/sin sonido para los otros 8 esquemas, sin crear siquiera el `SoundPool` ahí).
  - Clase nueva `NavigationSoundPlayer` (paquete `ui.widgets.complexcardview`): un único `SoundPool` compartido por todas las tarjetas, cargado una sola vez de forma perezosa, con `setOnLoadCompleteListener` para no intentar reproducir antes de que termine de decodificar (se vio en el primer test un warning benigno `SoundPool: play soundID not READY` por reproducir antes de tiempo; se corrigió trackeando el estado real de carga en vez de asumirlo).
  - Enganchado en `ComplexImageCardView.setSelected(true)` — dispara una vez por cada tarjeta que pasa a estar enfocada, sin importar en qué fila/fragmento esté (es el único punto en común entre todas las filas/pantallas que usan tarjetas de video).
  - **Verificado solo que no rompe nada** (sin crashes, sin logs de error navegando rápido con D-pad) — no se pudo confirmar cómo suena de verdad desde este entorno (sin forma de escuchar audio del emulador). Falta que el usuario lo escuche y confirme volumen/tono/timing.
- **Build release firmada generada con estos dos cambios** (`assembleStstableRelease` + firma con la keystore de debug, `apksigner verify` → exit 0, `VERIFIED OK`) y **copiada al pendrive** (`D:\SmartTube_stable_33.02_universal-signed.apk`, reemplazando la anterior) para que el usuario la pruebe en la Challenger real.

### Pendiente
- Confirmación del usuario probando esta build en la Challenger real — en particular: cómo suena el blip de navegación (volumen/tono/timing, no se pudo verificar de oído desde este entorno) y si VT323 se lee bien a la distancia real de un TV (solo visto de cerca en el emulador).
- El hueco residual específico de la tarjeta seleccionada con marquee (ver Paso 5) — menor, no confirmado si vale la pena perseguir.
- El efecto de "vidrio" real (blur de verdad, no solo translúcido) sigue sin implementarse — nota de performance de la sección anterior sigue vigente.
- Limpieza de código muerto: `lb_video_card_view.xml`, `setChannelNameText`/`getChannelThumbnailView`/`channel_thumbnail` en `ComplexImageCardView` (ver Paso 5).

## Pendiente / posibles próximos pasos de la réplica visual
- Probar el auto-pin de canales suscritos con una cuenta real logueada (ver sección 9) — confirmar posición en el riel y que no se dupliquen si se repite el sign-in.
- Probar la fila de "recomendados" en Búsqueda vacía (sección 11) con una cuenta real logueada — en el emulador no se pudo ver nada por no haber sesión iniciada.
- El hueco vertical entre la fila de cuenta y "Home" quedó un poco más grande de lo ideal (por el offset fijo de 130dp que Leanback aplica a la grilla de headers, ver sección 8) — funciona bien pero no es pixel-perfect contra la captura de referencia; se podría afinar más si hace falta.
- Confirmar en la Challenger real el nuevo espaciado del riel colapsado y entre avatar/búsqueda (sección recién agregada) — verificado solo en el emulador por ahora.
- Build release firmada más reciente (incluye: fix de teclado/historial reapareciendo al volver a la fila 0, y fix de espaciado entre sub-filas de la grilla de 2 filas) ya copiada al pendrive — falta que el usuario la pruebe en la Challenger real y confirme.
- Tema de colores/tipografía global (revisar si hace falta algo más allá de lo ya tocado) — pendiente, baja prioridad.

## Investigación de rendimiento en navegación (2026-12-28)
El usuario reportó que navegar entre tarjetas "se siente a 20fps, tosco" en la Challenger real (sigue siendo funcional, solo molesto). Se armó por primera vez una conexión ADB inalámbrica a la Challenger (`adb connect 192.168.1.8:5555`, requiere activar "Depuración de red" en Opciones de desarrollador del TV y aceptar el diálogo de autorización en pantalla) para poder medir con `dumpsys gfxinfo` en vez de adivinar. Device real: caja genérica **KTC Challenger 4K** (modelo `43FCOL`).

**Primer hallazgo (descarta la hipótesis inicial):** se sospechaba que la sombra nativa (`elevation`) + el zoom de Leanback al seleccionar fueran el cuello de botella (GPU). Los números de `gfxinfo` durante navegación real mostraron lo contrario: percentil 90 de **GPU** en 18-21ms (bien, dentro de presupuesto), pero percentil 90 de **CPU/frame-time** en 48-69ms — el cuello de botella está en el hilo de UI, no en el renderizado de sombra. `Number Slow UI thread` confirmaba esto.

**Fix aplicado** (`ComplexImageCardView.java`, `VideoCardPresenter.java`): cada `setSelected()` (dispara en cada cambio de foco, muy seguido durante navegación rápida) hacía 5-6 `findViewById()` repetidos (título, contenido, canal, panel de info — buscados por separado desde dos métodos distintos) más la alocación de un `Drawable` nuevo sin cachear para el panel de info Aero Glass. Se cachearon todas esas referencias una sola vez por tarjeta (patrón ViewHolder correcto, ver campos nuevos en `ComplexImageCardView`: `mTitleTextView`, `mContentTextView`, `mChannelNameTextView`, `mChannelThumbnailView`) y se agregaron métodos (`setTitleTextColor`, `setContentTextColor`, `setInfoAreaBackgrounds`/getters) para que el presenter deje de tocar hijos del árbol de vistas directamente. El panel de info Aero Glass ahora reutiliza dos `Drawable` resueltos una sola vez en `onCreateViewHolder` en vez de uno nuevo por cada cambio de foco. También se aprovechó que el `ImageCardView` base de Leanback ya expone `setInfoAreaBackground()`/`setInfoAreaBackgroundColor()` (cachea `info_field` internamente) — antes se ignoraba y se volvía a buscar por `findViewById` igual.

**Metodología de medición:** la primera comparación con navegación manual del usuario (dos sesiones de 15-20s) no sirvió — los totales de frames no coincidían (3060 vs 1029), la sesión humana nunca es igual dos veces. Se armó en cambio un test A/B reproducible: mismo build revertido/restaurado dos veces, misma secuencia exacta de `adb shell input keyevent` (25x DPAD_RIGHT, DPAD_DOWN, 25x DPAD_LEFT, repetido con pausas de 0.15s) contra la build sin el fix y con el fix, reseteando `dumpsys gfxinfo` antes de cada corrida.

**Resultado del A/B:** mejora real pero modesta, no la solución completa.
- Antes: 1068 frames, mediana 31ms, p90 69ms, p95 89ms, p99 125ms.
- Con el fix: 1041 frames, mediana 27ms (~13% mejor), p90 73ms, p95 85ms, p99 150ms (p90/p99 empeoraron levemente, dentro de ruido de una sola corrida de ~1000 frames).
- Dato interesante del histograma: con el fix aparece por primera vez un grupo grande de frames en 5-8ms (inexistente antes) — el fix sí vuelve prácticamente gratis algunos frames que antes no lo eran. Pero las frames lentas (las que causan el "tosco" real, cola p90-p99) no bajaron — su costo dominante es otra cosa, todavía no identificada.

**Conclusión:** el fix queda aplicado (gratis, sin cambio visual, sin riesgo) pero **no resuelve el problema principal**. El próximo paso para encontrar la causa real de los frames lentos (p90+) sería un trace más fino (systrace/Perfetto, o `dumpsys gfxinfo <pkg> framestats` frame por frame) en vez de seguir adivinando por código — candidatos no descartados todavía: decode/subida de bitmaps de Glide durante el bind de tarjetas nuevas al scrollear (`Number Slow bitmap uploads` se mantuvo alto en ambas corridas), y el propio paso de medir/layout de Leanback al traer tarjetas nuevas a la pantalla.

### Trace más fino: desglose por etapa con `dumpsys gfxinfo <pkg> framestats`
En vez de systrace/Perfetto completo (necesita la UI de perfetto.dev, no disponible en este entorno CLI), se usó `framestats` — da el timestamp de cada etapa del pipeline por frame (medir/layout, encolar para el RenderThread, armar+emitir comandos de dibujo a la GPU, presentar) en columnas CSV (`---PROFILEDATA---`, parseado con un script Python ad-hoc). Esto sí permitió aislar dónde se va el tiempo:
- Medir/layout (hilo de UI): <1ms — nunca fue el problema grande, aunque el fix de `findViewById` lo redujo igual.
- **Esperando que el RenderThread se desocupe + RenderThread armando/emitiendo los comandos de dibujo a la GPU: ~35-45ms combinados, el ~65% del tiempo total del frame.** Este es el cuello de botella real: no es la GPU ejecutando lento (el contador simple de "GPU" de `gfxinfo` no lo capta), es el costo de armar y emitir esos comandos — sombras, recortes redondeados, degradés — para cada tarjeta visible.

### Experimento de sombra solo en foco (descartado, empeoró)
Hipótesis: si la sombra nativa (`elevation`) está puesta en TODAS las tarjetas visibles (3dp sin seleccionar, 16dp la seleccionada) y no solo la que tiene foco, eso multiplica el costo de esa etapa por la cantidad de tarjetas en pantalla (15-20). Se probó poner `elevation=0` en las no seleccionadas, dejando la sombra solo en la tarjeta con foco.

**Resultado: empeoró, de forma repetible (confirmado corriendo el mismo APK dos veces para medir el ruido normal entre corridas, que fue chico).** Comparando siempre con la misma secuencia exacta de `adb shell input keyevent` (25x derecha, abajo, 25x izquierda, repetido):
- Build con elevación constante en todas las tarjetas (solo el fix de `findViewById`/`Drawable`): p90 65ms, p95 69ms, p99 89ms.
- Build con sombra solo en foco (`elevation` 0↔16dp): p90 73ms, p95 85-89ms, p99 113-121ms — peor en las tres corridas, no solo una.

**Conclusión (revertido, no aplicado):** alternar una tarjeta entre sin sombra (0) y con sombra (>0) en cada cambio de foco aparentemente le cuesta más a Android que variar la magnitud entre dos valores que siempre tienen sombra (3dp↔16dp) — probablemente porque activar/desactivar el "modo sombra" de una `RenderNode` fuerza más trabajo de reconstrucción que solo cambiar cuánta sombra proyecta. Se quedó con el comportamiento original (sombra constante en todas, variando solo la magnitud).

### Estado actual y pendiente real
- El único cambio de rendimiento que quedó aplicado es el de `findViewById`/`Drawable` cacheados (sección anterior) — mejora real pero modesta (mediana de frame ~13% mejor), no resuelve el cuello de botella principal (RenderThread armando/emitiendo comandos de dibujo).
- **Sigue sin resolverse cuál es, dentro de esa etapa de RenderThread, el componente específico que más pesa** (¿el recorte redondeado + sombra combinados? ¿los degradés del panel Aero Glass? ¿la cantidad total de capas por tarjeta: miniatura + gloss + badge + panel info + progreso?). El siguiente paso para aislarlo sería ir sacando UNA capa visual a la vez (ej. probar solo sin el gloss, solo sin el degradé, solo sin el recorte redondeado) con el mismo método de A/B + framestats — no hecho todavía por tiempo.
- Revisar costo de Glide (decode + subida de bitmap) durante bind de tarjetas nuevas al scrollear filas — sospechoso no descartado, `Number Slow bitmap uploads` se mantuvo con valores similares en todas las corridas.
- La conexión ADB inalámbrica a la Challenger (`192.168.1.8:5555`) requiere volver a aceptar el diálogo de autorización en pantalla si se reinicia el TV o se revoca — no es permanente salvo que se marque "permitir siempre". Es muy útil tenerla: permite instalar sin pendrive y medir con `dumpsys gfxinfo`/`framestats` en vez de adivinar.
- Metodología que funcionó bien y vale la pena reusar: comparar builds con una secuencia EXACTA de `adb shell input keyevent` (no navegación manual, que nunca se repite igual) + reset de `dumpsys gfxinfo` antes de cada corrida + correr el mismo APK dos veces para conocer el piso de ruido antes de confiar en una diferencia.

### Experimento adicional: sacar sombra + recorte redondeado juntos (inconcluso, posible deriva térmica)
Se probó además sacar de un saque la sombra nativa (`elevation`) Y el recorte redondeado (`clipToOutline`) — "nuclear", para ver si entre los dos explican el grueso del costo de RenderThread. Resultado: p90 77ms, peor que el baseline (65ms), no mejor.

**Pero se notó algo que invalida sacar una conclusión limpia de esto:** los percentiles 90 de las corridas sucesivas, todas con la MISMA secuencia exacta de botones, fueron subiendo de forma monótona a lo largo de la sesión: 65ms → 73ms → 73ms → 77ms — independientemente de qué cambio de código se estaba probando en cada una. Esto huele a que la caja (hardware genérico barato) se fue calentando/acumulando carga después de muchos ciclos seguidos de instalar+lanzar+navegar, no a que el código fuera empeorando. **Las comparaciones de esta sección (sombra-solo-en-foco y sombra+recorte sacados) pueden estar parcialmente contaminadas por esta deriva** — la primera (sombra-solo-en-foco empeora) sí se confirmó con dos corridas consecutivas muy parecidas entre sí así que probablemente sea real, pero la segunda (sombra+recorte sacados) no se repitió y queda con menos confianza.

**Se revirtió el experimento nuclear** (vuelta al código con el fix de `findViewById` nada más, sombra y recorte como el original) y se reinstaló esa versión como la que quedó en la Challenger al cierre de esta sesión.

### Pendiente real (actualizado)
- **Repetir la medición en frío** (apagar/dejar enfriar la caja, o al menos esperar varios minutos sin uso) antes de confiar en cualquier comparación futura — la deriva térmica detectada hoy puede estar inflando los números de las últimas corridas de la sesión.
- Seguir el plan de ir sacando UNA capa visual a la vez (gloss, degradé del panel, badge) con el mismo método, pero en frío y con más de una corrida por variante para separar señal de ruido.
- Revisar costo de Glide (decode + subida de bitmap) durante bind de tarjetas nuevas al scrollear filas — sospechoso no descartado.
- La conexión ADB inalámbrica a la Challenger (`192.168.1.8:5555`) requiere volver a aceptar el diálogo de autorización en pantalla si se reinicia el TV o se revoca.
- **Se le planteó varias veces al usuario migrar a Rust/otra tecnología (idea de un tercero, comparando con Minecraft/Bedrock, o con el framework Freya) — explicado y descartado**: el costo medido hoy está en el RenderThread/Skia, parte nativa del propio Android, no en el lenguaje de la app. Reescribir sería meses de trabajo tirando toda la base ya resuelta (login, parsing InnerTube, reproductor, navegación D-pad) sin tocar la causa real. No retomar esta idea salvo que aparezca un argumento técnico concreto nuevo.

### Degradés aplanados a color sólido (aplicado, SIN confirmar por ruido térmico)
Razonamiento: un `<gradient>` en un `GradientDrawable` necesita un shader evaluado por píxel en cada dibujo; un `<solid>` es un relleno trivial. Se aplanaron dos de las cuatro superficies "vidrio" de Aero Glass (las otras dos se dejaron intactas a propósito, ver abajo):
- `aero_shelf_background.xml` (fondo de toda la fila, la superficie más grande dibujada) → `<solid android:color="@color/scheme_aero_background">`.
- `card_info_glass_default.xml` (panel de info de las tarjetas sin seleccionar, se dibuja en TODAS las tarjetas visibles) → `<solid android:color="@color/scheme_aero_glass_surface">`, manteniendo el borde (`<stroke>`).

**No tocados a propósito** (riesgo visual real, no solo "ruido"): `card_info_glass_selected.xml` (el degradé lleva el brillo cian que es la seña de identidad del foco — aplanarlo sin que el usuario lo vea primero sería arriesgado) y `aero_thumbnail_gloss.xml` (su gradiente se desvanece a transparente a propósito — aplanarlo dejaría un borde duro en vez de un brillo suave, cambio visual peor, no solo "menos bonito").

**Medido pero inconcluso:** se instaló y corrió la misma secuencia de `adb shell input keyevent` de siempre — p90 73ms, igual de rango que las últimas corridas ya afectadas por el calentamiento acumulado de la sesión (ver sección anterior), no comparable contra las primeras mediciones limpias del día (p90 65ms). **No se puede afirmar que este cambio ayudó o no** — quedó aplicado porque es de bajo riesgo (no cambia comportamiento, diferencia visual menor) y el razonamiento técnico es sólido, pero haría falta remedir con la caja fría para confirmarlo de verdad.
