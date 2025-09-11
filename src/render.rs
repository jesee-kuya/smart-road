use crate::config::{Direction, Route, TrafficLight, TrafficLightState, Vehicle};
use crate::constants::*;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::Window;
use std::collections::HashMap;

pub fn render(
    canvas: &mut Canvas<Window>,
    vehicles: &[Vehicle],
    traffic_lights: &[TrafficLight],
    vehicle_textures: &HashMap<(Direction, Route), Texture>,
    traffic_light_textures: &HashMap<TrafficLightState, Texture>,
) -> Result<(), String> {
    canvas.set_draw_color(Color::RGB(50, 50, 50));
    canvas.clear();

    // Draw roads
    canvas.set_draw_color(Color::RGB(0, 0, 0));
    canvas.fill_rect(Rect::new(
        0,
        (WINDOW_HEIGHT as i32 / 2) - (ROAD_WIDTH as i32 / 2),
        WINDOW_WIDTH,
        ROAD_WIDTH,
    ))?;
    canvas.fill_rect(Rect::new(
        (WINDOW_WIDTH as i32 / 2) - (ROAD_WIDTH as i32 / 2),
        0,
        ROAD_WIDTH,
        WINDOW_HEIGHT,
    ))?;

    // Draw road markings
    canvas.set_draw_color(Color::RGB(255, 255, 255));
    let horizontal_center = WINDOW_HEIGHT as i32 / 2;
    for x in (0..WINDOW_WIDTH as i32).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    // =============road-lines-b4-intersections===============

    // left
    canvas.fill_rect(Rect::new(
        WINDOW_WIDTH as i32 / 2 - 105,
        WINDOW_HEIGHT as i32 / 2 - 105,
        3,
        105,
    ))?;
    // bottom-line
    canvas.fill_rect(Rect::new(
        WINDOW_WIDTH as i32 / 2 - 105,
        WINDOW_HEIGHT as i32 / 2 + 105,
        105,
        3,
    ))?;
    // top-line
    canvas.fill_rect(Rect::new(
        WINDOW_WIDTH as i32 / 2,
        WINDOW_HEIGHT as i32 / 2 - 105,
        105,
        3,
    ))?;
    // right-line
    canvas.fill_rect(Rect::new(
        WINDOW_WIDTH as i32 / 2 + 105,
        WINDOW_HEIGHT as i32 / 2,
        3,
        105,
    ))?;
    // ==============================================

    //left side horizontal
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 + 35;
    for x in (0..WINDOW_WIDTH as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 + 70;
    for x in (0..WINDOW_WIDTH as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 - 35;
    for x in (0..WINDOW_WIDTH as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 - 70;
    for x in (0..WINDOW_WIDTH as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }

    // right-side horizontal
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 + 35;
    for x in (WINDOW_WIDTH as i32 / 2 + 105..WINDOW_WIDTH as i32).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 + 70;
    for x in (WINDOW_WIDTH as i32 / 2 + 105..WINDOW_WIDTH as i32).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 - 35;
    for x in (WINDOW_WIDTH as i32 / 2 + 105..WINDOW_WIDTH as i32).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }
    let horizontal_center = WINDOW_HEIGHT as i32 / 2 - 70;
    for x in (WINDOW_WIDTH as i32 / 2 + 105..WINDOW_WIDTH as i32).step_by(30) {
        canvas.fill_rect(Rect::new(x, horizontal_center, 15, 2))?;
    }

    // vertical road drawings
    let vertical_center = WINDOW_WIDTH as i32 / 2;
    for y in (0..WINDOW_HEIGHT as i32).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }

    //top side vertical road
    let vertical_center = WINDOW_WIDTH as i32 / 2 + 35;
    for y in (0..WINDOW_HEIGHT as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }
    let vertical_center = WINDOW_WIDTH as i32 / 2 + 70;
    for y in (0..WINDOW_HEIGHT as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }
    let vertical_center = WINDOW_WIDTH as i32 / 2 - 70;
    for y in (0..WINDOW_HEIGHT as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }
    let vertical_center = WINDOW_WIDTH as i32 / 2 - 35;
    for y in (0..WINDOW_HEIGHT as i32 / 2 - 105).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }

    //bottom side vertical road
    let vertical_center = WINDOW_WIDTH as i32 / 2 + 35;
    for y in (WINDOW_HEIGHT as i32 / 2 + 105..WINDOW_HEIGHT as i32).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }
    let vertical_center = WINDOW_WIDTH as i32 / 2 + 70;
    for y in (WINDOW_HEIGHT as i32 / 2 + 105..WINDOW_HEIGHT as i32).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }
    let vertical_center = WINDOW_WIDTH as i32 / 2 - 70;
    for y in (WINDOW_HEIGHT as i32 / 2 + 105..WINDOW_HEIGHT as i32).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }
    let vertical_center = WINDOW_WIDTH as i32 / 2 - 35;
    for y in (WINDOW_HEIGHT as i32 / 2 + 105..WINDOW_HEIGHT as i32).step_by(30) {
        canvas.fill_rect(Rect::new(vertical_center, y, 2, 15))?;
    }

    // Render traffic lights
    for light in traffic_lights {
        let texture = traffic_light_textures
            .get(&light.state)
            .ok_or("Failed to get traffic light texture")?;
        canvas.copy(
            texture,
            None,
            Rect::new(
                light.position.x,
                light.position.y,
                TRAFFIC_LIGHT_SIZE,
                TRAFFIC_LIGHT_SIZE,
            ),
        )?;
    }

    // Render vehicles
    for vehicle in vehicles {
        let texture = vehicle_textures
            .get(&(vehicle.direction, vehicle.route))
            .ok_or("Failed to get vehicle texture")?;

        let (width, height) = match vehicle.direction {
            Direction::North | Direction::South => (VEHICLE_WIDTH, VEHICLE_HEIGHT),
            Direction::East | Direction::West => (VEHICLE_HEIGHT, VEHICLE_WIDTH),
        };
        canvas.copy(
            texture,
            None,
            Rect::new(vehicle.position.x, vehicle.position.y, width, height),
        )?;
    }

    canvas.present();
    Ok(())
}
