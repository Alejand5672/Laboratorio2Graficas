use crate::framebuffer::Framebuffer;
use raylib::prelude::*;

/*
 * Colores del nuevo proyecto.
 */
pub const ALIVE_COLOR: Color =
    Color::new(255, 0, 0, 255);

pub const DEAD_COLOR: Color =
    Color::new(0, 0, 128, 255);

pub struct Game {
    width: usize,
    height: usize,
}

impl Game {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
        }
    }

    /*
     * Dibuja una célula viva utilizando point().
     */
    pub fn set_alive(
        &self,
        framebuffer: &mut Framebuffer,
        x: usize,
        y: usize,
    ) {
        framebuffer.set_current_color(ALIVE_COLOR);
        framebuffer.point(x, y);
    }

    /*
     * Dibuja una célula muerta utilizando point().
     */
    pub fn set_dead(
        &self,
        framebuffer: &mut Framebuffer,
        x: usize,
        y: usize,
    ) {
        framebuffer.set_current_color(DEAD_COLOR);
        framebuffer.point(x, y);
    }

    /*
     * Comprueba si una célula está viva.
     */
    pub fn is_alive(
        &self,
        framebuffer: &Framebuffer,
        x: usize,
        y: usize,
    ) -> bool {
        framebuffer.get_color(x, y) == ALIVE_COLOR
    }

    /*
     * Cuenta los ocho vecinos alrededor de una célula.
     */
    fn count_neighbors(
        &self,
        framebuffer: &Framebuffer,
        x: usize,
        y: usize,
    ) -> u8 {
        let mut neighbors = 0;

        for offset_y in -1_i32..=1 {
            for offset_x in -1_i32..=1 {
                if offset_x == 0 && offset_y == 0 {
                    continue;
                }

                let neighbor_x = x as i32 + offset_x;
                let neighbor_y = y as i32 + offset_y;

               
                if neighbor_x < 0
                    || neighbor_y < 0
                    || neighbor_x >= self.width as i32
                    || neighbor_y >= self.height as i32
                {
                    continue;
                }

                if self.is_alive(
                    framebuffer,
                    neighbor_x as usize,
                    neighbor_y as usize,
                ) {
                    neighbors += 1;
                }
            }
        }

        neighbors
    }

    /*
     * Calcula y dibuja la siguiente generación.
     */
    pub fn update(&self, framebuffer: &mut Framebuffer) {
      
        let mut next_generation =
            vec![false; self.width * self.height];

        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;

                let alive =
                    self.is_alive(framebuffer, x, y);

                let neighbors =
                    self.count_neighbors(framebuffer, x, y);

                next_generation[index] =
                    match (alive, neighbors) {
                        
                        (true, 2) | (true, 3) => true,

                        
                        (false, 3) => true,

                        
                        _ => false,
                    };
            }
        }

       
        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;

                if next_generation[index] {
                    self.set_alive(framebuffer, x, y);
                } else {
                    self.set_dead(framebuffer, x, y);
                }
            }
        }
    }
}