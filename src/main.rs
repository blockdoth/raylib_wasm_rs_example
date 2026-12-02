use raylib::prelude::*;

#[cfg(target_family = "wasm")]
use std::ffi::c_void;

struct State {
    rl: RaylibHandle,
    thread: RaylibThread,
}

fn draw_loop(state: &mut State) {
    const TEXT: &str = "It's working!";

    let width = state.rl.get_screen_width();
    let height = state.rl.get_screen_height();

    let twidth = state.rl.measure_text(TEXT, 20);
    let theight = 10;

    let mut draw = state.rl.begin_drawing(&state.thread);

    draw.clear_background(Color::DARKGRAY);
    draw.draw_text(
        TEXT,
        (width - twidth) / 2,
        (height - theight) / 2,
        20,
        Color::RAYWHITE,
    );
}

// Emscripten callbacks

#[cfg(target_family = "wasm")]
static mut STATE_PTR: *mut State = std::ptr::null_mut();

#[cfg(target_family = "wasm")]
unsafe extern "C" {
    fn emscripten_set_main_loop_arg(
        func: extern "C" fn(*mut c_void),
        arg: *mut c_void,
        fps: i32,
        simulate_infinite_loop: i32,
    );
}

#[cfg(target_family = "wasm")]
extern "C" fn wasm_draw_loop(arg: *mut c_void) {
    let state = unsafe { &mut *(arg as *mut State) };
    draw_loop(state);
}

#[cfg(target_family = "wasm")]
#[unsafe(no_mangle)]
pub extern "C" fn on_resize(width: i32, height: i32) {
    unsafe {
        if !STATE_PTR.is_null() {
            (*STATE_PTR).rl.set_window_size(width, height);
        }
    }
}

fn main() {
    let (rl, thread) = raylib::init()
        .size(640, 480)
        .title("Cross platform Raylib!")
        .resizable()
        .build();

    let mut state = State { rl, thread };

    state.rl.set_target_fps(30);

    #[cfg(target_family = "wasm")]
    unsafe {
        let state_ptr = Box::into_raw(Box::new(state));
        STATE_PTR = state_ptr;

        emscripten_set_main_loop_arg(wasm_draw_loop, state_ptr as *mut c_void, 0, 1);
    }

    #[cfg(not(target_family = "wasm"))]
    while !state.rl.window_should_close() {
        draw_loop(&mut state);
    }
}
