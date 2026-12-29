# Analisis del proyecto (2026-12-29)

Alcance: el codigo propio (`vulkan-grid/`, `tv/vulkan/`) y los cambios hechos sobre SmartTube. SmartTube en si no
se audito. "Visto en el codigo" = comprobado leyendolo; el impacto no se midio salvo que se diga.

## 1. Guardar el trabajo (primero)
- El historial de git solo tiene commits de SmartTube: todo lo nuestro esta sin confirmar, y `tv/vulkan/`,
  `vulkan-grid/` y varios recursos ni siquiera estan seguidos.
- `MediaServiceCore` (submodulo) tiene 3 archivos modificados: se confirman aparte, dentro del submodulo.
- Hoy las "versiones anteriores" son copias sueltas (`antes-*`, `*.antes-aero`). Con git sobran.
- No subir: `vulkan-grid/rust/target/`, `jniLibs/libvkgrid.so` (se genera), `_show_kb.png`.

## 2. Errores latentes (corregidos el 2026-12-29 salvo lo indicado)
- Corregido: una fila cuya pagina siguiente fallaba no volvia a pedir mas.
- Corregido: cerrar los sugeridos quitaba la ultima vista de la ventana, no necesariamente la grilla.
- Corregido: si fallaba `acquire` o `present`, la pantalla quedaba congelada; ahora el dibujo se rearma.
- Corregido: el pedido adelantado no se cancelaba al salir, y las miniaturas de Glide no se liberaban.
- Pendiente: otros errores del dibujo (los que salen con `?`) no liberan la superficie, asi que el reintento no
  los recupera.
- Pendiente: sin Vulkan disponible no hay pantalla alternativa.
- Los archivos anteriores estan en `vulkan-grid/antes-errores/`.

## 3. Rendimiento (visto en el codigo, sin medir)
- **Dibuja 60 veces por segundo aunque nada cambie.** Mayor desperdicio: GPU, CPU y calor en reposo.
  Mejora: no presentar si la escena es igual (cuidando titulo movil y cursor).
- **Los 3 hilos de miniaturas preguntan cada 15 ms** aunque no falte nada. Mejora: que esperen un aviso.
- **`publish()` rearma y reenvia todo** (cada video, con consulta de "ya visto"), en el hilo principal y con cada
  letra del buscador. Crece con el largo de las listas. Mejora: enviar la busqueda aparte y solo lo que cambia.
- `mItems` solo crece durante la sesion (y es `CopyOnWriteArrayList`, que copia todo al agregar).
- Cada miniatura reserva unos 0,5 MB nuevos en Java y otros en Rust: reutilizar buffers.
- Volver del reproductor vuelve a crear todo Vulkan. Medir antes de tocar.

## 4. Para que crezca bien (estructura)
- `scene.rs` (~700 lineas) mezcla tarjetas, menu, busqueda, iconos y logo: separar en modulos.
- `VulkanHomeActivity` (~580 lineas) mezcla carga de datos, busqueda, adelanto y teclas: separar.
- Java y Rust repiten constantes a mano (orden del menu, codigos negativos de OK, tamano de miniatura, formato de
  texto con tabuladores). Un cambio en un lado rompe el otro sin aviso.
- No hay pruebas. La navegacion (`data.rs`) es logica pura y se puede probar en la PC.
- Cambios dentro de SmartTube, ExoPlayer (SABR) y MediaServiceCore: complican traer versiones nuevas. Conviene
  un commit por tema y marcar cada cambio.
- Restos de pruebas: interruptor `VKAPARTE`, registros `VKPLAY`, scripts de medicion sueltos.

## Caja
Memoria casi agotada (medido con un video puesto: intercambio 715 de 716 MB; la app usa ~220 MB). No es un error
del proyecto, pero conviene no sumar consumo.

## Orden propuesto
1. Commit de todo (punto 1).
2. Errores latentes (punto 2).
3. Reposo sin redibujar y miniaturas sin sondeo, midiendo antes y despues.
4. Separar archivos y agregar pruebas de navegacion.
5. `publish()` incremental.
