mod config;
mod constants;
mod render;
mod traffic_system;
use crate::config::Direction;
use crate::constants::WINDOW_HEIGHT;
use crate::constants::WINDOW_WIDTH;
use crate::render::*;
use crate::traffic_system::*;
use sdl2::event::Event;
use sdl2::image::InitFlag;
use sdl2::keyboard::Keycode;
use std::time::Duration;

fn main() -> Result<(), String> {
    let sdl_context = sdl2::init()?;
    let video_subsystem = sdl_context.video()?;
    let _image_context = sdl2::image::init(InitFlag::PNG)?;

    let window = video_subsystem
        .window(
            "Traffic Intersection Simulation",
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
        .position_centered()
        .build()
        .map_err(|e| e.to_string())?;

    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let texture_creator = canvas.texture_creator();
    let mut event_pump = sdl_context.event_pump()?;

    let mut traffic_system = TrafficSystem::new(&texture_creator)?;
    let mut paused = false;

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'running,
                Event::KeyDown {
                    keycode: Some(keycode),
                    ..
                } => match keycode {
                    Keycode::Escape => break 'running,
                    Keycode::Up => traffic_system.spawn_vehicle(Direction::North),
                    Keycode::Down => traffic_system.spawn_vehicle(Direction::South),
                    Keycode::Left => traffic_system.spawn_vehicle(Direction::West),
                    Keycode::Right => traffic_system.spawn_vehicle(Direction::East),
                    Keycode::R => traffic_system.spawn_random_vehicle(),
                    Keycode::P => paused = !paused,
                    _ => {}
                },
                _ => {}
            }
        }

        if !paused {
            traffic_system.update_traffic_lights();
            traffic_system.update_vehicles();
        }

        render(
            &mut canvas,
            &traffic_system.vehicles,
            &traffic_system.traffic_lights,
            &traffic_system.vehicle_textures,
            &traffic_system.traffic_light_textures,
        )?;
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }

    Ok(())
}
