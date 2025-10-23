use ggez::graphics::{Color, DrawMode, DrawParam, Mesh, Rect};

use crate::game_object::DrawableGameObject;


pub struct Board {
    bounds: Rect,
}

impl Board {
    pub fn new (bounds: Rect) -> Self {
        Board { bounds }
    }    
}

impl DrawableGameObject for Board {
    fn draw(&mut self, canvas: &mut ggez::graphics::Canvas, ctx: &mut ggez::Context, _: bool) {
        let mesh = Mesh::new_rectangle(ctx, DrawMode::stroke(1.), self.bounds, Color::BLUE);
        canvas.draw(&mesh.unwrap(), DrawParam::default());
    }
}
