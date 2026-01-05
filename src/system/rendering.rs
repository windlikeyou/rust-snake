use std::collections::HashMap;

use ggez::graphics::{Color, DrawParam, Image, InstanceArray, Text};
use glam::Vec2;
use hecs::{Entity, World};
use itertools::Itertools;

use crate::{
    component::{
        Gameplay, GameplayState, ImageCache, Position, PreviousPosition, Renderable, SnakeHead,
    },
    constant::TITLE_WIDTH,
    entity,
    map::level_count,
};

pub fn run_rendering(world: &mut World, ctx: &mut ggez::Context) {
    let mut canvas = ggez::graphics::Canvas::from_frame(ctx, Color::from([0.95, 0.95, 0.95, 1.0]));

    let (game_state, score, level, target_score, speed_level, move_interval, move_accumulator) = {
        let mut query = world.query::<&Gameplay>();
        if let Some(gameplay) = query.iter().next().map(|(_, g)| g) {
            (
                gameplay.state,
                gameplay.score,
                gameplay.level,
                gameplay.target_score,
                gameplay.speed_level,
                gameplay.move_interval,
                gameplay.move_accumulator,
            )
        } else {
            (
                GameplayState::Playing,
                0,
                0,
                0,
                1,
                std::time::Duration::from_millis(1000),
                std::time::Duration::from_millis(0),
            )
        }
    };

    let move_progress = if move_interval.is_zero() {
        0.0
    } else {
        // move_progress ∈ [0,1]：用于把上一格插值到下一格，表现“平滑移动”
        (move_accumulator.as_secs_f32() / move_interval.as_secs_f32()).clamp(0.0, 1.0)
    };

    // 图片缓存实体：
    // - 用于缓存 Image::from_path 的结果，避免每帧磁盘 IO + 解码导致 FPS 下降
    // - cache_entity 找不到时才创建（理论上 initialize_level 会创建一次）
    let cache_entity = {
        let mut query = world.query::<&ImageCache>();
        query.iter().next().map(|(e, _)| e)
    };
    let cache_entity = cache_entity.unwrap_or_else(|| entity::create_image_cache(world));

    let mut query = world.query::<(&Position, &Renderable)>();
    let mut rendering_data: Vec<(Entity, (&Position, &Renderable))> = query.iter().collect();
    let mut rendering_batches: HashMap<u8, HashMap<String, Vec<DrawParam>>> = HashMap::new();
    // 先按 z 排序，再按贴图路径 batch：减少 draw call，同时保证图层顺序稳定
    rendering_data.sort_by_key(|t| t.1.0.z);

    for (entity, (position, renderable)) in rendering_data {
        // 蛇头贴图根据方向动态切换；其它实体使用 Renderable.path
        // 注意：这里使用 snake_head.direction（已在移动步长里统一应用），避免“方向提前变而位置还在插值”的飘动感
        let image_path = if let Ok(snake_head) = world.get::<&SnakeHead>(entity) {
            format!("/images/snake_head_{}.png", snake_head.direction)
        } else {
            renderable.path.clone()
        };

        let (x, y) = if game_state == GameplayState::Playing {
            if let Ok(prev) = world.get::<&PreviousPosition>(entity) {
                // 使用 PreviousPosition 做插值，避免“格子移动”带来的跳变
                let from_x = prev.x as f32;
                let from_y = prev.y as f32;
                let to_x = position.x as f32;
                let to_y = position.y as f32;
                (
                    (from_x + (to_x - from_x) * move_progress) * TITLE_WIDTH,
                    (from_y + (to_y - from_y) * move_progress) * TITLE_WIDTH,
                )
            } else {
                (
                    position.x as f32 * TITLE_WIDTH,
                    position.y as f32 * TITLE_WIDTH,
                )
            }
        } else {
            (
                position.x as f32 * TITLE_WIDTH,
                position.y as f32 * TITLE_WIDTH,
            )
        };

        let z = position.z;
        let draw_param = DrawParam::new().dest(Vec2::new(x, y));

        // rendering_batches 结构：
        // - 第一层 key：z（图层）
        // - 第二层 key：image_path（同贴图批次渲染）
        // - value：DrawParam 列表（实例化绘制）
        rendering_batches
            .entry(z)
            .or_default()
            .entry(image_path)
            .or_default()
            .push(draw_param);
    }

    // 绘制流程：
    // 1) 按 z 从小到大绘制（地板 -> 食物 -> 蛇/墙）
    // 2) 同 z 内按贴图分组，使用 InstanceArray 做一次性批量绘制
    for (_z, group) in rendering_batches.iter().sorted_by(|a, b| a.0.cmp(b.0)) {
        for (image_path, draw_params) in group {
            // 图片缓存：避免每帧从磁盘重复加载图片，显著提升 FPS
            let image = match world.get::<&mut ImageCache>(cache_entity) {
                Ok(mut cache) => {
                    if let Some(image) = cache.images.get(image_path) {
                        image.clone()
                    } else {
                        let image = Image::from_path(ctx, image_path).unwrap();
                        cache.images.insert(image_path.clone(), image.clone());
                        image
                    }
                }
                Err(_) => Image::from_path(ctx, image_path).unwrap(),
            };
            let mut mesh_batch = InstanceArray::new(ctx, Some(image));

            for draw_param in draw_params.iter() {
                mesh_batch.push(*draw_param);
            }

            canvas.draw(&mesh_batch, DrawParam::new());
        }
    }

    let fps = ctx.time.fps();
    let frame_ms = ctx.time.delta().as_secs_f32() * 1000.0;
    let hud = format!(
        "FPS: {:.0}\nFrame(ms): {:.2}\nScore: {}/{}\nLevel: {}/{}\nSpeed: {}",
        fps,
        frame_ms,
        score,
        target_score,
        level + 1,
        level_count(),
        speed_level
    );
    let hud_text = Text::new(hud);
    canvas.draw(
        &hud_text,
        DrawParam::new()
            .dest(Vec2::new(8.0, 8.0))
            .color(Color::from([0.05, 0.05, 0.05, 1.0])),
    );

    let status_text = match game_state {
        GameplayState::GameOver => Some("Game Over - Press Enter"),
        GameplayState::GameWon => Some("Level Clear - Press Enter"),
        GameplayState::Paused => Some("Paused - Press Space"),
        GameplayState::Playing => None,
    };
    if let Some(status) = status_text {
        let text = Text::new(status);
        canvas.draw(
            &text,
            DrawParam::new()
                .dest(Vec2::new(8.0, 120.0))
                .color(Color::from([0.05, 0.05, 0.05, 1.0])),
        );
    }

    canvas.finish(ctx).expect("expected to present");
}
