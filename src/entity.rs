use hecs::{Entity, World};

use crate::component::{
    Clearable, Direction, EventQueue, Food, Gameplay, ImageCache, Immovable, Moveable, Position,
    PreviousPosition, Renderable, SnakeBody, SnakeHead, Time, Wall,
};

pub fn create_snake_head(world: &mut World, position: &Position, direction: Direction) -> Entity {
    world.spawn((
        // z=10：蛇相关实体放在上层，避免被地板/食物遮挡
        Position { z: 10, ..*position },
        PreviousPosition {
            x: position.x,
            y: position.y,
        },
        Renderable {
            path: format!("/images/snake_head_{}.png", direction),
        },
        SnakeHead {
            direction,
            pending_direction: direction,
        },
        Moveable {},
    ))
}

pub fn create_snake_body(world: &mut World, position: &Position, index: u32) -> Entity {
    world.spawn((
        Position { z: 10, ..*position },
        PreviousPosition {
            x: position.x,
            y: position.y,
        },
        Renderable {
            path: "/images/snake_body.png".to_string(),
        },
        SnakeBody { index },
    ))
}

pub fn create_wall(world: &mut World, position: &Position) -> Entity {
    world.spawn((
        Position { z: 10, ..*position },
        Renderable {
            path: "/images/wall.png".to_string(),
        },
        Wall {},
        Immovable {},
    ))
}

pub fn create_food(world: &mut World, position: &Position) -> Entity {
    world.spawn((
        // z=9：食物位于蛇的下层；当蛇覆盖到食物时不会出现图层闪烁
        Position { z: 9, ..*position },
        Renderable {
            path: "/images/food.png".to_string(),
        },
        Food {},
        Clearable {},
    ))
}

pub fn create_floor(world: &mut World, position: &Position) -> Entity {
    world.spawn((
        // z=5：底层地板
        Position { z: 5, ..*position },
        Renderable {
            path: "/images/floor.png".to_string(),
        },
    ))
}

pub fn create_time(world: &mut World) -> Entity {
    world.spawn((Time::default(),))
}

pub fn create_gameplay(world: &mut World) -> Entity {
    world.spawn((Gameplay::default(),))
}
pub fn create_event_queue(world: &mut World) -> Entity {
    world.spawn((EventQueue::default(),))
}

pub fn create_image_cache(world: &mut World) -> Entity {
    // 全局图片缓存（避免每帧从磁盘反复加载图片）
    world.spawn((ImageCache::default(),))
}
