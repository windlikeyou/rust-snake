use ggez::{GameResult, event, input::keyboard::KeyCode};
use hecs::World;

use crate::{
    component::{Gameplay, GameplayState, Time},
    map::{initialize_level, level_count},
    system::{
        events::run_process_events, gameplay::run_gameplay, input::run_input,
        rendering::run_rendering,
    },
};

pub struct SnakeGame {
    world: World,
    /// 当前关卡索引
    pub current_level: usize,
}

impl SnakeGame {
    pub fn new(ctx: &mut ggez::Context) -> GameResult<SnakeGame> {
        let mut world = World::new();
        initialize_level(&mut world, ctx, 0);
        Ok(SnakeGame {
            world,
            current_level: 0,
        })
    }
}

impl event::EventHandler for SnakeGame {
    fn update(&mut self, ctx: &mut ggez::Context) -> Result<(), ggez::GameError> {
        {
            let mut query_time = self.world.query::<&mut Time>();
            if let Some(time) = query_time.iter().next().map(|(_, t)| t) {
                time.delta = ctx.time.delta();
            }
        }
        {
            run_input(&mut self.world, ctx);
        }
        {
            run_gameplay(&mut self.world, ctx);
        }
        {
            run_process_events(&mut self.world, ctx);
        }

        let mut action = None;

        {
            let mut query = self.world.query::<&mut Gameplay>();
            if let Some(gameplay) = query.iter().next().map(|(_, g)| g) {
                if gameplay.state == GameplayState::GameOver {
                    if ctx.keyboard.is_key_just_pressed(KeyCode::Return) {
                        action = Some(1);
                    }
                } else if gameplay.state == GameplayState::GameWon {
                    if ctx.keyboard.is_key_just_pressed(KeyCode::Return) {
                        action = Some(2);
                    }
                } else if gameplay.state == GameplayState::Paused {
                    if ctx.keyboard.is_key_just_pressed(KeyCode::Space) {
                        action = Some(3);
                    }
                }
            }
        }

        if let Some(action) = action {
            match action {
                1 => {
                    self.world.clear();
                    initialize_level(&mut self.world, ctx, self.current_level);
                }
                2 => {
                    let count = level_count();
                    self.current_level = (self.current_level + 1) % count;
                    self.world.clear();
                    initialize_level(&mut self.world, ctx, self.current_level);
                }
                3 => {
                    let mut query = self.world.query::<&mut Gameplay>();
                    if let Some(gameplay) = query.iter().next().map(|(_, g)| g) {
                        gameplay.state = GameplayState::Playing;
                    }
                }
                _ => {
                    panic!("Invalid action");
                }
            }
        }
        Ok(())
    }

    fn draw(&mut self, ctx: &mut ggez::Context) -> Result<(), ggez::GameError> {
        {
            run_rendering(&mut self.world, ctx);
        }
        Ok(())
    }
}
