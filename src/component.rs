use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
    time::Duration,
};

use ggez::graphics::Image;

use crate::system::events::Event;

#[derive(Clone, Copy, Eq, PartialEq, Hash)]
pub struct Position {
    pub x: u8,
    pub y: u8,
    pub z: u8,
}

#[derive(Clone, Copy)]
pub struct PreviousPosition {
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    #[default]
    Right,
}

pub struct SnakeHead {
    pub direction: Direction,
    pub pending_direction: Direction,
}
pub struct SnakeBody {
    pub index: u32,
}
pub struct Food {}
pub struct Wall {}
pub struct Moveable {}
pub struct Immovable {}
pub struct Clearable {}
pub struct Renderable {
    pub path: String,
}

#[derive(Default)]
pub struct ImageCache {
    // key: 资源路径（如 "/images/food.png"），value: 已加载到 GPU 的图片对象
    pub images: HashMap<String, Image>,
}

#[derive(Default)]
pub struct Time {
    pub delta: Duration,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum GameplayState {
    #[default]
    Playing,
    Paused,
    GameOver,
    GameWon,
}

pub struct Gameplay {
    pub state: GameplayState,
    pub score: u32,
    pub level: usize,
    pub target_score: u32,
    pub speed_level: u8,
    pub move_interval: Duration,
    pub move_accumulator: Duration,
    pub snake_path: VecDeque<(u8, u8)>,
    pub last_popped_tail: Option<(u8, u8)>,
}

impl Default for Gameplay {
    fn default() -> Self {
        Self {
            state: GameplayState::Playing,
            score: 0,
            level: 0,
            target_score: 5,
            speed_level: 1,
            move_interval: Duration::from_millis(250),
            move_accumulator: Duration::from_millis(0),
            snake_path: VecDeque::new(),
            last_popped_tail: None,
        }
    }
}

#[derive(Default)]
pub struct EventQueue {
    pub events: Vec<Event>,
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Direction::Up => "up",
            Direction::Down => "down",
            Direction::Left => "left",
            Direction::Right => "right",
        })?;
        Ok(())
    }
}

impl Direction {
    pub fn is_opposite(self, other: Direction) -> bool {
        matches!(
            (self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}
