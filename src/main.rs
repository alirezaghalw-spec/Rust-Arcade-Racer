
use macroquad::prelude::*;

struct Car {
    lane: usize,
    z: f32,
    color: Color,
}

struct Coin {
    lane: usize,
    z: f32,
}

fn conf() -> Conf {
    Conf {
        window_title: "Arcade Racer".to_string(),
        window_width: 540,
        window_height: 960,
        high_dpi: true,
        ..Default::default()
    }
}

fn road_x(lane: f32, z: f32) -> f32 {
    let w = screen_width();
    let curve = (get_time() as f32 * 0.3).sin() * z * 22.0;
    w * 0.5 + curve + lane * w * (0.06 + z * 0.43)
}

fn road_y(z: f32) -> f32 {
    screen_height() * 0.36 + z * screen_height() * 0.59
}

fn draw_car(x: f32, y: f32, scale: f32, color: Color, player: bool) {
    let w = 55.0 * scale;
    let h = 90.0 * scale;
    let x = x - w / 2.0;

    draw_ellipse(
        x + w / 2.0,
        y + h * 0.85,
        w * 0.65,
        h * 0.13,
        0.0,
        Color::from_rgba(0, 0, 0, 120),
    );

    let black = Color::from_rgba(12, 14, 18, 255);

    draw_rectangle(x, y + h * 0.2, w * 0.17, h * 0.34, black);
    draw_rectangle(x + w * 0.83, y + h * 0.2, w * 0.17, h * 0.34, black);
    draw_rectangle(x, y + h * 0.67, w * 0.17, h * 0.25, black);
    draw_rectangle(x + w * 0.83, y + h * 0.67, w * 0.17, h * 0.25, black);

    draw_rectangle(x + w * 0.1, y + h * 0.08, w * 0.8, h * 0.82, color);

    draw_triangle(
        vec2(x + w * 0.2, y + h * 0.25),
        vec2(x + w * 0.8, y + h * 0.25),
        vec2(x + w * 0.68, y + h * 0.05),
        color,
    );

    draw_triangle(
        vec2(x + w * 0.2, y + h * 0.25),
        vec2(x + w * 0.68, y + h * 0.05),
        vec2(x + w * 0.32, y + h * 0.05),
        color,
    );

    let glass = Color::from_rgba(20, 45, 65, 255);

    draw_triangle(
        vec2(x + w * 0.22, y + h * 0.28),
        vec2(x + w * 0.78, y + h * 0.28),
        vec2(x + w * 0.68, y + h * 0.49),
        glass,
    );

    draw_triangle(
        vec2(x + w * 0.22, y + h * 0.28),
        vec2(x + w * 0.68, y + h * 0.49),
        vec2(x + w * 0.32, y + h * 0.49),
        glass,
    );

    let light = if player { RED } else { YELLOW };

    draw_rectangle(x + w * 0.12, y + h * 0.78, w * 0.2, h * 0.07, light);
    draw_rectangle(x + w * 0.68, y + h * 0.78, w * 0.2, h * 0.07, light);
}

fn draw_button(x: f32, y: f32, label: &str) {
    draw_rectangle(
        x,
        y,
        90.0,
        75.0,
        Color::from_rgba(10, 25, 45, 210),
    );
    draw_rectangle_lines(x, y, 90.0, 75.0, 2.0, SKYBLUE);
    draw_text(label, x + 24.0, y + 49.0, 35.0, WHITE);
}

#[macroquad::main(conf)]
async fn main() {
    let mut lane = 1usize;
    let mut speed = 0.45f32;
    let mut nitro = 1.0f32;
    let mut score = 0u32;
    let mut coins_count = 0u32;
    let mut game_over = false;

    let mut traffic: Vec<Car> = Vec::new();
    let mut coins: Vec<Coin> = Vec::new();

    let mut spawn = 0.0;
    let mut coin_spawn = 0.0;

    loop {
        let dt = get_frame_time().min(0.04);
        let w = screen_width();
        let h = screen_height();

        let left = Rect::new(15.0, h - 110.0, 90.0, 75.0);
        let right = Rect::new(115.0, h - 110.0, 90.0, 75.0);
        let boost = Rect::new(w - 110.0, h - 110.0, 95.0, 75.0);
        let restart = Rect::new(w * 0.5 - 100.0, h * 0.55, 200.0, 60.0);

        let (mx, my) = mouse_position();
        let mut tap = is_mouse_button_pressed(MouseButton::Left);
        let mut tx = mx;
        let mut ty = my;

        let touches = touches();
        if let Some(t) = touches.first() {
            tx = t.position.x;
            ty = t.position.y;
            tap = true;
        }

        if game_over {
            if is_key_pressed(KeyCode::Enter)
                || (tap && restart.contains(vec2(tx, ty)))
            {
                lane = 1;
                speed = 0.45;
                nitro = 1.0;
                score = 0;
                coins_count = 0;
                traffic.clear();
                coins.clear();
                spawn = 0.0;
                coin_spawn = 0.0;
                game_over = false;
            }
        } else {
            if is_key_pressed(KeyCode::Left)
                || is_key_pressed(KeyCode::A)
                || (tap && left.contains(vec2(tx, ty)))
            {
                lane = lane.saturating_sub(1);
            }

            if is_key_pressed(KeyCode::Right)
                || is_key_pressed(KeyCode::D)
                || (tap && right.contains(vec2(tx, ty)))
            {
                lane = (lane + 1).min(2);
            }

            let boosting = is_key_down(KeyCode::Space)
                || boost.contains(vec2(mx, my))
                    && is_mouse_button_down(MouseButton::Left)
                || touches.iter().any(|t| boost.contains(t.position));

            if boosting && nitro > 0.0 {
                speed = (speed + dt * 0.5).min(0.9);
                nitro = (nitro - dt * 0.25).max(0.0);
            } else {
                speed = (speed - dt * 0.1).max(0.45);
                nitro = (nitro + dt * 0.06).min(1.0);
            }

            score += (speed * dt * 100.0) as u32;

            spawn += dt;
            coin_spawn += dt;

            if spawn > 1.0 {
                spawn = 0.0;
                traffic.push(Car {
                    lane: rand::gen_range(0, 3),
                    z: 0.0,
                    color: [
                        RED,
                        BLUE,
                        YELLOW,
                        PURPLE,
                    ][rand::gen_range(0, 4)],
                });
            }

            if coin_spawn > 1.1 {
                coin_spawn = 0.0;
                coins.push(Coin {
                    lane: rand::gen_range(0, 3),
                    z: 0.0,
                });
            }

            for car in traffic.iter_mut() {
                car.z += dt * speed * 0.75;
                if car.lane == lane && car.z > 0.84 && car.z < 1.04 {
                    game_over = true;
                }
            }

            traffic.retain(|c| c.z < 1.15);

            for coin in coins.iter_mut() {
                coin.z += dt * speed * 0.8;

                if coin.lane == lane && coin.z > 0.84 && coin.z < 1.02 {
                    coin.z = 2.0;
                    coins_count += 1;
                    score += 100;
                }
            }

            coins.retain(|c| c.z < 1.2);
        }

        // Sky
        clear_background(Color::from_rgba(20, 39, 61, 255));

        let horizon = h * 0.36;

        draw_rectangle(
            0.0,
            horizon,
            w,
            h - horizon,
            Color::from_rgba(39, 68, 51, 255),
        );

        // Distant city
        for i in 0..12 {
            let bx = i as f32 * w / 12.0;
            let bh = 35.0 + ((i * 37) % 70) as f32;

            draw_rectangle(
                bx,
                horizon - bh,
                w / 14.0,
                bh,
                Color::from_rgba(27, 38, 51, 255),
            );
        }

        // Road
        let curve = (get_time() as f32 * 0.3).sin() * 28.0;

        draw_triangle(
            vec2(w * 0.5 + curve, horizon),
            vec2(w * 0.02 + curve, h),
            vec2(w * 0.98 + curve, h),
            Color::from_rgba(55, 58, 64, 255),
        );

        // Road edges
        for side in [-1.0, 1.0] {
            let x1 = w * 0.5 + curve + side * w * 0.055;
            let x2 = w * 0.5 + curve + side * w * 0.49;

            draw_line(x1, horizon, x2, h, 5.0, LIGHTGRAY);
        }

        // Lane markings
        for i in 0..18 {
            let z = ((i as f32 / 18.0) + get_time() as f32 * speed * 0.2) % 1.0;
            let y = road_y(z);
            let scale = 1.0 + z * 5.0;

            for x in [-0.145, 0.145] {
                let px = road_x(x, z);
                draw_rectangle(
                    px - scale,
                    y,
                    scale * 2.0,
                    8.0 * scale,
                    WHITE,
                );
            }
        }

        // Traffic
        for car in traffic.iter() {
            let x = road_x([-0.27, 0.0, 0.27][car.lane], car.z);
            let y = road_y(car.z);
            let scale = 0.2 + car.z * 0.8;

            draw_car(x, y - 40.0 * scale, scale, car.color, false);
        }

        // Coins
        for coin in coins.iter() {
            if coin.z <= 1.1 {
                let x = road_x([-0.27, 0.0, 0.27][coin.lane], coin.z);
                let y = road_y(coin.z);

                draw_circle(
                    x,
                    y,
                    5.0 + coin.z * 10.0,
                    GOLD,
                );
                draw_circle_lines(
                    x,
                    y,
                    5.0 + coin.z * 10.0,
                    2.0,
                    WHITE,
                );
            }
        }

        // Player
        let px = road_x([-0.27, 0.0, 0.27][lane], 0.94);
        draw_car(px, h * 0.73, 1.1, SKYBLUE, true);

        // HUD
        draw_rectangle(
            12.0,
            12.0,
            w - 24.0,
            90.0,
            Color::from_rgba(0, 0, 0, 145),
        );

        draw_text(
            &format!("SCORE: {}", score),
            25.0,
            45.0,
            27.0,
            WHITE,
        );

        draw_text(
            &format!("COINS: {}", coins_count),
            25.0,
            80.0,
            22.0,
            GOLD,
        );

        draw_text(
            &format!("{} KM/H", (speed * 260.0) as u32),
            w - 170.0,
            45.0,
            25.0,
            SKYBLUE,
        );

        draw_rectangle(w - 165.0, 65.0, 140.0, 12.0, DARKGRAY);
        draw_rectangle(w - 165.0, 65.0, 140.0 * nitro, 12.0, BLUE);

        // Touch buttons
        draw_button(15.0, h - 110.0, "<");
        draw_button(115.0, h - 110.0, ">");
        draw_button(w - 110.0, h - 110.0, "N");

        if game_over {
            draw_rectangle(
                0.0,
                0.0,
                w,
                h,
                Color::from_rgba(100, 0, 0, 130),
            );

            let title = "GAME OVER";
            let size = measure_text(title, None, 45, 1.0);

            draw_text(
                title,
                (w - size.width) / 2.0,
                h * 0.45,
                45.0,
                RED,
            );

            let text = format!("Score: {}", score);
            let d = measure_text(&text, None, 25, 1.0);

            draw_text(
                &text,
                (w - d.width) / 2.0,
                h * 0.50,
                25.0,
                WHITE,
            );

            draw_rectangle(
                restart.x,
                restart.y,
                restart.w,
                restart.h,
                BLUE,
            );

            draw_text(
                "PLAY AGAIN",
                restart.x + 25.0,
                restart.y + 39.0,
                27.0,
                WHITE,
            );
        }

        next_frame().await;
    }
}
