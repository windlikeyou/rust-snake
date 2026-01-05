use hecs::World;

use crate::{
    component::{
        Direction, EventQueue, Gameplay, GameplayState, Immovable, Position, PreviousPosition,
        SnakeBody, SnakeHead, Time,
    },
    constant::{MAP_HEIGHT, MAP_WIDTH},
    entity,
    system::events::{EntityMoved, Event},
};

pub fn run_gameplay(world: &mut World, _ctx: &mut ggez::Context) {
    // delta：上一帧到当前帧的真实耗时，用于累计出“何时走下一格”
    let delta = {
        let mut query_time = world.query::<&Time>();
        let Some(time) = query_time.iter().next().map(|(_, t)| t) else {
            return;
        };
        time.delta
    };

    // 统一设置 GameOver 状态，避免在多处重复借用 Gameplay
    let set_game_over = |world: &mut World| {
        let mut query_gameplay = world.query::<&mut Gameplay>();
        if let Some(gameplay) = query_gameplay.iter().next().map(|(_, g)| g) {
            gameplay.state = GameplayState::GameOver;
        }
    };

    let (snake_entity, head_position) = {
        let mut query_snake = world.query::<(&Position, &SnakeHead)>();
        let Some((snake_entity, (position, _))) = query_snake.iter().next() else {
            return;
        };
        (snake_entity, *position)
    };

    let score = {
        let mut query_gameplay = world.query::<&mut Gameplay>();
        let Some(gameplay) = query_gameplay.iter().next().map(|(_, g)| g) else {
            return;
        };

        if gameplay.state != GameplayState::Playing {
            return;
        }
        if gameplay.move_interval.is_zero() {
            return;
        }

        // 初始化蛇路径：蛇头当前格子作为 path[0]
        if gameplay.snake_path.is_empty() {
            gameplay
                .snake_path
                .push_front((head_position.x, head_position.y));
        }

        gameplay.last_popped_tail = None;
        // 固定“格子移动”步长：累计时间不足则本帧只渲染插值，不更新位置
        gameplay.move_accumulator = gameplay.move_accumulator.saturating_add(delta);
        if gameplay.move_accumulator < gameplay.move_interval {
            // 这里提前 return 的意义：
            // - 本帧没有发生“格子坐标”更新
            // - render 会用上一帧写入的 PreviousPosition + 当前 Position 做插值
            return;
        }
        gameplay.move_accumulator = gameplay
            .move_accumulator
            .checked_sub(gameplay.move_interval)
            .unwrap_or_else(|| std::time::Duration::from_millis(0));

        gameplay.score
    };

    // 将输入阶段记录的 pending_direction 应用到本次移动步长中，保证下一格立刻按最新方向走
    let head_direction = {
        let Ok(mut snake_head) = world.get::<&mut SnakeHead>(snake_entity) else {
            return;
        };
        // direction 表示“本次移动步长将要采用的方向”，pending_direction 表示“最新输入期望方向”
        // 在这里统一应用，保证：
        // - 方向变化与位置更新在同一个步长里发生
        // - 不会出现“方向贴图已变但位置还在原方向插值”的飘动感
        snake_head.direction = snake_head.pending_direction;
        snake_head.direction
    };

    let immov_positions = world
        .query::<(&Position, &Immovable)>()
        .iter()
        .map(|(_, (p, _))| (p.x, p.y))
        .collect::<std::collections::HashSet<_>>();

    let mut bodies: Vec<(u32, hecs::Entity)> = world
        .query::<&SnakeBody>()
        .iter()
        .map(|(e, body)| (body.index, e))
        .collect();
    bodies.sort_by_key(|(idx, _)| *idx);

    let bodies_len = bodies.len() as u32;
    if score > bodies_len {
        // 分数 > 蛇身节数：需要补齐蛇身实体数量
        // 新节初始位置放在当前尾部位置，后续会在 snake_path 驱动下自然跟随
        let tail_position = bodies
            .last()
            .and_then(|(_, e)| world.get::<&Position>(*e).ok().map(|p| *p))
            .unwrap_or(head_position);

        for index in bodies_len..score {
            entity::create_snake_body(world, &tail_position, index);
        }
    } else if score < bodies_len {
        for (idx, e) in bodies.iter() {
            if *idx >= score {
                let _ = world.despawn(*e);
            }
        }
    }

    let mut bodies: Vec<(u32, hecs::Entity)> = world
        .query::<&SnakeBody>()
        .iter()
        .map(|(e, body)| (body.index, e))
        .collect();
    bodies.sort_by_key(|(idx, _)| *idx);

    let mut occupied_positions = std::collections::HashSet::new();
    occupied_positions.insert((head_position.x, head_position.y));
    for (_, e) in bodies.iter() {
        if let Ok(position) = world.get::<&Position>(*e) {
            occupied_positions.insert((position.x, position.y));
        }
    }

    // 计算蛇头下一格坐标，同时做边界检测（超出边界则 GameOver）
    let next = match head_direction {
        Direction::Up => head_position
            .y
            .checked_sub(1)
            .filter(|y| *y >= 1)
            .map(|y| (head_position.x, y)),
        Direction::Down => head_position
            .y
            .checked_add(1)
            .filter(|y| *y < MAP_HEIGHT)
            .map(|y| (head_position.x, y)),
        Direction::Left => head_position
            .x
            .checked_sub(1)
            .filter(|x| *x >= 1)
            .map(|x| (x, head_position.y)),
        Direction::Right => head_position
            .x
            .checked_add(1)
            .filter(|x| *x < MAP_WIDTH)
            .map(|x| (x, head_position.y)),
    };

    let Some((next_x, next_y)) = next else {
        set_game_over(world);
        return;
    };

    if immov_positions.contains(&(next_x, next_y)) {
        set_game_over(world);
        return;
    }

    if occupied_positions.contains(&(next_x, next_y)) {
        set_game_over(world);
        return;
    }

    if let Ok(mut prev) = world.get::<&mut PreviousPosition>(snake_entity) {
        // 记录上一格位置用于渲染插值
        prev.x = head_position.x;
        prev.y = head_position.y;
    }
    if let Ok(mut snake_pos) = world.get::<&mut Position>(snake_entity) {
        // 更新蛇头“格子坐标”。注意：这一刻是瞬间跳格，平滑效果由 render 的插值负责
        snake_pos.x = next_x;
        snake_pos.y = next_y;
    }

    {
        let mut query_gameplay = world.query::<&mut Gameplay>();
        let Some(gameplay) = query_gameplay.iter().next().map(|(_, g)| g) else {
            return;
        };

        // path[0] 永远是蛇头格子；蛇身第 i 节对应 path[i+1]
        gameplay.snake_path.push_front((next_x, next_y));

        // snake_path 维护规则：
        // - desired_len = score + 1（头 + 身）
        // - 每次移动步长推进一次：push_front 新头坐标
        // - 通过 pop_back 保持长度，必要时用尾部坐标补齐长度
        // 这样蛇身更新只需要读取 snake_path 中对应索引的格子坐标。
        let desired_len = (gameplay.score as usize) + 1;
        while gameplay.snake_path.len() > desired_len {
            gameplay.last_popped_tail = gameplay.snake_path.pop_back();
        }
        while gameplay.snake_path.len() < desired_len {
            let tail = gameplay
                .snake_path
                .back()
                .copied()
                .unwrap_or((next_x, next_y));
            gameplay.snake_path.push_back(tail);
        }

        for (index, e) in bodies.iter() {
            let path_index = (*index as usize) + 1;
            let Some((x, y)) = gameplay.snake_path.get(path_index).copied() else {
                continue;
            };
            let current = world.get::<&Position>(*e).ok().map(|p| (p.x, p.y));
            if let (Some((cx, cy)), Ok(mut prev)) =
                (current, world.get::<&mut PreviousPosition>(*e))
            {
                // 记录上一格位置用于渲染插值
                prev.x = cx;
                prev.y = cy;
            }
            if let Ok(mut position) = world.get::<&mut Position>(*e) {
                // 更新蛇身“格子坐标”。渲染时用 PreviousPosition 插值，保证整体平滑
                position.x = x;
                position.y = y;
            }
        }
    }

    // 事件设计：
    // - gameplay 只负责移动与写入 EntityMoved
    // - events 系统在收到 EntityMoved 后检查蛇头是否与食物重叠并处理吃果/增长/重生
    let mut events = vec![Event::EntityMoved(EntityMoved {
        entity: snake_entity,
    })];

    let mut query_queue = world.query::<&mut EventQueue>();
    if let Some(event_queue) = query_queue.iter().next().map(|(_, q)| q) {
        event_queue.events.append(&mut events);
    }
}
