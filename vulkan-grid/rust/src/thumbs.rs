//! Cache de miniaturas: que capa de la textura tiene cada video y que hay que pedirle a Java.

use std::collections::{HashSet, VecDeque};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

pub const THUMB_W: u32 = 480;
pub const THUMB_H: u32 = 270;
pub const THUMB_BYTES: usize = (THUMB_W * THUMB_H * 4) as usize;
pub const LAYERS: usize = 48;

/// Lo unico compartido entre el hilo de render y el hilo que carga imagenes en Java.
pub struct Shared {
    pub wanted: Vec<i32>,
    pub pending: Option<HashSet<i32>>,
    pub ready: VecDeque<(i32, Vec<u8>)>,
    /// Cambia con cada superficie nueva: un hilo de la anterior no debe quedarse con pedidos de esta.
    generation: u32,
}

/// Avisa a los hilos de Java que hay algo para cargar.
pub static MISSING: Condvar = Condvar::new();

pub static SHARED: Mutex<Shared> = Mutex::new(Shared { wanted: Vec::new(), pending: None, ready: VecDeque::new(), generation: 0 });

pub struct Cache {
    ids: [i32; LAYERS],
    used: [u64; LAYERS],
    pub frame: u64,
}

impl Cache {
    pub fn new() -> Self {
        let mut s = SHARED.lock().unwrap();
        s.wanted.clear();
        s.ready.clear();
        s.pending = Some(HashSet::new());
        s.generation += 1;
        MISSING.notify_all();
        Cache { ids: [-1; LAYERS], used: [0; LAYERS], frame: 1 }
    }

    /// Capa donde esta la miniatura; marca que se uso en este cuadro.
    pub fn layer(&mut self, id: i32) -> Option<usize> {
        let i = self.ids.iter().position(|&x| x == id)?;
        self.used[i] = self.frame;
        Some(i)
    }

    /// Toma la siguiente imagen lista y le asigna la capa usada hace mas tiempo.
    pub fn next_upload(&mut self) -> Option<(usize, Vec<u8>)> {
        let mut s = SHARED.lock().unwrap();
        let (id, pixels) = s.ready.pop_front()?;
        if let Some(p) = s.pending.as_mut() {
            p.remove(&id);
        }
        let layer = (0..LAYERS).min_by_key(|&i| self.used[i])?;
        self.ids[layer] = id;
        self.used[layer] = self.frame;
        Some((layer, pixels))
    }
}

impl Shared {
    fn unrequested(&self) -> Option<i32> {
        let pending = self.pending.as_ref()?;
        self.wanted.iter().copied().find(|id| !pending.contains(id))
    }

    /// Lo llama la escena despues de actualizar `wanted`.
    pub fn notify(&self) {
        if self.unrequested().is_some() {
            MISSING.notify_all();
        }
    }
}

/// Para Java: el proximo video a cargar. Espera hasta medio segundo y devuelve -1 si no falta nada.
pub fn next_request() -> i32 {
    let mut s = SHARED.lock().unwrap();
    if s.unrequested().is_none() {
        let generation = s.generation;
        s = MISSING.wait_timeout(s, Duration::from_millis(500)).unwrap().0;
        if s.generation != generation {
            return -1;
        }
    }
    let Some(id) = s.unrequested() else { return -1 };
    if let Some(pending) = s.pending.as_mut() {
        pending.insert(id);
    }
    id
}
