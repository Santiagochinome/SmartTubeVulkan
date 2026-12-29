//! Lo que manda Java (seccion, filas de videos) y donde esta el foco: grilla, buscador o menu.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

/// Mismo orden que las constantes de seccion en VulkanHomeActivity.
pub const MENU: [&str; 10] =
    ["Buscar", "Inicio", "Música", "Juegos", "Noticias", "Deportes", "Suscripciones", "Historial", "Cuenta", "Ajustes"];

pub struct Item {
    /// Indice global del video (es el id de su miniatura).
    pub id: i32,
    pub title: String,
    pub channel: String,
    pub badge: String,
    /// Porcentaje ya visto (0 a 100).
    pub watched: f32,
}

pub struct Row {
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Focus {
    Grid,
    Search,
    Menu,
}

/// Teclado de la pantalla de busqueda: cuatro filas de diez letras y una de acciones.
pub const KEYS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl\u{f1}", "zxcvbnm.-'"];
/// Cada accion ocupa el ancho de dos letras.
pub const ACTIONS: [&str; 5] = ["ESPACIO", "BORRAR", "LIMPIAR", "MICRO", "BUSCAR"];

#[derive(Default)]
pub struct Search {
    pub open: bool,
    pub query: String,
    /// (es_reciente, texto)
    pub list: Vec<(bool, String)>,
    pub key_row: usize,
    pub key_col: usize,
    pub in_list: bool,
    pub item: usize,
}

impl Search {
    const fn new() -> Self {
        Search { open: false, query: String::new(), list: Vec::new(), key_row: 1, key_col: 0, in_list: false, item: 0 }
    }

    fn key(&mut self, code: i32) {
        // en la fila de acciones se salta de a dos columnas
        let step = if self.key_row == KEYS.len() { 2 } else { 1 };
        match code {
            19 if self.in_list => self.item = self.item.saturating_sub(1),
            20 if self.in_list => self.item = (self.item + 1).min(self.list.len().saturating_sub(1)),
            21 if self.in_list => self.in_list = false,
            19 => self.key_row = self.key_row.saturating_sub(1),
            20 => self.key_row = (self.key_row + 1).min(KEYS.len()),
            21 => self.key_col = self.key_col.saturating_sub(step),
            22 if !self.in_list => {
                if self.key_col + step < 10 {
                    self.key_col += step;
                } else if !self.list.is_empty() {
                    self.in_list = true;
                    self.item = 0;
                }
            }
            _ => {}
        }
    }

    /// -(1000 + letra), -20..-24 para las acciones, -(100000 + indice) para la lista.
    fn ok(&self) -> i32 {
        if self.in_list {
            -(100_000 + self.item as i32)
        } else if self.key_row == KEYS.len() {
            -20 - (self.key_col / 2) as i32
        } else {
            KEYS[self.key_row].chars().nth(self.key_col).map_or(-1, |c| -(1000 + c as i32))
        }
    }
}

pub struct State {
    pub search: Search,
    pub rows: Option<Arc<Vec<Row>>>,
    pub row: usize,
    /// Columna recordada por fila.
    pub cols: Vec<usize>,
    pub focus: Focus,
    pub menu: usize,
    pub section: usize,
    pub title: String,
    pub message: String,
    /// Primer id de la seccion actual: cambia cuando se cambia de seccion.
    pub base: i32,
}

const EMPTY: State = State {
    search: Search::new(),
    rows: None,
    row: 0,
    cols: Vec::new(),
    focus: Focus::Grid,
    menu: 1,
    section: 1,
    title: String::new(),
    message: String::new(),
    base: -1,
};

/// Pantalla 0: inicio. Pantalla 1: sugeridos encima del video (sin menu ni buscador).
pub const HOME: usize = 0;
pub const OVERLAY: usize = 1;

static SCREENS: [Mutex<State>; 2] = [Mutex::new(EMPTY), Mutex::new(EMPTY)];
static ACTIVE: AtomicUsize = AtomicUsize::new(HOME);

pub fn set_screen(n: usize) {
    ACTIVE.store(n.min(OVERLAY), Ordering::Relaxed);
}

pub fn screen() -> usize {
    ACTIVE.load(Ordering::Relaxed)
}

pub fn active() -> &'static Mutex<State> {
    &SCREENS[screen()]
}

/// Texto en lineas separadas por tabuladores:
/// "W pantalla" (primera linea), "S seccion titulo", "B primer_id", "M mensaje", "R nombre_de_fila", "V id titulo canal duracion visto".
pub fn set(text: &str) {
    let mut rows: Vec<Row> = Vec::new();
    let (mut section, mut title, mut message, mut base) = (1, String::new(), String::new(), 0);
    let mut target = HOME;
    let mut query: Option<String> = None;
    let mut list: Vec<(bool, String)> = Vec::new();
    for line in text.lines() {
        let mut f = line.split('\t');
        let kind = f.next();
        let mut field = || f.next().unwrap_or("").to_string();
        match kind {
            Some("W") => target = field().parse().unwrap_or(HOME).min(OVERLAY),
            Some("S") => {
                section = field().parse().unwrap_or(1);
                title = field();
            }
            Some("B") => {
                base = field().parse().unwrap_or(0);
            }
            Some("M") => message = field(),
            Some("Q") => query = Some(field()),
            Some("K") => {
                let recent = field() == "1";
                list.push((recent, field()));
            }
            Some("R") => rows.push(Row { name: field(), items: Vec::new() }),
            Some("V") => {
                if let Some(row) = rows.last_mut() {
                    let id = field().parse().unwrap_or(base);
                    let (title, channel, badge) = (field(), field(), field());
                    let watched = field().parse().unwrap_or(0.0);
                    row.items.push(Item { id, title, channel, badge, watched });
                }
            }
            _ => {}
        }
    }
    let mut s = SCREENS[target].lock().unwrap();
    if s.base != base || s.section != section {
        s.base = base;
        s.row = 0;
        s.cols.clear();
        s.focus = Focus::Grid;
    }
    s.cols.resize(rows.len(), 0);
    s.row = s.row.min(rows.len().saturating_sub(1));
    (s.section, s.title, s.message) = (section, title, message);
    s.rows = Some(Arc::new(rows));
    let search = &mut s.search;
    match query {
        Some(query) => {
            if !search.open {
                (search.key_row, search.key_col, search.in_list, search.item) = (1, 0, false, 0);
            }
            search.open = true;
            search.query = query;
            search.list = list;
            search.in_list &= !search.list.is_empty();
            search.item = search.item.min(search.list.len().saturating_sub(1));
        }
        None => {
            if search.open {
                search.open = false;
                s.focus = Focus::Grid;
            }
        }
    }
}

/// Mueve el foco y avisa si de verdad cambio de lugar (para el sonido de navegacion).
pub fn key(code: i32) -> bool {
    let before = position();
    move_focus(code);
    position() != before
}

fn position() -> (u8, usize, usize, usize) {
    let s = active().lock().unwrap();
    if s.search.open {
        let k = &s.search;
        return (3 + k.in_list as u8, k.key_row, k.key_col, k.item);
    }
    let focus = match s.focus {
        Focus::Grid => 0,
        Focus::Menu => 1,
        Focus::Search => 2,
    };
    (focus, s.row, s.cols.get(s.row).copied().unwrap_or(0), s.menu)
}

/// Codigos de KeyEvent de Android: 19 arriba, 20 abajo, 21 izquierda, 22 derecha.
fn move_focus(code: i32) {
    let mut s = active().lock().unwrap();
    if s.search.open {
        return s.search.key(code);
    }
    let rows = s.rows.clone().unwrap_or_default();
    let r = s.row;
    if screen() == OVERLAY {
        match code {
            19 => s.row = r.saturating_sub(1),
            20 => s.row = (r + 1).min(rows.len().saturating_sub(1)),
            21 if r < rows.len() => s.cols[r] = s.cols[r].saturating_sub(1),
            22 if r < rows.len() => s.cols[r] = (s.cols[r] + 1).min(rows[r].items.len().saturating_sub(1)),
            _ => {}
        }
        return;
    }
    match (s.focus, code) {
        (Focus::Menu, 19) => s.menu = s.menu.saturating_sub(1),
        (Focus::Menu, 20) => s.menu = (s.menu + 1).min(MENU.len() - 1),
        (Focus::Menu, 22) => s.focus = Focus::Grid,
        (Focus::Search, 20) | (Focus::Search, 22) => s.focus = Focus::Grid,
        (Focus::Grid, 19) if r == 0 => s.focus = Focus::Search,
        (Focus::Grid, 19) => s.row = r - 1,
        (Focus::Grid, 20) => s.row = (r + 1).min(rows.len().saturating_sub(1)),
        (Focus::Grid, 21) if s.cols.get(r).map_or(true, |&c| c == 0) => open_menu(&mut s),
        (Focus::Search, 21) => open_menu(&mut s),
        (Focus::Grid, 21) => s.cols[r] -= 1,
        (Focus::Grid, 22) if r < rows.len() => s.cols[r] = (s.cols[r] + 1).min(rows[r].items.len().saturating_sub(1)),
        _ => {}
    }
}

fn open_menu(s: &mut State) {
    s.focus = Focus::Menu;
    s.menu = s.section;
}

/// Boton OK: id del video (0 o mas), -2 - opcion_de_menu, o -1 si no hay nada.
pub fn ok() -> i32 {
    let mut s = active().lock().unwrap();
    if s.search.open {
        return s.search.ok();
    }
    match s.focus {
        Focus::Menu => {
            s.focus = Focus::Grid;
            -2 - s.menu as i32
        }
        Focus::Search => -2,
        Focus::Grid => match &s.rows {
            Some(rows) if !rows.is_empty() => rows[s.row].items.get(s.cols[s.row]).map_or(-1, |i| i.id),
            _ => -1,
        },
    }
}

/// Fila y columna enfocadas (fila << 16 | columna), o -1 si el foco no esta en la grilla.
pub fn cursor() -> i32 {
    let s = active().lock().unwrap();
    match &s.rows {
        Some(rows) if !s.search.open && s.focus == Focus::Grid && !rows.is_empty() => ((s.row << 16) | s.cols[s.row]) as i32,
        _ => -1,
    }
}

/// Atras: cierra el menu o vuelve arriba. false = que lo resuelva Java.
pub fn back() -> bool {
    let mut s = active().lock().unwrap();
    if s.search.open {
        return false;
    }
    if s.focus != Focus::Grid {
        s.focus = Focus::Grid;
    } else if s.row > 0 {
        s.row = 0;
    } else {
        return false;
    }
    true
}
