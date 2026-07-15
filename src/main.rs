use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::Duration;
use vehicle::Direction;
use simulation::Simulation;

fn main(){
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    
    let window = video_subsystem
        .window("Traffic Control Simulation",800,800)
        .position_centered()
        .build()
        .unwrap();
    
    let mut canvas = window.into_canvas().build().unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();
    
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit{..}
                | Event::KeyDown{keycode:Some(Keycode::Escape),..}=>{
                    break 'running;
                }
                _=>{}
            }
        }
    
        canvas.present();
    }
}