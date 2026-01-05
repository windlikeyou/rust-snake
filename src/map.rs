use hecs::World;
use rand::Rng;

use crate::{
    component::{Direction, Gameplay, Position},
    constant::{MAP_HEIGHT, MAP_WIDTH},
    entity,
};

pub fn level_count() -> usize {
    4
}

fn level_target_score(level: usize) -> u32 {
    5 + (level as u32) * 3
}

fn extra_walls(level: usize) -> Vec<(u8, u8)> {
    let mut walls = Vec::new();
    match level {
        0 => {}
        1 => {
            let x = MAP_WIDTH / 2;
            let gap_y0 = MAP_HEIGHT / 2 - 1;
            let gap_y1 = MAP_HEIGHT / 2;
            for y in 2..MAP_HEIGHT - 2 {
                if y == gap_y0 || y == gap_y1 {
                    continue;
                }
                walls.push((x, y));
            }
        }
        2 => {
            let y = MAP_HEIGHT / 2;
            for x in 3..MAP_WIDTH - 3 {
                if x == MAP_WIDTH / 2 {
                    continue;
                }
                walls.push((x, y));
            }
            let x = MAP_WIDTH / 2;
            for y in 3..MAP_HEIGHT - 3 {
                if y == MAP_HEIGHT / 2 {
                    continue;
                }
                walls.push((x, y));
            }
        }
        _ => {
            for x in 4..MAP_WIDTH - 4 {
                walls.push((x, 4));
                walls.push((x, MAP_HEIGHT - 5));
            }
            for y in 5..MAP_HEIGHT - 5 {
                walls.push((4, y));
                walls.push((MAP_WIDTH - 5, y));
            }
            for x in 6..MAP_WIDTH - 6 {
                if x % 2 == 0 {
                    walls.push((x, MAP_HEIGHT / 2));
                }
            }
        }
    }

    let start = (10, 10);
    walls.retain(|p| *p != start);
    walls
}

pub fn load_map(world: &mut World, level: usize) {
    for x in 0..MAP_WIDTH {
        for y in 0..MAP_HEIGHT {
            if x == 0 || x == MAP_WIDTH - 1 || y == 0 || y == MAP_HEIGHT - 1 {
                entity::create_wall(world, &Position { x, y, z: 0 });
            } else {
                entity::create_floor(world, &Position { x, y, z: 0 });
            }
        }
    }

    let extra = extra_walls(level);
    for (x, y) in extra.iter().copied() {
        entity::create_wall(world, &Position { x, y, z: 0 });
    }

    let mut occupied = std::collections::HashSet::new();
    for (x, y) in extra {
        occupied.insert((x, y));
    }
    occupied.insert((10, 10));

    let mut rng = rand::thread_rng();
    let mut x = rng.gen_range(1..MAP_WIDTH - 1);
    let mut y = rng.gen_range(1..MAP_HEIGHT - 1);
    while occupied.contains(&(x, y)) {
        x = rng.gen_range(1..MAP_WIDTH - 1);
        y = rng.gen_range(1..MAP_HEIGHT - 1);
    }
    entity::create_snake_head(world, &Position { x: 10, y: 10, z: 0 }, Direction::Right);
    entity::create_food(world, &Position { x, y, z: 0 });
}

pub fn initialize_level(world: &mut World, _ctx: &mut ggez::Context, level: usize) {
    // 初始化关卡资源（World 内的“单例实体”）：
    // - Time：存放每帧 delta
    // - Gameplay：存放分数、关卡、速度、蛇路径等全局状态
    // - EventQueue：跨系统通信（移动 -> 吃果）
    // - ImageCache：渲染缓存，避免每帧重复加载贴图
    entity::create_time(world);
    entity::create_gameplay(world);
    entity::create_event_queue(world);
    entity::create_image_cache(world);
    {
        let mut query = world.query::<&mut Gameplay>();
        if let Some(gameplay) = query.iter().next().map(|(_, g)| g) {
            gameplay.level = level;
            gameplay.target_score = level_target_score(level);
        }
    }
    load_map(world, level);
}
