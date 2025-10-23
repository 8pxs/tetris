use ggez::{conf::{WindowMode, WindowSetup}, event, GameResult};
use crate::core::MainState;

mod piece;
mod game_object;
mod core;
mod board;

pub fn main() -> GameResult {
    let cb = ggez::ContextBuilder::new("tetris", "elsombrero")
        .add_resource_path("./assets")
        .window_mode(
            WindowMode::default()
            .resizable(false)
            .min_dimensions(512., 608.)
            .max_dimensions(512., 608.)
            .dimensions(512., 608.)
        )
        .window_setup(WindowSetup::default().title("Tetris"));

    let (mut ctx, event_loop) = cb.build()?;
    let state = MainState::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}

