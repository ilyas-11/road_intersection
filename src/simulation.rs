use crate::vehicle::{Vehicle, Direction};
use crate::traffic_light::{TrafficLight, LightColor};
use rand::Rng;

pub struct Simulation {
    pub vehicles: Vec<Vehicle>,
    pub lights: Vec<TrafficLight>,
    pub frame_count: u32,
    pub current_green: usize,
    pub is_transitioning: bool,
    pub pending_green: usize,
    pub capacity: i32,
}

impl Simulation {
    pub fn new() -> Self {
        let lane_length = 290.0_f32;
        let vehicle_length = 70.0_f32;
        let safety_gap = 25.0_f32;
        let capacity = (lane_length / (vehicle_length + safety_gap)).floor() as i32;

        Self {
            vehicles: Vec::new(),
            lights: vec![
                TrafficLight::new(270, 270, LightColor::Green),
                TrafficLight::new(506, 506, LightColor::Red),
                TrafficLight::new(270, 506, LightColor::Red),
                TrafficLight::new(506, 270, LightColor::Red),
            ],
            frame_count: 0,
            current_green: 0,
            is_transitioning: false,
            pending_green: 0,
            capacity,
        }
    }

    pub fn spawn_vehicle(&mut self, dir: Direction) {
        if Vehicle::can_spawn(&self.vehicles, dir) {
            self.vehicles.push(Vehicle::new(dir));
        }
    }

    pub fn spawn_random(&mut self) {
        let mut rng = rand::thread_rng();
        let random_dir = match rng.gen_range(0..4) {
            0 => Direction::FromNorth,
            1 => Direction::FromSouth,
            2 => Direction::FromWest,
            _ => Direction::FromEast,
        };
        self.spawn_vehicle(random_dir);
    }

    pub fn clear_vehicles(&mut self) {
        self.vehicles.clear();
    }

    pub fn update(&mut self) {
        if self.is_transitioning {
            let mut intersection_empty = true;
            for car in self.vehicles.iter() {
                if car.x < 510.0 && car.x + (car.w as f32) > 290.0 && 
                   car.y < 510.0 && car.y + (car.h as f32) > 290.0 {
                    intersection_empty = false;
                    break;
                }
            }

            if intersection_empty {
                self.lights[self.pending_green].color = LightColor::Green;
                self.current_green = self.pending_green;
                self.is_transitioning = false;
                self.frame_count = 0;
            }
        } else {
            let mut counts = [0; 4];
            for car in self.vehicles.iter() {
                match car.direction {
                    Direction::FromNorth => if car.y < 310.0 { counts[0] += 1; },
                    Direction::FromSouth => if car.y > 490.0 { counts[1] += 1; },
                    Direction::FromWest  => if car.x < 310.0 { counts[2] += 1; },
                    Direction::FromEast  => if car.x > 490.0 { counts[3] += 1; },
                }
            }

            let mut max_cars = 0;
            let mut best_next = self.current_green;

            for i in 0..4 {
                if i != self.current_green && counts[i] > max_cars {
                    max_cars = counts[i];
                    best_next = i;
                }
            }

            self.frame_count += 1;

            let time_up = self.frame_count >= 300;
            let capacity_reached = max_cars >= self.capacity;
            let current_less_than_cap = counts[self.current_green] < self.capacity;
            
            let force_switch = capacity_reached && current_less_than_cap && self.frame_count >= 60;
            let switch_empty = counts[self.current_green] == 0 && max_cars > 0;

            if time_up || switch_empty || force_switch {
                for light in self.lights.iter_mut() {
                    light.color = LightColor::Red;
                }
                self.is_transitioning = true;
                
                if max_cars > 0 {
                    self.pending_green = best_next;
                } else {
                    self.pending_green = (self.current_green + 1) % 4;
                }
            }
        }

        let mut indices_to_update = Vec::new();
        
        for i in 0..self.vehicles.len() {
            let car = &self.vehicles[i];
            let light_color = match car.direction {
                Direction::FromNorth => self.lights[0].color,
                Direction::FromSouth => self.lights[1].color,
                Direction::FromWest  => self.lights[2].color,
                Direction::FromEast  => self.lights[3].color,
            };

            if !car.is_at_red_light(light_color) && car.is_path_clear(&self.vehicles) {
                indices_to_update.push(i);
            }
        }

        for i in indices_to_update {
            self.vehicles[i].update();
        }
    }
}