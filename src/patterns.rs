use crate::{
    framebuffer::Framebuffer,
    game::Game,
};


fn place_pattern(
    game: &Game,
    framebuffer: &mut Framebuffer,
    start_x: usize,
    start_y: usize,
    pattern: &[(usize, usize)],
) {
    for &(offset_x, offset_y) in pattern {
        game.set_alive(
            framebuffer,
            start_x + offset_x,
            start_y + offset_y,
        );
    }
}

// ======================================================
// STILL LIFES
// ======================================================

pub fn block(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
        (0, 0), (1, 0),
        (0, 1), (1, 1),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn beehive(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0), (2, 0),
        (0, 1),                 (3, 1),
                (1, 2), (2, 2),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn loaf(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0), (2, 0),
        (0, 1),                 (3, 1),
                (1, 2),         (3, 2),
                        (2, 3),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn boat(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
        (0, 0), (1, 0),
        (0, 1),         (2, 1),
                (1, 2),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn tub(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0),
        (0, 1),         (2, 1),
                (1, 2),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

// ======================================================
// OSCILLATORS
// ======================================================

pub fn blinker(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
        (0, 0),
        (0, 1),
        (0, 2),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn toad(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0), (2, 0), (3, 0),
        (0, 1), (1, 1), (2, 1),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn beacon(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
        (0, 0), (1, 0),
        (0, 1), (1, 1),

                        (2, 2), (3, 2),
                        (2, 3), (3, 3),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn pulsar(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
        (2, 0), (3, 0), (4, 0),
        (8, 0), (9, 0), (10, 0),

        (0, 2), (5, 2), (7, 2), (12, 2),
        (0, 3), (5, 3), (7, 3), (12, 3),
        (0, 4), (5, 4), (7, 4), (12, 4),

        (2, 5), (3, 5), (4, 5),
        (8, 5), (9, 5), (10, 5),

        (2, 7), (3, 7), (4, 7),
        (8, 7), (9, 7), (10, 7),

        (0, 8), (5, 8), (7, 8), (12, 8),
        (0, 9), (5, 9), (7, 9), (12, 9),
        (0, 10), (5, 10), (7, 10), (12, 10),

        (2, 12), (3, 12), (4, 12),
        (8, 12), (9, 12), (10, 12),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

// ======================================================
// SPACESHIPS
// ======================================================

pub fn glider(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0),
                        (2, 1),
        (0, 2), (1, 2), (2, 2),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn lwss(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0), (2, 0), (3, 0), (4, 0),
        (0, 1),                         (4, 1),
                                        (4, 2),
        (0, 3),                 (3, 3),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn mwss(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0), (2, 0), (3, 0),
                (4, 0), (5, 0),

        (0, 1),                                 (5, 1),
                                                (5, 2),

        (0, 3),                         (4, 3),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

pub fn hwss(
    game: &Game,
    framebuffer: &mut Framebuffer,
    x: usize,
    y: usize,
) {
    let pattern = [
                (1, 0), (2, 0), (3, 0),
                (4, 0), (5, 0), (6, 0),

        (0, 1),                                         (6, 1),
                                                        (6, 2),

        (0, 3),                                 (5, 3),
    ];

    place_pattern(game, framebuffer, x, y, &pattern);
}

// ======================================================
// PATRÓN INICIAL: ECOSISTEMA ÁMBAR
// ======================================================

pub fn load_ecosystem(
    game: &Game,
    framebuffer: &mut Framebuffer,
) {
    /*
     * El framebuffer solamente se limpia al crear o reiniciar
     * el patrón inicial.
     */
    framebuffer.clear();

    let width = framebuffer.width();
    let height = framebuffer.height();

    // --------------------------------------------------
    // Parte superior: organismos estables
    // --------------------------------------------------

    block(game, framebuffer, 7, 7);
    beehive(game, framebuffer, 20, 9);
    loaf(game, framebuffer, 34, 6);

    boat(
        game,
        framebuffer,
        width.saturating_sub(32),
        8,
    );

    tub(
        game,
        framebuffer,
        width.saturating_sub(16),
        9,
    );

    // --------------------------------------------------
    // Parte central: osciladores
    // --------------------------------------------------

    blinker(game, framebuffer, 10, 31);
    toad(game, framebuffer, 25, 31);

    pulsar(
        game,
        framebuffer,
        width / 2 - 6,
        height / 2 - 6,
    );

    beacon(
        game,
        framebuffer,
        width.saturating_sub(26),
        30,
    );

    blinker(
        game,
        framebuffer,
        width.saturating_sub(10),
        32,
    );

    // --------------------------------------------------
    // Parte inferior: naves espaciales
    // --------------------------------------------------

    glider(
        game,
        framebuffer,
        8,
        height.saturating_sub(14),
    );

    lwss(
        game,
        framebuffer,
        27,
        height.saturating_sub(14),
    );

    mwss(
        game,
        framebuffer,
        51,
        height.saturating_sub(14),
    );

    hwss(
        game,
        framebuffer,
        75,
        height.saturating_sub(14),
    );
}