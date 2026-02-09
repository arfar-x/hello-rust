# Hello - Bouncing Animation Renderer

A simple Rust-based terminal animation engine that renders bouncing objects within a bordered box.

## Features

- **Box Rendering**: Displays a bordered box using box-drawing characters
- **Object Animation**: Multiple objects move and bounce off walls at different velocities
- **ANSI Cursor Control**: Uses ANSI escape codes for real-time position updates
- **Collision Detection**: Objects bounce when hitting screen borders and reverse direction

## Running

```bash
cargo run
```

The program displays a box with two animated objects:
- A `━` character moving at velocity (3, 3)
- An `O` character moving at velocity (1, 1)

Both objects bounce off the walls and continue animating indefinitely.

## Project Structure

- `src/engine.rs` - Object struct and physics logic (position, velocity, collision handling)
- `src/screen.rs` - Screen rendering and animation loop
- `src/main.rs` - Entry point; creates engine and spawns objects
- `src/lib.rs` - Library exports and utilities
