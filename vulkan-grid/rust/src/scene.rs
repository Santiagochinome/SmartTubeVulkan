//! Construccion de la escena: todo termina siendo una lista de rectangulos.

use crate::data::{self, Focus, Item, Row, MENU};
use crate::thumbs::{Cache, SHARED};

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Quad {
    rect: [f32; 4],
    top: [f32; 4],
    bottom: [f32; 4],
    uv: [f32; 4],
    params: [f32; 4],
}

pub const MAX_QUADS: usize = 4096;
/// Un paso de animacion suave que termina exactamente en el destino: sin esto nunca se queda quieta
/// y no se podria dejar de redibujar.
fn approach(value: &mut f32, target: f32, k: f32, close: f32) {
    *value += (target - *value) * k;
    if (target - *value).abs() < close {
        *value = target;
    }
}

const CARD_W: f32 = 380.0;
const THUMB_H: f32 = 214.0;
const INFO_H: f32 = 104.0;
const GAP: f32 = 24.0;
const ROW_H: f32 = 420.0;
const LEFT: f32 = 240.0;
/// Sobre el video no hay barra lateral que esquivar.
const LEFT_OVERLAY: f32 = 96.0;
const RIGHT_MARGIN: f32 = 48.0;
const TOP: f32 = 170.0;
const TOP_OVERLAY: f32 = 690.0;
/// Al bajar de fila en el reproductor el panel sube para mostrar dos filas.
const TOP_OVERLAY_TWO: f32 = 270.0;

const ATLAS_COLS: u32 = 16;
const ATLAS_ROWS: u32 = 14;

/// Iconos del menu en pixeles de 11 x 11, en el mismo orden que MENU.
const ICONS: [[&str; 11]; 10] = [
    // Buscar
    [
        "...####....",
        "..#....#...",
        ".#......#..",
        ".#......#..",
        ".#......#..",
        ".#......#..",
        "..#....#...",
        "...#####...",
        ".......###.",
        "........###",
        ".........##",
    ],
    // Inicio
    [
        ".....#.....",
        "....###....",
        "...#####...",
        "..#######..",
        ".#########.",
        "###########",
        ".#########.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
        ".###...###.",
    ],
    // Música
    [
        "....#######",
        "....#######",
        "....#.....#",
        "....#.....#",
        "....#.....#",
        "....#.....#",
        "....#.....#",
        ".####..####",
        "#####.#####",
        "#####.#####",
        ".###...###.",
    ],
    // Juegos
    [
        "...........",
        "...........",
        "..#######..",
        ".#########.",
        "##.########",
        "#...###.#.#",
        "##.#####.##",
        "###########",
        "####...####",
        ".##.....##.",
        "...........",
    ],
    // Noticias
    [
        "#########..",
        "#.......#..",
        "#.#####.###",
        "#.......#.#",
        "#.###...#.#",
        "#.###...#.#",
        "#.......#.#",
        "#.#####.#.#",
        "#.......#.#",
        "#.......#.#",
        "###########",
    ],
    // Deportes
    [
        ".#########.",
        "###########",
        "#.#######.#",
        "#.#######.#",
        ".#########.",
        "..#######..",
        "....###....",
        ".....#.....",
        ".....#.....",
        "...#####...",
        "..#######..",
    ],
    // Suscripciones
    [
        "..#######..",
        "...........",
        ".#########.",
        "...........",
        "###########",
        "####.######",
        "####..#####",
        "####...####",
        "####..#####",
        "####.######",
        "###########",
    ],
    // Historial
    [
        "...#####...",
        "..#.....#..",
        ".#...#...#.",
        "#....#....#",
        "#....#....#",
        "#....####.#",
        "#.........#",
        "#.........#",
        ".#.......#.",
        "..#.....#..",
        "...#####...",
    ],
    // Cuenta
    [
        "....###....",
        "...#####...",
        "...#####...",
        "...#####...",
        "....###....",
        "...........",
        "...#####...",
        ".#########.",
        "###########",
        "###########",
        "###########",
    ],
    // Ajustes
    [
        ".....#.....",
        ".##.###.##.",
        ".#########.",
        "..#######..",
        ".###...###.",
        "####...####",
        ".###...###.",
        "..#######..",
        ".#########.",
        ".##.###.##.",
        ".....#.....",
    ],
];

/// Logo de YouTube en pixeles: '#' rojo, 'o' blanco.
const LOGO: [&str; 11] = [
    ".#############.",
    "###############",
    "#####o#########",
    "#####ooo#######",
    "#####ooooo#####",
    "#####ooooooo###",
    "#####ooooo#####",
    "#####ooo#######",
    "#####o#########",
    "###############",
    ".#############.",
];

fn rgb(hex: u32, a: f32) -> [f32; 4] {
    [
        ((hex >> 16) & 255) as f32 / 255.0,
        ((hex >> 8) & 255) as f32 / 255.0,
        (hex & 255) as f32 / 255.0,
        a,
    ]
}

pub struct Scene {
    pub quads: Vec<Quad>,
    scroll_x: Vec<f32>,
    scroll_y: f32,
    zoom: Vec<f32>,
    pub thumbs: Cache,
    missing: Vec<(i32, i32)>,
    base: i32,
    menu_open: f32,
    fresh: bool,
    top: f32,
    /// Titulo que se esta desplazando (el de la tarjeta enfocada) y hace cuanto.
    marquee_id: i32,
    marquee_time: f32,
    dt: f32,
}

impl Scene {
    pub fn new() -> Self {
        Scene {
            quads: Vec::with_capacity(MAX_QUADS),
            scroll_x: Vec::new(),
            scroll_y: 0.0,
            zoom: Vec::new(),
            thumbs: Cache::new(),
            missing: Vec::new(),
            base: -1,
            menu_open: 0.0,
            fresh: true,
            top: TOP_OVERLAY,
            marquee_id: -1,
            marquee_time: 0.0,
            dt: 0.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn shape(&mut self, x: f32, y: f32, w: f32, h: f32, top: [f32; 4], bottom: [f32; 4], radius: f32, border: f32, soft: f32) {
        if self.quads.len() < MAX_QUADS {
            self.quads.push(Quad { rect: [x, y, w, h], top, bottom, uv: [0.0; 4], params: [radius, border, soft, 0.0] });
        }
    }

    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, layer: usize) {
        if self.quads.len() < MAX_QUADS {
            self.quads.push(Quad {
                rect: [x, y, w, h],
                top: [1.0; 4],
                bottom: [1.0; 4],
                uv: [0.0, 0.0, 1.0, 1.0],
                params: [radius, layer as f32, 0.0, 2.0],
            });
        }
    }

    /// Como `text`, pero si no entra se desplaza en bucle, con una pausa al empezar cada vuelta.
    fn marquee(&mut self, x: f32, y: f32, size: f32, color: [f32; 4], max_w: f32, s: &str) {
        const PAUSE: f32 = 1.0;
        const SPEED: f32 = 90.0;
        let cw = size * 0.5;
        let len = s.chars().count();
        if len as f32 * cw <= max_w + 0.01 {
            return self.text(x, y, size, color, max_w, s);
        }
        let period = (len + 4) as f32 * cw;
        // tres vueltas y se queda quieto: si no, la pantalla nunca descansa
        const LOOPS: f32 = 3.0;
        let lap = PAUSE + period / SPEED;
        let t = if self.marquee_time < LOOPS * lap { self.marquee_time % lap } else { 0.0 };
        let offset = (t - PAUSE).max(0.0) * SPEED;
        // dos copias seguidas: la segunda entra mientras la primera sale
        for copy in 0..2 {
            for (i, c) in s.chars().enumerate() {
                let cx = x + copy as f32 * period + i as f32 * cw - offset;
                let (left, right) = (cx.max(x), (cx + cw).min(x + max_w));
                let c = c as u32;
                if right <= left || !(33..256).contains(&c) || self.quads.len() >= MAX_QUADS {
                    continue;
                }
                let g = c - 32;
                let u0 = (g % ATLAS_COLS) as f32 / ATLAS_COLS as f32;
                let v0 = (g / ATLAS_COLS) as f32 / ATLAS_ROWS as f32;
                let du = 1.0 / ATLAS_COLS as f32;
                self.quads.push(Quad {
                    rect: [left, y, right - left, size],
                    top: color,
                    bottom: color,
                    uv: [u0 + du * (left - cx) / cw, v0, u0 + du * (right - cx) / cw, v0 + 1.0 / ATLAS_ROWS as f32],
                    params: [0.0, 0.0, 0.0, 1.0],
                });
            }
        }
    }

    fn text(&mut self, x: f32, y: f32, size: f32, color: [f32; 4], max_w: f32, s: &str) {
        let (cw, ch) = (size * 0.5, size);
        // si no entra, se corta y termina en puntos suspensivos
        let fits = ((max_w / cw) + 0.01) as usize;
        let cut = s.chars().count() > fits;
        let keep = if cut { fits.saturating_sub(3) } else { fits };
        let dots = if cut { "..." } else { "" };
        for (i, c) in s.chars().take(keep).chain(dots.chars()).enumerate() {
            let cx = x + i as f32 * cw;
            if self.quads.len() >= MAX_QUADS {
                break;
            }
            let c = c as u32;
            if !(33..256).contains(&c) {
                continue;
            }
            let g = c - 32;
            let u0 = (g % ATLAS_COLS) as f32 / ATLAS_COLS as f32;
            let v0 = (g / ATLAS_COLS) as f32 / ATLAS_ROWS as f32;
            self.quads.push(Quad {
                rect: [cx, y, cw, ch],
                top: color,
                bottom: color,
                uv: [u0, v0, u0 + 1.0 / ATLAS_COLS as f32, v0 + 1.0 / ATLAS_ROWS as f32],
                params: [0.0, 0.0, 0.0, 1.0],
            });
        }
    }

    pub fn build(&mut self, dt: f32) {
        self.quads.clear();
        self.dt = dt;
        self.missing.clear();
        self.thumbs.frame += 1;
        let mut k = 1.0 - (-dt * 14.0).exp();
        let overlay = data::screen() == data::OVERLAY;

        let (rows, sel_row, cols, focus, menu, section, title, message, base) = {
            let s = data::active().lock().unwrap();
            let cols = s.cols.clone();
            (s.rows.clone(), s.row, cols, s.focus, s.menu, s.section, s.title.clone(), s.message.clone(), s.base)
        };
        let rows: &[Row] = rows.as_ref().map(|r| r.as_slice()).unwrap_or(&[]);
        if !overlay && data::active().lock().unwrap().search.open {
            self.search_screen();
            return;
        }
        if base != self.base {
            self.base = base;
            self.scroll_x.clear();
            self.scroll_y = 0.0;
            self.zoom.clear();
        }
        // al volver a mostrarse, aparece directo donde estaba, sin deslizarse desde el principio
        if self.fresh && !rows.is_empty() {
            self.fresh = false;
            k = 1.0;
        }
        let target_top = match (overlay, sel_row) {
            (false, _) => TOP,
            (true, 0) => TOP_OVERLAY,
            (true, _) => TOP_OVERLAY_TWO,
        };
        approach(&mut self.top, target_top, k, 0.5);
        let top = self.top;
        let left = if overlay { LEFT_OVERLAY } else { LEFT };
        if overlay {
            // sombreado para leer sobre el video: degradado arriba y parejo debajo
            let edge = top - 60.0;
            let (clear, dark) = (rgb(0x0B1220, 0.0), rgb(0x0B1220, 0.72));
            self.shape(0.0, edge - 200.0, 1920.0, 200.0, clear, dark, 0.0, 0.0, 0.0);
            self.shape(0.0, edge, 1920.0, 1080.0 - edge, dark, rgb(0x0B1220, 0.92), 0.0, 0.0, 0.0);
        }
        if rows.is_empty() {
            let y = if overlay { 850.0 } else { 500.0 };
            self.text(left, y, 56.0, rgb(0xFFFFFF, 0.8), 1600.0, &message);
        }
        // los ids de la seccion empiezan en base; al cargar mas llegan ids mayores
        let total = rows.iter().flat_map(|r| &r.items).map(|i| (i.id - base + 1) as usize).max().unwrap_or(0);
        self.scroll_x.resize(rows.len(), 0.0);
        self.zoom.resize(total.max(self.zoom.len()), 0.0);

        approach(&mut self.scroll_y, sel_row as f32 * ROW_H, k, 0.5);
        if let Some(&col) = cols.get(sel_row) {
            // en las grillas (suscripciones, historial) entran las cuatro columnas: no hay desplazamiento
            let grid = section == 6 || section == 7;
            // la fila solo se mueve si hay algo fuera de la pantalla, y para cuando asoma la ultima tarjeta
            let width = rows[sel_row].items.len() as f32 * (CARD_W + GAP) - GAP;
            let max_x = (width - (1920.0 - left - RIGHT_MARGIN)).max(0.0);
            let target_x = if grid { 0.0 } else { ((col as f32 - 1.0).max(0.0) * (CARD_W + GAP)).min(max_x) };
            approach(&mut self.scroll_x[sel_row], target_x, k, 0.5);
        }

        // la tarjeta enfocada se dibuja al final para que quede encima
        let mut focused = None;
        for (r, row) in rows.iter().enumerate() {
            let ry = top + r as f32 * ROW_H - self.scroll_y;
            // encima del video, las filas que quedan arriba de la enfocada se desvanecen al salir
            let alpha = if overlay && r < sel_row + 1 { ((ry - (top - ROW_H)) / ROW_H).clamp(0.0, 1.0) } else { 1.0 };
            let visible = alpha > 0.02 && ry > -ROW_H && ry < 1140.0;
            let first_quad = self.quads.len();
            if visible {
                self.text(left, ry - 66.0, 44.0, rgb(0xFFFFFF, 0.9), 1200.0, &row.name);
            }
            for (c, item) in row.items.iter().enumerate() {
                let id = item.id as usize;
                let sel = focus == Focus::Grid && r == sel_row && cols[r] == c;
                let z = id - base as usize;
                approach(&mut self.zoom[z], if sel { 1.0 } else { 0.0 }, k, 0.002);
                let x = left + c as f32 * (CARD_W + GAP) - self.scroll_x[r];
                if !visible || x > 1920.0 || x + CARD_W < 0.0 {
                    continue;
                }
                if sel {
                    focused = Some((x, ry, item, id, z));
                } else {
                    self.card(x, ry, item, id, self.zoom[z], false);
                }
            }
            if alpha < 1.0 {
                for q in &mut self.quads[first_quad..] {
                    q.top[3] *= alpha;
                    q.bottom[3] *= alpha;
                }
            }
        }
        match focused {
            Some((x, y, item, id, z)) => self.card(x, y, item, id, self.zoom[z], true),
            None => self.marquee_id = -1,
        }

        // precarga alrededor de lo visible, lo mas cercano al foco primero
        for (r, row) in rows.iter().enumerate() {
            if r + 1 < sel_row || r > sel_row + 2 {
                continue;
            }
            let col = cols[r];
            for c in col.saturating_sub(3)..(col + 6).min(row.items.len()) {
                let id = row.items[c].id;
                if self.thumbs.layer(id).is_none() {
                    let near = (r as i32 - sel_row as i32).abs() * 4 + (c as i32 - col as i32).abs();
                    self.missing.push((near, id));
                }
            }
        }
        self.missing.sort_unstable();
        {
            let mut shared = SHARED.lock().unwrap();
            shared.wanted.clear();
            shared.wanted.extend(self.missing.iter().map(|m| m.1));
            shared.notify();
        }

        if overlay {
            return;
        }
        self.shape(180.0, 0.0, 1740.0, 100.0, rgb(0x1C3A54, 1.0), rgb(0x142A40, 1.0), 0.0, 0.0, 0.0);
        let line = rgb(0xFFFFFF, 0.18);
        self.shape(180.0, 99.0, 1740.0, 2.0, line, line, 0.0, 0.0, 0.0);
        let pill = if focus == Focus::Search { 0.30 } else { 0.10 };
        self.shape(220.0, 24.0, 520.0, 68.0, rgb(0xFFFFFF, pill + 0.12), rgb(0xFFFFFF, pill * 0.4), 34.0, 0.0, 0.0);
        let edge = rgb(0xFFFFFF, 0.30);
        self.shape(220.0, 24.0, 520.0, 68.0, edge, edge, 34.0, 1.5, 0.0);
        if focus == Focus::Search {
            let cyan = rgb(0x38BDF8, 1.0);
            self.shape(217.0, 21.0, 526.0, 74.0, cyan, cyan, 37.0, 4.0, 0.0);
        }
        self.text(260.0, 38.0, 40.0, rgb(0xFFFFFF, 0.8), 400.0, "Buscar");
        if section == 1 {
            self.logo(1606.0, 36.0);
        } else {
            let width = title.chars().count().min(40) as f32 * 20.0;
            self.text(1860.0 - width, 38.0, 40.0, rgb(0x38BDF8, 1.0), 800.0, &title);
        }
        approach(&mut self.menu_open, if focus == Focus::Menu { 1.0 } else { 0.0 }, k, 0.002);
        self.side_menu(focus, menu, section);
    }

    /// Riel con iniciales; al abrirlo se ensancha y muestra los nombres encima de la grilla.
    fn side_menu(&mut self, focus: Focus, menu: usize, section: usize) {
        let open = self.menu_open;
        // atenuar la grilla cambiando su color: una capa translucida encima costaba cuadros
        if open > 0.01 {
            let light = 1.0 - 0.45 * open;
            for q in &mut self.quads {
                for i in 0..3 {
                    q.top[i] *= light;
                    q.bottom[i] *= light;
                }
            }
        }
        let width = 180.0 + 300.0 * open;
        self.shape(0.0, 0.0, width, 1080.0, rgb(0x1A3650, 1.0), rgb(0x0A111C, 1.0), 0.0, 0.0, 0.0);
        let line = rgb(0xFFFFFF, 0.18);
        self.shape(width - 2.0, 0.0, 2.0, 1080.0, line, line, 0.0, 0.0, 0.0);
        for (i, name) in MENU.iter().enumerate() {
            let y = 80.0 + i as f32 * 96.0;
            let selected = focus == Focus::Menu && i == menu;
            if selected {
                let cyan = rgb(0x38BDF8, 1.0);
                self.shape(40.0, y - 8.0, width - 80.0, 84.0, cyan, cyan, 42.0, 0.0, 0.0);
            }
            let icon = if i == section { rgb(0x38BDF8, 1.0) } else { rgb(0xFFFFFF, 0.18) };
            if !selected {
                self.shape(56.0, y, 68.0, 68.0, icon, icon, 34.0, 0.0, 0.0);
            }
            let ink = if selected || i == section { rgb(0x0A111C, 1.0) } else { rgb(0xFFFFFF, 0.95) };
            self.icon(68.0, y + 12.0, i, ink);
            if open > 0.5 {
                let color = if selected { rgb(0x0A111C, 1.0) } else { rgb(0xFFFFFF, open) };
                self.text(150.0, y + 14.0, 42.0, color, width - 170.0, name);
            }
        }
    }

    fn search_screen(&mut self) {
        const KEY: f32 = 86.0;
        const STEP: f32 = 96.0;
        const X: f32 = 240.0;
        const Y: f32 = 224.0;
        self.marquee_id = -1;
        self.marquee_time += self.dt;
        let state = data::active().lock().unwrap();
        let s = &state.search;
        let (white, dim, ink) = (rgb(0xFFFFFF, 1.0), rgb(0x94A3B8, 1.0), rgb(0x0A111C, 1.0));

        // campo de texto
        self.glass(X, 40.0, 1320.0, 112.0, 56.0);
        self.icon(X + 44.0, 74.0, 0, rgb(0x38BDF8, 1.0));
        if s.query.is_empty() {
            self.text(X + 130.0, 68.0, 56.0, rgb(0xFFFFFF, 0.45), 1100.0, "Buscar en YouTube");
        }
        // si no entra, se ve el final, que es lo que se esta escribiendo
        let len = s.query.chars().count();
        let shown: String = s.query.chars().skip(len.saturating_sub(40)).collect();
        self.text(X + 130.0, 68.0, 56.0, white, 1150.0, &shown);
        if self.marquee_time % 1.0 < 0.6 {
            let cyan = rgb(0x38BDF8, 1.0);
            self.shape(X + 132.0 + len.min(40) as f32 * 28.0, 72.0, 6.0, 48.0, cyan, cyan, 0.0, 0.0, 0.0);
        }
        self.logo(1606.0, 76.0);

        // teclado
        self.glass(X, Y - 24.0, 994.0, 5.0 * STEP + 38.0, 28.0);
        for (r, keys) in data::KEYS.iter().enumerate() {
            for (c, ch) in keys.chars().enumerate() {
                let (x, y) = (X + 22.0 + c as f32 * STEP, Y + r as f32 * STEP);
                let sel = !s.in_list && s.key_row == r && s.key_col == c;
                self.key_cap(x, y, KEY, KEY, sel);
                let mut buf = [0u8; 4];
                self.text(x + 31.0, y + 17.0, 52.0, if sel { ink } else { white }, 60.0, ch.encode_utf8(&mut buf));
            }
        }
        for (i, label) in data::ACTIONS.iter().enumerate() {
            let (x, y) = (X + 22.0 + i as f32 * STEP * 2.0, Y + data::KEYS.len() as f32 * STEP);
            let sel = !s.in_list && s.key_row == data::KEYS.len() && s.key_col / 2 == i;
            self.key_cap(x, y, KEY + STEP, KEY, sel);
            let width = label.len() as f32 * 17.0;
            self.text(x + (KEY + STEP - width) * 0.5, y + 26.0, 34.0, if sel { ink } else { white }, 180.0, label);
        }

        // recientes o sugerencias
        let lx = 1272.0;
        self.glass(lx, Y - 24.0, 588.0, 776.0, 28.0);
        let recent = s.list.first().map_or(true, |i| i.0);
        let heading = if recent { "Recientes" } else { "Sugerencias" };
        self.text(lx + 32.0, Y - 2.0, 44.0, rgb(0x38BDF8, 1.0), 500.0, heading);
        if s.list.is_empty() {
            self.text(lx + 32.0, Y + 90.0, 36.0, dim, 530.0, "Todavía no hay nada");
        }
        for (i, (is_recent, text)) in s.list.iter().take(8).enumerate() {
            let y = Y + 70.0 + i as f32 * 82.0;
            let sel = s.in_list && s.item == i;
            if sel {
                let cyan = rgb(0x38BDF8, 1.0);
                self.shape(lx + 14.0, y, 560.0, 74.0, cyan, cyan, 37.0, 0.0, 0.0);
            }
            self.icon(lx + 36.0, y + 15.0, if *is_recent { 7 } else { 0 }, if sel { ink } else { dim });
            self.text(lx + 100.0, y + 16.0, 42.0, if sel { ink } else { white }, 460.0, text);
        }
        self.text(X, 760.0, 34.0, dim, 900.0, "Atrás para volver");
        drop(state);
        self.menu_open = 0.0;
        self.side_menu(Focus::Grid, 0, 0);
    }

    /// Panel de vidrio: degradado y brillo en el canto de arriba.
    fn glass(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        self.shape(x, y, w, h, rgb(0x2B4560, 1.0), rgb(0x152236, 1.0), radius, 0.0, 0.0);
        let edge = rgb(0xFFFFFF, 0.30);
        self.shape(x + radius, y, w - radius * 2.0, 2.0, edge, edge, 0.0, 0.0, 0.0);
    }

    fn key_cap(&mut self, x: f32, y: f32, w: f32, h: f32, selected: bool) {
        let (top, bottom) = if selected {
            let glow = rgb(0x38BDF8, 0.6);
            self.shape(x, y, w, h, glow, glow, 18.0, 0.0, 16.0);
            (rgb(0x7DD3FC, 1.0), rgb(0x38BDF8, 1.0))
        } else {
            (rgb(0xFFFFFF, 0.17), rgb(0xFFFFFF, 0.05))
        };
        self.shape(x, y, w, h, top, bottom, 16.0, 0.0, 0.0);
    }

    fn logo(&mut self, x: f32, y: f32) {
        const PX: f32 = 4.0;
        for (row, line) in LOGO.iter().enumerate() {
            let bits = line.as_bytes();
            let mut c = 0;
            while c < bits.len() {
                let (start, kind) = (c, bits[c]);
                while c < bits.len() && bits[c] == kind {
                    c += 1;
                }
                if kind != b'.' {
                    let color = if kind == b'o' { rgb(0xFFFFFF, 1.0) } else { rgb(0xFF0033, 1.0) };
                    let (px, py) = (x + start as f32 * PX, y + row as f32 * PX);
                    self.shape(px, py, (c - start) as f32 * PX, PX, color, color, 0.0, 0.0, 0.0);
                }
            }
        }
        self.text(x + 72.0, y - 4.0, 52.0, rgb(0xFFFFFF, 1.0), 200.0, "YouTube");
    }

    /// Cada tramo horizontal encendido es un rectangulo.
    fn icon(&mut self, x: f32, y: f32, index: usize, color: [f32; 4]) {
        const PX: f32 = 4.0;
        for (row, line) in ICONS[index].iter().enumerate() {
            let bits = line.as_bytes();
            let mut c = 0;
            while c < bits.len() {
                let start = c;
                while c < bits.len() && bits[c] == b'#' {
                    c += 1;
                }
                if c > start {
                    let (px, py) = (x + start as f32 * PX, y + row as f32 * PX);
                    self.shape(px, py, (c - start) as f32 * PX, PX, color, color, 0.0, 0.0, 0.0);
                }
                c += 1;
            }
        }
    }

    fn card(&mut self, x: f32, y: f32, item: &Item, id: usize, zoom: f32, selected: bool) {
        let s = 1.0 + 0.10 * zoom;
        let w = CARD_W * s;
        let h = (THUMB_H + INFO_H) * s;
        let x = x - (w - CARD_W) * 0.5;
        let y = y - (h - THUMB_H - INFO_H) * 0.5;
        let th = THUMB_H * s;

        // sombra
        if selected {
            let shadow = rgb(0x000000, 0.6 * zoom);
            self.shape(x, y + 16.0, w, h, shadow, shadow, 24.0, 0.0, 24.0);
        }
        if selected {
            let glow = rgb(0x38BDF8, 0.55 * zoom);
            self.shape(x, y, w, h, glow, glow, 24.0, 0.0, 22.0);
        }
        // panel de vidrio: mas claro arriba, deja pasar algo del fondo
        let (top, bottom) = if selected {
            (rgb(0x3B6A8C, 0.96), rgb(0x1D3852, 0.96))
        } else {
            (rgb(0x3A4C66, 0.82), rgb(0x1B273B, 0.82))
        };
        self.shape(x, y, w, h, top, bottom, 20.0, 0.0, 0.0);
        let edge = rgb(0xFFFFFF, 0.30);
        self.shape(x + 18.0, y, w - 36.0, 2.0, edge, edge, 0.0, 0.0, 0.0);
        // miniatura (gris mientras carga) + brillo
        match self.thumbs.layer(id as i32) {
            Some(layer) => self.image(x + 2.0, y + 2.0, w - 4.0, th, 18.0, layer),
            None => {
                let empty = rgb(0x1A2233, 1.0);
                self.shape(x + 2.0, y + 2.0, w - 4.0, th, empty, empty, 18.0, 0.0, 0.0);
            }
        }
        self.shape(x + 2.0, y + 2.0, w - 4.0, 72.0 * s, rgb(0xFFFFFF, 0.32), rgb(0xFFFFFF, 0.0), 18.0, 0.0, 0.0);
        // esquinas de visor
        let mark = rgb(0xD7F3FF, 0.9);
        for (cx, dx) in [(x + 14.0, 0.0), (x + w - 40.0, 23.0)] {
            self.shape(cx, y + 14.0, 26.0, 3.0, mark, mark, 0.0, 0.0, 0.0);
            self.shape(cx + dx, y + 14.0, 3.0, 26.0, mark, mark, 0.0, 0.0, 0.0);
        }
        // duracion
        if !item.badge.is_empty() {
            let badge = rgb(0x0B1220, 0.68);
            let bw = item.badge.chars().count() as f32 * 15.0 + 18.0;
            self.shape(x + w - bw - 12.0, y + th - 44.0, bw, 34.0, badge, badge, 6.0, 0.0, 0.0);
            let rim = rgb(0xFFFFFF, 0.35);
            self.shape(x + w - bw - 12.0, y + th - 44.0, bw, 34.0, rim, rim, 6.0, 1.0, 0.0);
            self.text(x + w - bw - 3.0, y + th - 42.0, 30.0, rgb(0xFFFFFF, 1.0), bw, &item.badge);
        }
        // barra de ya visto
        if item.watched > 0.0 {
            let (bx, by, bw) = (x + 14.0, y + th - 7.0, w - 28.0);
            let (rest, done) = (rgb(0xFFFFFF, 0.35), rgb(0x38BDF8, 1.0));
            self.shape(bx, by, bw, 6.0, rest, rest, 3.0, 0.0, 0.0);
            self.shape(bx, by, (bw * item.watched.min(100.0) / 100.0).max(6.0), 6.0, done, done, 3.0, 0.0, 0.0);
        }
        // titulo y canal
        if selected {
            if self.marquee_id != id as i32 {
                self.marquee_id = id as i32;
                self.marquee_time = 0.0;
            }
            self.marquee_time += self.dt;
            self.marquee(x + 16.0, y + th + 14.0, 40.0 * s, rgb(0xFFFFFF, 1.0), w - 32.0, &item.title);
        } else {
            self.text(x + 16.0, y + th + 14.0, 40.0 * s, rgb(0xFFFFFF, 1.0), w - 32.0, &item.title);
        }
        self.text(x + 16.0, y + th + 58.0, 32.0 * s, rgb(0x94A3B8, 1.0), w - 32.0, &item.channel);
        // marco de foco
        if selected {
            let cyan = rgb(0x38BDF8, zoom);
            self.shape(x - 3.0, y - 3.0, w + 6.0, h + 6.0, cyan, cyan, 23.0, 4.0, 0.0);
        }
    }
}
