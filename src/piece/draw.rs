use ggez::{graphics::{Canvas, Color, DrawMode, DrawParam, Drawable, Mesh, Rect}, Context};
use crate::{game_object::DrawableGameObject, piece::Piece};

impl DrawableGameObject for Piece {
  fn draw(&mut self, canvas: &mut Canvas, ctx: &mut Context, debug: bool) {
    let dimension = self.tilesheet.dimensions(ctx); 

    for (y, current_line) in self.matrix.iter().enumerate() {
      for  (x, value) in current_line.iter().enumerate() {
        let piece_src = Rect::new(
            (f32::from(Self::get_tile_index(*value)) * self.tile_size) / dimension.w,
            0.,
            self.tile_size / dimension.w,
            self.tile_size / dimension.h
        );

        let piece_position = Rect::new(
          (self.position.x + f32::from(x  as u8)) * self.size,
          (self.position.y + f32::from(y  as u8)) * self.size,
          self.size / self.tile_size,
          self.size / self.tile_size,
        );
        if *value != 0 {
          canvas.draw(
            &self.tilesheet,
            DrawParam::new()

            .dest_rect(piece_position)
            .src(piece_src)
          );
        } else if debug {
            let mesh = Mesh::new_rectangle(
                ctx,
                DrawMode::stroke(1.),
                Rect::new(
                    piece_position.x,
                    piece_position.y,
                    self.size,
                    self.size
                ), 
                Color::BLUE
            ).unwrap();
            canvas.draw(&mesh, DrawParam::default());
        }
      }
    }
  }
}

