use core::f32;
use ggez::{glam::Vec2, graphics::Image, Context};

mod draw;
mod utils;
mod events;

pub struct Piece {
    matrix: Vec<Vec<u8>>,
    position: Vec2,
    // Size of a tile inside the tilesheet
    tile_size: f32,
    // Size of the tile that appears on the screen
    size: f32,
    tilesheet: Image,
    time: f32,
    target_position: f32,
}

impl Piece {
    pub fn new(ctx: &mut Context, matrix: Vec<Vec<u8>>, position: Vec2, size: f32) -> Self {
        let tilesheet = Image::from_path(ctx, "/tilesheet.png").unwrap();
        Piece {
            target_position: position.y + 1.,
            time: 0.,
            matrix,
            position,
            tile_size: 16.,
            size,
            tilesheet,
        }
    }
}

impl Piece {
    pub fn apply_rotation(&mut self, offset: f32, rotation_center: Vec2) {
        let angle = f32::consts::PI / 2.;

        let cos = f32::cos(angle * offset).round();
        let sin = f32::sin(angle * offset).round();

        let mut matrix = self.get_empty_matrix();

        for (y, current_line) in self.matrix.clone().iter().enumerate() {
            for (x, value) in current_line.iter().enumerate() {
                if *value != 0 {
                    let origin = Vec2::new(x as f32, y as f32);

                    let x1 = cos * (origin.x - rotation_center.x) + (-sin) * (origin.y - rotation_center.y);
                    let y1 = sin * (origin.x - rotation_center.x) + cos * (origin.y - rotation_center.y);

                    matrix[(y1 + rotation_center.y) as usize][(x1 + rotation_center.x) as usize] = *value;
                }
            } 
        }

        self.matrix = matrix;
    } 
}
