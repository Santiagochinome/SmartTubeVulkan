mod data;
mod renderer;
mod scene;
mod thumbs;

use std::ffi::{c_char, c_void, CString};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

// JNI a mano (solo se usa una funcion) para no depender de proc-macros ni de un enlazador de Windows.
type JniEnv = *mut *const *const c_void;
type JObject = *mut c_void;
type GetByteArrayRegion = unsafe extern "system" fn(JniEnv, JObject, i32, i32, *mut i8);
const GET_BYTE_ARRAY_REGION: usize = 200;

static THREAD: Mutex<Option<(i32, Arc<AtomicBool>, JoinHandle<()>)>> = Mutex::new(None);

#[link(name = "android")]
extern "C" {
    fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut c_void;
    fn ANativeWindow_release(window: *mut c_void);
}

#[link(name = "log")]
extern "C" {
    fn __android_log_write(prio: i32, tag: *const c_char, text: *const c_char) -> i32;
}

pub fn log(msg: &str) {
    let text = CString::new(msg).unwrap_or_default();
    unsafe { __android_log_write(4, c"VKGRID".as_ptr(), text.as_ptr()) };
}

fn stop_thread() {
    if let Some((_, stop, handle)) = THREAD.lock().unwrap().take() {
        stop.store(true, Ordering::Relaxed);
        let _ = handle.join();
    }
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeStart(
    env: JniEnv,
    _this: JObject,
    screen: i32,
    surface: JObject,
    array: JObject,
    width: i32,
    height: i32,
) {
    stop_thread();
    data::set_screen(screen as usize);
    let get: GetByteArrayRegion = std::mem::transmute(*(*env).add(GET_BYTE_ARRAY_REGION));
    let mut pixels = vec![0u8; (width * height) as usize];
    get(env, array, 0, width * height, pixels.as_mut_ptr().cast());
    let window = ANativeWindow_fromSurface(env.cast(), surface);
    if window.is_null() {
        return;
    }
    let atlas = renderer::Atlas { pixels, width: width as u32, height: height as u32 };
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let window = window as usize;
    let handle = std::thread::spawn(move || {
        let window = window as *mut c_void;
        // si el dibujo se corta (superficie desactualizada, error de la GPU) se arma de nuevo en
        // lugar de dejar la pantalla congelada; con varios fallos seguidos se desiste
        let mut failures = 0;
        while !flag.load(Ordering::Relaxed) && failures < 5 {
            let started = std::time::Instant::now();
            if let Err(e) = unsafe { renderer::run(window, &atlas, &flag, screen != 0) } {
                log(&format!("error: {e}"));
            }
            if flag.load(Ordering::Relaxed) {
                break;
            }
            failures = if started.elapsed().as_secs() > 10 { 1 } else { failures + 1 };
            log(&format!("el dibujo se corto, reintento {failures}"));
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        unsafe { ANativeWindow_release(window) };
    });
    *THREAD.lock().unwrap() = Some((screen, stop, handle));
}

#[no_mangle]
pub extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeStop(_env: JniEnv, _this: JObject, screen: i32) {
    // una pantalla que se cierra tarde no debe apagar a la que ya la reemplazo
    let running = THREAD.lock().unwrap().as_ref().map(|t| t.0);
    if running == Some(screen) {
        stop_thread();
    }
}

#[no_mangle]
pub extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeNextRequest(_env: JniEnv, _this: JObject) -> i32 {
    thumbs::next_request()
}

/// Pixeles RGBA de 480x270.
#[no_mangle]
pub unsafe extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeThumb(
    env: JniEnv,
    _this: JObject,
    id: i32,
    array: JObject,
) {
    let get: GetByteArrayRegion = std::mem::transmute(*(*env).add(GET_BYTE_ARRAY_REGION));
    let mut pixels = vec![0u8; thumbs::THUMB_BYTES];
    get(env, array, 0, thumbs::THUMB_BYTES as i32, pixels.as_mut_ptr().cast());
    thumbs::SHARED.lock().unwrap().ready.push_back((id, pixels));
}

#[no_mangle]
pub extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeKey(_env: JniEnv, _this: JObject, code: i32) -> u8 {
    data::key(code) as u8
}

#[no_mangle]
pub extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeOk(_env: JniEnv, _this: JObject) -> i32 {
    data::ok()
}

#[no_mangle]
pub extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeCursor(_env: JniEnv, _this: JObject) -> i32 {
    data::cursor()
}

#[no_mangle]
pub extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeBack(_env: JniEnv, _this: JObject) -> u8 {
    data::back() as u8
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_liskovsoft_smartyoutubetv2_tv_vulkan_VulkanNative_nativeData(env: JniEnv, _this: JObject, array: JObject, length: i32) {
    let get: GetByteArrayRegion = std::mem::transmute(*(*env).add(GET_BYTE_ARRAY_REGION));
    let mut bytes = vec![0u8; length as usize];
    get(env, array, 0, length, bytes.as_mut_ptr().cast());
    data::set(&String::from_utf8_lossy(&bytes));
}
