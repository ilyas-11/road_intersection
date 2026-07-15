# Road intersection

A Rust + SDL2 simulation of a four-way road intersection with dynamic, congestion-aware traffic lights.

## Overview

Two roads cross to form a single intersection (North/South and East/West), each with one lane per direction. Vehicles spawn from any of the four approaches, pick a random route (straight, left, right), and are governed by a traffic-light controller that reacts to real-time queue lengths rather than a fixed timer alone.

## Project Structure

| File | Responsibility |
|---|---|
| `main.rs` | SDL2 window/event loop setup, keyboard input handling, and all rendering (roads, lane markings, lights, vehicles) |
| `simulation.rs` | Core `Simulation` struct: vehicle spawning, the traffic-light decision logic, and the per-frame update loop |
| `traffic_light.rs` | `TrafficLight` struct and `LightColor` enum (Red / Green) |
| `vehicle.rs` | `Vehicle` struct, `Direction`/`Route` enums, movement/turning logic, spawn-safety checks, and collision/red-light avoidance |

## Controls

| Key | Action |
|---|---|
| `↑` Up | Spawn a vehicle approaching from the South |
| `↓` Down | Spawn a vehicle approaching from the North |
| `→` Right | Spawn a vehicle approaching from the West |
| `←` Left | Spawn a vehicle approaching from the East |
| `R` | Spawn a vehicle from a random direction |
| `Space` | Clear all vehicles from the simulation |
| `Esc` | Quit the simulation |

Each vehicle is assigned a **random route** (straight, left turn, right turn) on spawn, and the route cannot change afterward.

## Vehicle Color Code

Vehicles are colored according to the route they will follow:

| Route | Color |
|---|---|
| Straight | Sky Blue `RGB(0, 191, 255)` |
| Turn Right | Gold `RGB(255, 215, 0)` |
| Turn Left | Purple `RGB(138, 43, 226)` |

## Traffic Light Logic

- One traffic light is placed at each of the four lane entry points to the intersection.
- Lights only use two states: **Red** and **Green**. Only one direction is ever green at a time, which structurally prevents crossing-path collisions.
- Each frame, the simulation counts how many vehicles are queued in each approach lane (within a fixed distance of the stop line).
- A light switch is triggered by whichever condition is met first:
  - **Timeout** — the current green phase has lasted 300 frames (~5s at 60 FPS).
  - **Empty lane** — the current green lane has no waiting vehicles and another lane does.
  - **Congestion override** — another lane has reached its capacity threshold while the current lane is still below capacity (with a minimum 60-frame grace period to avoid rapid flicker).
- When a switch is triggered, all lights turn red and the simulation enters a **transition state** until the intersection box is fully clear of vehicles, at which point the next lane turns green. This guarantees vehicles never cross paths mid-switch.

### Dynamic Capacity Rule

Lane capacity is computed once at startup using the formula from the assignment:

```
capacity = floor(lane_length / (vehicle_length + safety_gap))
```

With `lane_length = 290`, `vehicle_length = 70`, and `safety_gap = 25`, this yields a capacity used to trigger the congestion override described above.

## Vehicle Behavior

- **Fixed velocity**: every vehicle moves at a constant speed (3.0 units/frame) once allowed to move.
- **Red light compliance**: a vehicle stops if it is at the stop line and its lane's light is red.
- **Safety distance**: before advancing, each vehicle checks a small zone just ahead of itself against all other vehicles; if that zone is occupied, it holds its position — so a stopped vehicle causes following vehicles to stop before colliding with it.
- **Turning**: `TurnLeft` and `TurnRight` vehicles travel straight into the intersection, then pivot at a fixed point (swapping width/height to reflect the new orientation) and continue straight out on their new heading. `Straight` vehicles pass through unchanged.
- **Spawn throttling**: a new vehicle can only be spawned on a given approach if the most recently spawned vehicle on that same approach has already moved far enough away — preventing keyboard-spam from creating overlapping/colliding vehicles.

## Requirements

- Rust (stable toolchain)
- [SDL2](https://docs.rs/sdl2/0.34.3/sdl2/) development libraries installed on your system
- `rand` crate

## Running

```bash
cargo run
```

A window will open showing the intersection. Use the controls above to spawn vehicles and observe the traffic-light controller manage the flow.

## Possible Improvements

- Sprite-based rendering / animations for vehicles and lights (bonus feature from the assignment)
- More granular per-lane light state (currently lights are grouped as one "phase" per cardinal direction)
- Configurable simulation parameters (speed, capacity constants, phase timing) via CLI flags or a config file