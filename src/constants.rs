use std::time::Duration;
// Constants
pub const WINDOW_WIDTH: u32 = 900;
pub const WINDOW_HEIGHT: u32 = 800;
pub const ROAD_WIDTH: u32 = 210;
pub const VEHICLE_WIDTH: u32 = 25;
pub const VEHICLE_HEIGHT: u32 = 35;
pub const VEHICLE_SPEED: i32 = 2;
pub const TRAFFIC_LIGHT_SIZE: u32 = 20;
pub const MIN_VEHICLE_DISTANCE: i32 = 50;
pub const VEHICLE_SPAWN_COOLDOWN: Duration = Duration::from_millis(1000);
pub const TRAFFIC_LIGHT_POS_OFFSET: i32 = 20;
pub const MAX_GREEN_TIME: Duration = Duration::from_secs(4);
pub const TURN_OFFSET: i32 = 30;
pub const NUMBER_OF_CARS_FOR_PRIORITY: u32 = 4;
