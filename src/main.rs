use std::path;

use ggez::{GameResult, conf, event};

use crate::game::SnakeGame;
mod component;
mod constant;
mod entity;
mod game;
mod map;
mod system;

fn main() -> GameResult {
    let context_builder = ggez::ContextBuilder::new("rust_snake", "snake")
        // 设置窗口标题
        .window_setup(conf::WindowSetup::default().title("Rust Snake"))
        // 设置窗口尺寸
        .window_mode(conf::WindowMode::default().dimensions(800.0, 600.0))
        // 添加资源路径（图片、音频等）
        .add_resource_path(path::PathBuf::from("./resources"));
    let (mut context, event_loop) = context_builder.build()?;
    let game = SnakeGame::new(&mut context)?;
    event::run(context, event_loop, game)
}
