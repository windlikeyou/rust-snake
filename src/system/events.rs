use std::collections::{HashMap, HashSet};

use hecs::{Entity, World};
use rand::Rng;

use crate::{
    component::{
        EventQueue, Food, Gameplay, GameplayState, Immovable, Position, SnakeBody, SnakeHead,
    },
    constant::{MAP_HEIGHT, MAP_WIDTH},
    entity,
};

#[derive(Debug)]
pub struct PlayerEatenFood {
    pub food_entity: Entity,
}

#[derive(Debug)]
pub struct EntityMoved {
    pub entity: Entity,
}

#[derive(Debug)]
pub enum Event {
    PlayerHitObstacle,
    EntityMoved(EntityMoved),
    PlayerEatenFood(PlayerEatenFood),
}

pub fn run_process_events(world: &mut World, _ctx: &mut ggez::Context) {
    // 事件系统职责：
    // - 从 EventQueue 取出事件并逐个处理
    // - 当前仅用 EntityMoved 触发“蛇头是否吃到食物”的检测
    // - 吃到食物后：加分 -> （必要时）创建新蛇身 -> 重新刷出新的食物
    let events = {
        let mut query = world.query::<&mut EventQueue>();
        let events = query
            .iter()
            .next()
            .unwrap()
            .1
            .events
            .drain(..)
            .collect::<Vec<_>>();

        // 把队列里的事件整体取出，避免在处理过程中再次可变借用 EventQueue
        events
    };

    let food_by_position: HashMap<(u8, u8), Entity> = {
        let mut query = world.query::<(&Position, &Food)>();
        query
            .iter()
            .map(|(e, (p, _))| ((p.x, p.y), e))
            .collect::<HashMap<_, _>>()
    };

    // 统一的“吃到食物”处理逻辑：负责加分、增长蛇身以及重新随机刷果实
    let handle_eaten_food = |world: &mut World, food_entity: Entity| {
        // 先移除旧食物实体，避免同一帧里重复命中
        let _ = world.despawn(food_entity);

        let (new_index, tail_for_new_body, level_cleared) = {
            let mut query = world.query::<&mut Gameplay>();
            let gameplay = query.iter().next().unwrap().1;
            // 分数 +1，同时用 target_score 控制“过关”
            gameplay.score += 1;
            if gameplay.score >= gameplay.target_score {
                gameplay.state = GameplayState::GameWon;
            }

            // snake_path 长度需要与（头+身）一致，保证蛇身能立刻渲染出新节
            // desired_len = score + 1，其中 path[0] 为蛇头格子
            let desired_len = (gameplay.score as usize) + 1;
            if gameplay.snake_path.len() < desired_len {
                // gameplay 移动步长里可能刚 pop 过尾部，这里优先把那一格补回去
                if let Some(popped) = gameplay.last_popped_tail.take() {
                    gameplay.snake_path.push_back(popped);
                } else if let Some(tail) = gameplay.snake_path.back().copied() {
                    gameplay.snake_path.push_back(tail);
                }
            }
            while gameplay.snake_path.len() < desired_len {
                let tail = gameplay.snake_path.back().copied().unwrap_or((10, 10));
                gameplay.snake_path.push_back(tail);
            }
            while gameplay.snake_path.len() > desired_len {
                gameplay.snake_path.pop_back();
            }

            let tail = gameplay.snake_path.back().copied().unwrap_or((10, 10));

            (
                gameplay.score - 1,
                tail,
                gameplay.state == GameplayState::GameWon,
            )
        };

        if !level_cleared {
            // 立即创建新 SnakeBody 实体，避免“吃到果实时，蛇身下一步才长出来”的视觉延迟
            let existing_len = world.query::<&SnakeBody>().iter().count() as u32;
            if existing_len <= new_index {
                entity::create_snake_body(
                    world,
                    &Position {
                        x: tail_for_new_body.0,
                        y: tail_for_new_body.1,
                        z: 0,
                    },
                    new_index,
                );
            }
        }

        let mut occupied_positions: HashSet<(u8, u8)> = world
            .query::<(&Position, &Immovable)>()
            .iter()
            .map(|(_, (p, _))| (p.x, p.y))
            .collect();

        for (_, (p, _)) in world.query::<(&Position, &SnakeHead)>().iter() {
            occupied_positions.insert((p.x, p.y));
        }
        for (_, (p, _)) in world.query::<(&Position, &SnakeBody)>().iter() {
            occupied_positions.insert((p.x, p.y));
        }
        for (_, (p, _)) in world.query::<(&Position, &Food)>().iter() {
            occupied_positions.insert((p.x, p.y));
        }

        // 刷新食物位置：
        // - 先随机尝试有限次数，避免在多数情况下做全图遍历
        // - 随机找不到再 fallback 到全图扫描，保证一定能找到空格（如果还有空格的话）
        let mut rng = rand::thread_rng();
        let mut new_food_pos = None;
        for _ in 0..512 {
            let x = rng.gen_range(1..MAP_WIDTH - 1);
            let y = rng.gen_range(1..MAP_HEIGHT - 1);
            if !occupied_positions.contains(&(x, y)) {
                new_food_pos = Some((x, y));
                break;
            }
        }

        let new_food_pos = new_food_pos.or_else(|| {
            for x in 1..MAP_WIDTH - 1 {
                for y in 1..MAP_HEIGHT - 1 {
                    if !occupied_positions.contains(&(x, y)) {
                        return Some((x, y));
                    }
                }
            }
            None
        });

        if let Some((x, y)) = new_food_pos {
            entity::create_food(world, &Position { x, y, z: 0 });
        }
    };

    for event in events {
        match event {
            Event::PlayerHitObstacle => {
                let mut query = world.query::<&mut Gameplay>();
                let gameplay = query.iter().next().unwrap().1;
                gameplay.state = GameplayState::GameOver;
            }
            Event::EntityMoved(EntityMoved { entity }) => {
                if world.get::<&SnakeHead>(entity).is_err() {
                    continue;
                }
                let Ok(position) = world.get::<&Position>(entity) else {
                    continue;
                };
                let x = position.x;
                let y = position.y;
                drop(position);

                let Some(food_entity) = food_by_position.get(&(x, y)).copied() else {
                    continue;
                };
                handle_eaten_food(world, food_entity);
            }
            Event::PlayerEatenFood(PlayerEatenFood { food_entity }) => {
                handle_eaten_food(world, food_entity);
            }
        }
    }
}
