# Rust Snake（hecs + ggez）实现说明（图文版）

这是一个“格子蛇”项目：逻辑移动严格按格子推进，但画面上通过插值让蛇在两格之间平滑移动；吃果、增长、刷果用事件系统解耦；渲染端使用图片缓存避免重复加载资源，改善帧率。

## 快速运行与操作

### 运行

```bash
cargo run
```

### 操作

- 方向键：转向（禁止 180° 掉头）
- 数字键 1-4：速度档位（每格耗时）
- Enter：
  - Game Over：重开当前关卡
  - Level Clear：进入下一关
- Space：暂停时继续

## 资源与视觉元素（图片）

本项目使用的主要贴图（均在仓库内）：

| 类型 | 贴图 |
| --- | --- |
| 蛇头 | ![](resources/images/snake_head_up.png) ![](resources/images/snake_head_right.png) ![](resources/images/snake_head_down.png) ![](resources/images/snake_head_left.png) |
| 蛇身 | ![](resources/images/snake_body.png) |
| 食物 | ![](resources/images/food.png) |
| 墙体 | ![](resources/images/wall.png) |
| 地板 | ![](resources/images/floor.png) |

## 代码地图（从入口到核心系统）

- 入口与循环：
  - `src/main.rs`：启动 ggez
  - `src/game.rs`：`update()`/`draw()`，按顺序调度系统
- 数据与实体：
  - `src/component.rs`：组件与全局状态（Gameplay/Time/ImageCache 等）
  - `src/entity.rs`：创建蛇头/蛇身/食物/墙/地板/缓存实体
  - `src/map.rs`：关卡地图生成与初始化
- 系统：
  - `src/system/input.rs`：输入采样与速度档位
  - `src/system/gameplay.rs`：按步长移动、更新蛇路径、产生事件
  - `src/system/events.rs`：吃果、加分、增长、刷果
  - `src/system/rendering.rs`：图层绘制、插值、图片缓存

## 每一帧发生了什么（序列图）

```mermaid
sequenceDiagram
  participant G as ggez
  participant T as Time(delta)
  participant I as Input系统
  participant GP as Gameplay系统
  participant E as Events系统
  participant R as Rendering系统

  G->>T: Time.delta = ctx.time.delta()
  G->>I: 采样输入(方向/速度)
  I->>GP: 写入 pending_direction / move_interval
  G->>GP: 累计 move_accumulator，必要时推进一格
  GP->>E: 推送 EntityMoved 事件
  G->>E: 处理事件(吃果/增长/刷果)
  G->>R: 绘制(插值+批渲染+缓存)
```

拆分为多个系统的目的：

- Input：只写“意图”，不直接改位置，减少状态耦合
- Gameplay：只在步长到期时改“格子坐标”，并发出事件
- Events：只处理副作用（加分、增长、刷果、过关）
- Rendering：只读取状态画面（插值/图层/性能优化）

## 核心逻辑 1：固定步长移动（格子规则）+ 视觉插值（平滑）

### 1) 为什么要“按步长更新格子坐标”

蛇类玩法碰撞最好在格子层面判定：

- 不会出现“半格碰撞”导致的边界抖动
- 自身碰撞、墙体碰撞都可以用格子坐标集合快速判定

为此，Gameplay 维护两个时间变量（在 `Gameplay` 里）：

- `move_interval`：每移动一格需要的时间
- `move_accumulator`：累计时间，>= interval 时推进一格

### 2) 插值如何工作（从上一格过渡到下一格）

每个可移动实体（蛇头/蛇身）都持有：

- `Position`：当前格子坐标（目标格）
- `PreviousPosition`：上一格坐标（起点格）

渲染时计算：

```
move_progress = clamp(move_accumulator / move_interval, 0..1)
screen_pos = lerp(PreviousPosition, Position, move_progress)
```

图示（每一格内部的视觉过渡）：

```mermaid
flowchart LR
  A[PreviousPosition\n上一格] -->|move_progress 0..1 插值| B[Position\n下一格]
```

## 核心逻辑 2：转向的 pending_direction（降低延迟 + 避免飘动）

`SnakeHead` 有两个方向字段：

- `pending_direction`：输入期望方向（最新按键）
- `direction`：本次“移动步长”实际采用的方向

Input 系统做两件事：

1. 用 `is_key_pressed` 持续采样方向（帧率波动也不容易漏掉）
2. 只写入 `pending_direction`，并禁止 180° 掉头

Gameplay 系统在“即将推进下一格”时，统一执行：

```
direction = pending_direction
然后按 direction 计算 next_x/next_y
```

这保证了：

- 方向变化与格子坐标变化在同一时刻发生
- 渲染不会出现“方向贴图已变但位置还在旧方向插值”的飘动感

## 核心逻辑 3：蛇身跟随与转弯（snake_path）

### 1) snake_path 是什么

`snake_path: VecDeque<(u8,u8)>` 是蛇头走过的格子序列缓存，用来驱动蛇身位置。

约定：

- `snake_path[0]`：蛇头格子
- 第 i 节蛇身（`SnakeBody.index == i`）使用 `snake_path[i+1]`

### 2) 每次推进一格时 snake_path 如何更新

```mermaid
flowchart TB
  H0[push_front 新蛇头格] --> L[保持长度 desired_len = score + 1]
  L -->|太长| P[pop_back 去掉尾部多余格]
  L -->|太短| A[push_back 用尾格补齐]
```

### 3) snake_path 如何解决“转弯”

因为 snake_path 存的是“蛇头走过的格子轨迹”，蛇身只是在不同时间点取轨迹上的位置，所以：

- 蛇头拐弯时，轨迹出现折点
- 蛇身按索引取轨迹，自然在折点处逐节转向

（无需为每一节显式保存“转弯节点列表”。）

## 核心逻辑 4：吃果、增长、刷果（事件驱动）

### 1) 为什么用事件

Gameplay 只负责移动和碰撞；吃果涉及：

- 分数变化
- 蛇身实体数变化（立刻创建/删除）
- 食物实体的 despawn/respawn
- 过关状态切换

这些都是“副作用”，放在 Events 系统里更清晰。

### 2) 吃果处理流程（图示）

```mermaid
flowchart TD
  M[收到 EntityMoved(蛇头)] --> C{蛇头位置==食物位置?}
  C -- 否 --> End[忽略]
  C -- 是 --> D[despawn 食物]
  D --> S[score += 1]
  S --> Path[扩展 snake_path 到 score+1]
  Path --> Body[必要时立刻创建新 SnakeBody]
  Body --> Spawn[随机找空格生成新食物]
  Spawn --> End
```

刷果的“空格”定义：

- 不与墙/蛇头/蛇身/已有食物重叠
- 先随机尝试若干次，再 fallback 全图扫描，保证尽可能找到可用格子

## 核心逻辑 5：渲染、图层与性能（ImageCache）

### 1) 图层（避免覆盖闪烁）

所有实体都有 `Position.z`，渲染按 z 从小到大绘制：

```mermaid
flowchart TB
  Z5[z=5 地板] --> Z9[z=9 食物] --> Z10[z=10 蛇/墙]
```

因此蛇覆盖食物时，视觉顺序稳定，不会因绘制顺序不确定产生闪烁。

### 2) 批渲染（减少 draw call）

渲染时按两级分组：

1. 先按 z 分层
2. 同一层内再按 `image_path` 分组，用 `InstanceArray` 做实例化绘制

### 3) ImageCache（避免重复加载图片导致 FPS 下降）

如果每帧都 `Image::from_path`，会发生重复的资源读取/解码/上传，帧率会明显下降。

ImageCache 的做法：

- World 内创建一个 `ImageCache` 单例实体，维护 `HashMap<path, Image>`
- 每次绘制前：
  - 先查缓存命中则复用
  - miss 才加载并写入缓存

## 关卡与难度（墙体）

地图在 `map.rs` 生成：

- 外圈固定边界墙
- 不同关卡会额外添加内部墙体，提升难度
- 刷果会避开墙与蛇所在格

