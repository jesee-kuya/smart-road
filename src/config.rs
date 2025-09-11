use sdl2::rect::Point;
use std::time::Instant;
// Directions
#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Lanes {
    First,
    Second,
    Third,
}
// Route types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Route {
    Straight,
    Left,
    Right,
}

// Traffic light state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrafficLightState {
    Red,
    Green,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrafficLight {
    pub position: Point,
    pub state: TrafficLightState,
    pub direction: Direction,
    pub last_change: Instant,
}

pub struct Vehicle {
    pub position: Point,
    pub direction: Direction,
    pub route: Route,
    // color: Color,
    pub has_turned: bool,
    pub has_passed_intersection: bool,
}
