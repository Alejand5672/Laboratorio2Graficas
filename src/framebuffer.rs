use raylib::prelude::*;

pub struct Framebuffer {
    width: usize,
    height: usize,
    pixels: Vec<Color>,
    background_color: Color,
    current_color: Color,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::BLACK; width * height],
            background_color: Color::BLACK,
            current_color: Color::WHITE,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn set_background_color(&mut self, color: Color) {
        self.background_color = color;
    }

    pub fn set_current_color(&mut self, color: Color) {
        self.current_color = color;
    }

    
    pub fn clear(&mut self) {
        self.pixels.fill(self.background_color);
    }


    pub fn point(&mut self, x: usize, y: usize) {
        if x >= self.width || y >= self.height {
            return;
        }

        let index = y * self.width + x;
        self.pixels[index] = self.current_color;
    }

    /*
     * Obtiene el color de una celda.
     */
    pub fn get_color(&self, x: usize, y: usize) -> Color {
        if x >= self.width || y >= self.height {
            return self.background_color;
        }

        let index = y * self.width + x;
        self.pixels[index]
    }

    /*
     * Convierte todos los píxeles del framebuffer a bytes RGBA.
     */
    pub fn swap_buffers(
        &self,
        window: &mut RaylibHandle,
        thread: &RaylibThread,
        paused: bool,
    ) {
        let screen_width =
            window.get_screen_width().max(1) as usize;

        let screen_height =
            window.get_screen_height().max(1) as usize;

        let top_margin = 60usize;

        let available_height =
            screen_height.saturating_sub(top_margin);

        let scale_x = screen_width / self.width;
        let scale_y = available_height / self.height;

        let cell_size =
            scale_x.min(scale_y).max(1);

        let board_width =
            self.width * cell_size;

        let board_height =
            self.height * cell_size;

        let offset_x =
            screen_width.saturating_sub(board_width) / 2;

        let offset_y =
            top_margin
                + available_height
                    .saturating_sub(board_height)
                    / 2;

        let mut drawing =
            window.begin_drawing(thread);

        drawing.clear_background(
            self.background_color,
        );

        for y in 0..self.height {
            for x in 0..self.width {
                let color =
                    self.get_color(x, y);

                drawing.draw_rectangle(
                    (offset_x + x * cell_size) as i32,
                    (offset_y + y * cell_size) as i32,
                    cell_size as i32,
                    cell_size as i32,
                    color,
                );
            }
        }

        let status = if paused {
            "PAUSADO"
        } else {
            "EJECUTANDO"
        };

        drawing.draw_text(
            status,
            10,
            10,
            20,
            Color::WHITE,
        );

        drawing.draw_text(
            "ESPACIO: pausa | N: siguiente | R: reiniciar",
            10,
            34,
            16,
            Color::WHITE,
        );
    }
}