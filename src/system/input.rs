use ggez::input::keyboard::KeyCode;
use hecs::World;

use crate::component::{Direction, Gameplay, GameplayState, SnakeHead};

pub fn run_input(world: &mut World, ctx: &mut ggez::Context) {
    {
        let mut query = world.query::<&mut Gameplay>();
        if let Some(gameplay) = query.iter().next().map(|(_, g)| g) {
            if gameplay.state != GameplayState::Playing {
                return;
            }
            // 速度控制设计：
            // - 游戏使用“按格子移动”的模型，蛇每次移动会从当前格跳到下一格
            // - 为了兼顾“格子规则”与“视觉平滑”，实际位置更新发生在移动步长（move_interval）到期时
            // - render 阶段用 move_accumulator/move_interval 做 0~1 插值，实现每一格内的平滑过渡
            // - 这里通过数字键 1-4 修改 move_interval，从而改变每一格的耗时
            // 数字键 1-4：调整“每移动一格”的间隔；间隔越小移动越快
            if ctx.keyboard.is_key_just_pressed(KeyCode::Key1) {
                gameplay.speed_level = 1;
                gameplay.move_interval = std::time::Duration::from_millis(250);
                gameplay.move_accumulator = std::time::Duration::ZERO;
            } else if ctx.keyboard.is_key_just_pressed(KeyCode::Key2) {
                gameplay.speed_level = 2;
                gameplay.move_interval = std::time::Duration::from_millis(200);
                gameplay.move_accumulator = std::time::Duration::ZERO;
            } else if ctx.keyboard.is_key_just_pressed(KeyCode::Key3) {
                gameplay.speed_level = 3;
                gameplay.move_interval = std::time::Duration::from_millis(150);
                gameplay.move_accumulator = std::time::Duration::ZERO;
            } else if ctx.keyboard.is_key_just_pressed(KeyCode::Key4) {
                gameplay.speed_level = 4;
                gameplay.move_interval = std::time::Duration::from_millis(100);
                gameplay.move_accumulator = std::time::Duration::ZERO;
            }
        }
    }

    for (_, snakehead) in world.query::<&mut SnakeHead>().iter() {
        // 输入采样设计：
        // - 使用 is_key_pressed：即使帧率波动或某一帧错过 “just_pressed”，仍然能持续采到方向输入
        // - 只把输入写入 pending_direction：避免输入阶段直接改动蛇头方向造成“方向已变但下一格还没走”的不一致
        // - 方向真正生效发生在 gameplay 的一次移动步长开始时（也就是蛇头即将走下一格之前）
        // 使用 is_key_pressed（而不是 just_pressed）来降低低 FPS 下漏采样导致的“转向延迟”
        let next = if ctx.keyboard.is_key_pressed(KeyCode::Up) {
            Some(Direction::Up)
        } else if ctx.keyboard.is_key_pressed(KeyCode::Down) {
            Some(Direction::Down)
        } else if ctx.keyboard.is_key_pressed(KeyCode::Left) {
            Some(Direction::Left)
        } else if ctx.keyboard.is_key_pressed(KeyCode::Right) {
            Some(Direction::Right)
        } else {
            None
        };

        let Some(next) = next else {
            continue;
        };
        // 禁止 180° 掉头，避免蛇头立即撞到自身
        if snakehead.direction.is_opposite(next) {
            continue;
        }
        // 输入阶段只写入 pending_direction，实际生效在移动步长里统一应用
        snakehead.pending_direction = next;
    }
}
