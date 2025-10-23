use ggez::{event::EventHandler, graphics::{Canvas, Color}, input::keyboard::KeyInput, Context, GameError, GameResult};

use crate::{core::MainState, game_object::{DrawableGameObject, UpdatableGameObject}};

impl EventHandler for MainState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        ctx.gfx.set_window_title(&format!("Tetris | FPS: {}", ctx.time.fps().round()));
        self.piece.update(ctx);
        Ok(())
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, repeated: bool) -> Result<(), GameError> {
        self.piece.key_down_event(ctx, &input, repeated.clone());
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_frame(ctx, Color::BLACK);
        
        self.board.draw(&mut canvas, ctx, false);
        self.piece.draw(&mut canvas, ctx, false);
        
        canvas.finish(ctx)?;
        Ok(())
    }
}

