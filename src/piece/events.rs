#![allow(unused)]
use ggez::{glam::Vec2, input::keyboard::KeyInput, winit::keyboard::{KeyCode, PhysicalKey}, Context};
use keyframe::{functions::{EaseIn, EaseInCubic, EaseOut, EaseOutQuad, Linear}, EasingFunction};
use crate::{game_object::UpdatableGameObject, piece::Piece};

impl UpdatableGameObject for Piece {
    fn update(&mut self, ctx: &mut Context) { 
       self.falling_with_animation(ctx, Linear, 3.); 
    }

    fn key_down_event(&mut self, _: &mut Context, key: &KeyInput, _: bool) {
        match key.event.physical_key {
            PhysicalKey::Code(code) => {
                match code {
                    KeyCode::Space => self.apply_rotation(1., Vec2::new(1., 1.)),
                    KeyCode::ArrowLeft => self.position.x -= 1.,
                    KeyCode::ArrowRight => self.position.x += 1.,
                    _ => {}
              }
            },
            _ => {}
        }        
    }
}

impl Piece {
    fn falling (&mut self, ctx: &mut Context) {
        if ctx.time.check_update_time(1) {
            self.position.y += 1.;
        }
    }

    fn falling_with_animation (
        &mut self,
        ctx: &mut Context,
        animation: impl EasingFunction,
        duration: f32
    ) {
        if self.time < 1. {
            let frames = duration * ctx.time.fps() as f32;
            
            self.time += (1. / frames);
            
            self.position.y = keyframe::ease(
                animation,
                self.target_position - 1.,
                self.target_position,
                self.time,
            );
        } else {
            self.time = 0.0;
            self.target_position = self.position.y + 1.;
        }
    }
}

