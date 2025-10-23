use ggez::{graphics::Canvas, input::keyboard::KeyInput, Context};

pub trait DrawableGameObject {
    fn draw(&mut self, canvas: &mut Canvas, ctx: &mut Context, debug: bool); 
}

pub trait UpdatableGameObject {
    fn update(&mut self, _: &mut Context);
    fn key_down_event(&mut self, _ctx: &mut Context, _: &KeyInput, _: bool) {}
}

