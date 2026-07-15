mod vehicle;
mod traffic_light;
mod simulation;

use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::Duration;
use vehicle::Direction;
use simulation::Simulation;

pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem.window("Traffic Control Simulation", 800, 800)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut sim = Simulation::new();

    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. } |
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => {
                    break 'running;
                },
               
                Event::KeyUp { keycode: Some(Keycode::Down), .. } => {
                    sim.spawn_vehicle(Direction::FromNorth);
                },
                Event::KeyUp { keycode: Some(Keycode::Up), .. } => {
                    sim.spawn_vehicle(Direction::FromSouth);
                },
                Event::KeyUp { keycode: Some(Keycode::Right), .. } => {
                    sim.spawn_vehicle(Direction::FromWest);
                },
                Event::KeyUp { keycode: Some(Keycode::Left), .. } => {
                    sim.spawn_vehicle(Direction::FromEast);
                },
                Event::KeyUp { keycode: Some(Keycode::R), .. } => {
                    sim.spawn_random();
                },
        
                Event::KeyDown { keycode: Some(Keycode::Space), .. } => {
                    sim.clear_vehicles();
                },
                _ => {}
            }
        }

        sim.update();

        // ------------------ RENDERING ------------------
        canvas.set_draw_color(Color::RGB(34, 139, 34));
        canvas.clear();

        canvas.set_draw_color(Color::RGB(50, 50, 50));
        canvas.fill_rect(Rect::new(300, 0, 200, 800)).unwrap();
        canvas.fill_rect(Rect::new(0, 300, 800, 200)).unwrap();

        canvas.set_draw_color(Color::RGB(255, 255, 255));
        canvas.fill_rect(Rect::new(398, 0, 4, 300)).unwrap();
        canvas.fill_rect(Rect::new(398, 500, 4, 300)).unwrap();
        canvas.fill_rect(Rect::new(0, 398, 300, 4)).unwrap();
        canvas.fill_rect(Rect::new(500, 398, 300, 4)).unwrap();

        canvas.set_draw_color(Color::RGB(200, 200, 200)); 
        canvas.fill_rect(Rect::new(300, 290, 95, 10)).unwrap();
        canvas.fill_rect(Rect::new(405, 500, 95, 10)).unwrap();
        canvas.fill_rect(Rect::new(290, 405, 10, 95)).unwrap();
        canvas.fill_rect(Rect::new(500, 300, 10, 95)).unwrap();

        for light in sim.lights.iter() {
            canvas.set_draw_color(Color::RGB(20, 20, 20));
            canvas.fill_rect(Rect::new(light.x, light.y, 24, 24)).unwrap();
            
            canvas.set_draw_color(light.get_color());
            canvas.fill_rect(Rect::new(light.x + 4, light.y + 4, 16, 16)).unwrap();
        }

        for car in sim.vehicles.iter() {
            canvas.set_draw_color(car.get_color());
            canvas.fill_rect(Rect::new(car.x as i32, car.y as i32, car.w, car.h)).unwrap();
        }

        canvas.present();
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }
}