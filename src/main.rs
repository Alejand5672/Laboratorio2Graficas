mod framebuffer;
mod game;
mod patterns;

use framebuffer::Framebuffer;

use game::{
    Game,
    ALIVE_COLOR,
    DEAD_COLOR,
};

use raylib::ffi;
use raylib::prelude::*;

const GRID_WIDTH: usize = 100;
const GRID_HEIGHT: usize = 75;

const WINDOW_WIDTH: i32 = 800;
const WINDOW_HEIGHT: i32 = 600;

/*
 * Crea una imagen vacía compatible con raylib
 */
fn create_image(
    width: i32,
    height: i32,
    color: Color,
) -> Image {
    let raw_image = unsafe {
        ffi::GenImageColor(
            width,
            height,
            color.into(),
        )
    };

    unsafe {
        Image::from_raw(raw_image)
    }
}

fn main() {
    let (mut window, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Conway's Game of Life")
        .resizable()
        .build();

    /*
     * Cada frame representa una generación.
     */
    window.set_target_fps(10);

    let mut framebuffer =
        Framebuffer::new(GRID_WIDTH, GRID_HEIGHT);

    framebuffer.set_background_color(DEAD_COLOR);
    framebuffer.set_current_color(ALIVE_COLOR);
    framebuffer.clear();

    let game = Game::new(
        GRID_WIDTH,
        GRID_HEIGHT,
    );

    /*
     * Se carga el patrón una sola vez antes del ciclo.
     */
    patterns::load_ecosystem(
        &game,
        &mut framebuffer,
    );

    /*
     * La imagen y la textura representan el framebuffer
     */
    let mut paused = true;

    while !window.window_should_close() {
        /*
         * Espacio pausa o continúa la simulación.
         */
        if window.is_key_pressed(
            KeyboardKey::KEY_SPACE,
        ) {
            paused = !paused;
        }

        /*
         * R reinicia todos los organismos.
         */
        if window.is_key_pressed(
            KeyboardKey::KEY_R,
        ) {
            patterns::load_ecosystem(
                &game,
                &mut framebuffer,
            );

            paused = true;
        }

        /*
         * N permite avanzar una sola generación,
         * incluso cuando la simulación está pausada.
         */
        let advance_one_generation =
            window.is_key_pressed(
                KeyboardKey::KEY_N,
            );

        /*
         * Game::update() calcula la siguiente generación.
         * No limpia el framebuffer y actualiza las células
         * utilizando point().
         */
        if !paused || advance_one_generation {
            game.update(&mut framebuffer);
        }

        /*
         * Muestra el framebuffer en la ventana.
         */
        framebuffer.swap_buffers(
            &mut window,
            &thread,
            paused,
        );
    }
}