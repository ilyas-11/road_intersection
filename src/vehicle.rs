use sdl2::pixels::Color;
use rand::Rng;
use crate::traffic_light::LightColor;

#[derive(Clone, Copy, PartialEq)]
pub enum Direction { FromNorth, FromSouth, FromWest, FromEast }

#[derive(Clone, Copy)]
pub enum Route { Straight, TurnLeft, TurnRight }

pub struct Vehicle {
    pub x: f32,
    pub y: f32,
    pub w: u32,
    pub h: u32,
    pub direction: Direction,
    pub route: Route,
    pub color: Color,
}

impl Vehicle {
    pub fn new(direction: Direction) -> Self {
        let mut rng = rand::thread_rng();
        let route = match rng.gen_range(0..3) {
            0 => Route::Straight,
            1 => Route::TurnLeft,
            _ => Route::TurnRight,
        };

        let color = match route {
            Route::Straight => Color::RGB(0, 191, 255),
            Route::TurnRight => Color::RGB(255, 215, 0),
            Route::TurnLeft => Color::RGB(138, 43, 226),
        };

        match direction {
            Direction::FromNorth => Self { x: 330.0, y: -70.0, w: 40, h: 70, direction, route, color },
            Direction::FromSouth => Self { x: 430.0, y: 800.0, w: 40, h: 70, direction, route, color },
            Direction::FromWest => Self { x: -70.0, y: 430.0, w: 70, h: 40, direction, route, color },
            Direction::FromEast => Self { x: 800.0, y: 330.0, w: 70, h: 40, direction, route, color },
        }
    }

    pub fn get_color(&self) -> Color {
        self.color
    }

    pub fn update(&mut self) {
        let speed = 3.0;

        match self.route {
            Route::Straight => {}
            Route::TurnRight => {
                match self.direction {
                    Direction::FromNorth => {
                        if self.y >= 330.0 {
                            self.y = 330.0;
                            self.direction = Direction::FromEast;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                    Direction::FromSouth => {
                        if self.y <= 430.0 {
                            self.y = 430.0;
                            self.direction = Direction::FromWest;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                    Direction::FromWest => {
                        if self.x >= 330.0 {
                            self.x = 330.0;
                            self.direction = Direction::FromNorth;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                    Direction::FromEast => {
                        if self.x <= 430.0 {
                            self.x = 430.0;
                            self.direction = Direction::FromSouth;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                }
            }
            Route::TurnLeft => {
                match self.direction {
                    Direction::FromNorth => {
                        if self.y >= 430.0 {
                            self.y = 430.0;
                            self.direction = Direction::FromWest;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                    Direction::FromSouth => {
                        if self.y <= 330.0 {
                            self.y = 330.0;
                            self.direction = Direction::FromEast;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                    Direction::FromWest => {
                        if self.x >= 430.0 {
                            self.x = 430.0;
                            self.direction = Direction::FromSouth;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                    Direction::FromEast => {
                        if self.x <= 330.0 {
                            self.x = 330.0;
                            self.direction = Direction::FromNorth;
                            std::mem::swap(&mut self.w, &mut self.h);
                            self.route = Route::Straight;
                        }
                    }
                }
            }
        }

        match self.direction {
            Direction::FromNorth => self.y += speed,
            Direction::FromSouth => self.y -= speed,
            Direction::FromWest  => self.x += speed,
            Direction::FromEast  => self.x -= speed,
        }
    }

    pub fn can_spawn(vehicles: &Vec<Vehicle>, dir: Direction) -> bool {
        let safe_dist = 110.0; 
        for car in vehicles {
            if car.direction == dir {
                match dir {
                    Direction::FromNorth => if car.y < -70.0 + safe_dist { return false; },
                    Direction::FromSouth => if car.y > 800.0 - safe_dist { return false; },
                    Direction::FromWest  => if car.x < -70.0 + safe_dist { return false; },
                    Direction::FromEast  => if car.x > 800.0 - safe_dist { return false; },
                }
            }
        }
        true
    }

    pub fn is_at_red_light(&self, light: LightColor) -> bool {
        if light == LightColor::Green {
            return false;
        }
        
        match self.direction {
            Direction::FromNorth => self.y + (self.h as f32) >= 287.0 && self.y + (self.h as f32) <= 293.0,
            Direction::FromSouth => self.y <= 513.0 && self.y >= 507.0,
            Direction::FromWest  => self.x + (self.w as f32) >= 287.0 && self.x + (self.w as f32) <= 293.0,
            Direction::FromEast  => self.x <= 513.0 && self.x >= 507.0,
        }
    }

    pub fn is_path_clear(&self, vehicles: &Vec<Vehicle>) -> bool {
        let safety_gap = 25.0;
        
        let (sx, sy, sw, sh) = match self.direction {
            Direction::FromNorth => (self.x, self.y + self.h as f32, self.w as f32, safety_gap),
            Direction::FromSouth => (self.x, self.y - safety_gap, self.w as f32, safety_gap),
            Direction::FromWest  => (self.x + self.w as f32, self.y, safety_gap, self.h as f32),
            Direction::FromEast  => (self.x - safety_gap, self.y, safety_gap, self.h as f32),
        };

        for other in vehicles {
            if self.x == other.x && self.y == other.y {
                continue;
            }

            let ox = other.x;
            let oy = other.y;
            let ow = other.w as f32;
            let oh = other.h as f32;

            if sx < ox + ow && sx + sw > ox && sy < oy + oh && sy + sh > oy {
                return false;
            }
        }
        true
    }
}