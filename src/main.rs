use macroquad::prelude::*;

const GRID_WIDTH: usize = 200;
const GRID_HEIGHT: usize = 150;
const CELL_SIZE: f32 = 4.0;

#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Sand,
    Water,
    Stone,
    Steam,
    Lava,
    Oil,
}

impl Cell {
    fn color(&self) -> Color {
        match self {
            Cell::Empty => BLACK,
            Cell::Sand => Color::new(0.76, 0.70, 0.50, 1.0),
            Cell::Water => Color::new(0.2, 0.4, 0.8, 0.8),
            Cell::Stone => Color::new(0.5, 0.5, 0.5, 1.0),
            Cell::Steam => Color::new(0.9, 0.9, 0.9, 0.6),
            Cell::Lava => Color::new(1.0, 0.3, 0.0, 1.0),
            Cell::Oil => Color::new(0.3, 0.2, 0.1, 0.9),
        }
    }

    fn density(&self) -> i32 {
        match self {
            Cell::Empty => 0,
            Cell::Steam => 1,
            Cell::Oil => 2,
            Cell::Water => 3,
            Cell::Sand => 4,
            Cell::Lava => 5,
            Cell::Stone => 100,
        }
    }

    fn is_liquid(&self) -> bool {
        matches!(self, Cell::Water | Cell::Lava | Cell::Oil)
    }

    fn is_gas(&self) -> bool {
        matches!(self, Cell::Steam)
    }

    fn is_powder(&self) -> bool {
        matches!(self, Cell::Sand)
    }

    fn temperature(&self) -> i32 {
        match self {
            Cell::Lava => 1000,
            Cell::Steam => 100,
            _ => 20,
        }
    }
}

#[derive(Clone, Copy)]
struct Particle {
    cell: Cell,
    velocity_x: f32,
    velocity_y: f32,
    updated_this_frame: bool,
    temperature: i32,
}

impl Particle {
    fn new(cell: Cell) -> Self {
        Particle {
            cell,
            velocity_x: 0.0,
            velocity_y: 0.0,
            updated_this_frame: false,
            temperature: cell.temperature(),
        }
    }

    fn empty() -> Self {
        Self::new(Cell::Empty)
    }
}

struct World {
    grid: Vec<Vec<Particle>>,
    width: usize,
    height: usize,
    frame_count: u64,
}

impl World {
    fn new(width: usize, height: usize) -> Self {
        let grid = vec![vec![Particle::empty(); width]; height];
        World {
            grid,
            width,
            height,
            frame_count: 0,
        }
    }

    fn set_cell(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.width && y < self.height {
            self.grid[y][x] = Particle::new(cell);
        }
    }

    fn get_cell(&self, x: i32, y: i32) -> Cell {
        if x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32 {
            self.grid[y as usize][x as usize].cell
        } else {
            Cell::Stone
        }
    }

    fn is_empty(&self, x: i32, y: i32) -> bool {
        self.get_cell(x, y) == Cell::Empty
    }

    fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && x < self.width as i32 && y >= 0 && y < self.height as i32
    }

    fn swap(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) {
        if !self.in_bounds(x1, y1) || !self.in_bounds(x2, y2) {
            return;
        }
        let temp = self.grid[y1 as usize][x1 as usize];
        self.grid[y1 as usize][x1 as usize] = self.grid[y2 as usize][x2 as usize];
        self.grid[y2 as usize][x2 as usize] = temp;
    }

    fn update(&mut self) {
        self.frame_count += 1;

        // Reset update flags
        for y in 0..self.height {
            for x in 0..self.width {
                self.grid[y][x].updated_this_frame = false;
            }
        }

        // Process from bottom to top
        for y in (0..self.height).rev() {
            // Alternate direction each frame for more natural flow
            let x_range: Vec<usize> = if self.frame_count % 2 == 0 {
                (0..self.width).collect()
            } else {
                (0..self.width).rev().collect()
            };

            for x in x_range {
                if self.grid[y][x].updated_this_frame {
                    continue;
                }

                let cell = self.grid[y][x].cell;

                match cell {
                    Cell::Sand => self.update_powder(x as i32, y as i32),
                    Cell::Water | Cell::Oil => self.update_liquid(x as i32, y as i32),
                    Cell::Lava => self.update_lava(x as i32, y as i32),
                    Cell::Steam => self.update_gas(x as i32, y as i32),
                    _ => {}
                }

                // Heat transfer
                self.update_temperature(x as i32, y as i32);
            }
        }

        // Apply gravity to velocities
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.grid[y][x].cell;
                if cell.is_liquid() || cell.is_powder() {
                    self.grid[y][x].velocity_y += 0.5;
                    self.grid[y][x].velocity_y = self.grid[y][x].velocity_y.min(3.0);

                    // Dampen horizontal velocity
                    self.grid[y][x].velocity_x *= 0.9;
                }
            }
        }
    }

    fn update_powder(&mut self, x: i32, y: i32) {
        // Try to fall down
        if self.is_empty(x, y + 1) {
            self.swap(x, y, x, y + 1);
            self.grid[(y + 1) as usize][x as usize].updated_this_frame = true;
            return;
        }

        // Try diagonal movement
        let dir = if rand::gen_range(0, 2) == 0 { -1 } else { 1 };
        if self.is_empty(x + dir, y + 1) {
            self.swap(x, y, x + dir, y + 1);
            self.grid[(y + 1) as usize][(x + dir) as usize].updated_this_frame = true;
            return;
        } else if self.is_empty(x - dir, y + 1) {
            self.swap(x, y, x - dir, y + 1);
            self.grid[(y + 1) as usize][(x - dir) as usize].updated_this_frame = true;
            return;
        }

        // Displace lighter materials
        let below = self.get_cell(x, y + 1);
        if below.density() < Cell::Sand.density() && below != Cell::Empty {
            self.swap(x, y, x, y + 1);
            self.grid[(y + 1) as usize][x as usize].updated_this_frame = true;
            return;
        }

        // Reset velocity if stuck
        self.grid[y as usize][x as usize].velocity_y = 0.0;
    }

    fn update_liquid(&mut self, x: i32, y: i32) {
        let current_cell = self.grid[y as usize][x as usize].cell;

        // Try to fall down
        if self.is_empty(x, y + 1) {
            self.swap(x, y, x, y + 1);
            self.grid[(y + 1) as usize][x as usize].updated_this_frame = true;
            return;
        }

        // Try diagonal down
        let dir = if rand::gen_range(0, 2) == 0 { -1 } else { 1 };
        if self.is_empty(x + dir, y + 1) {
            self.swap(x, y, x + dir, y + 1);
            self.grid[(y + 1) as usize][(x + dir) as usize].updated_this_frame = true;
            return;
        } else if self.is_empty(x - dir, y + 1) {
            self.swap(x, y, x - dir, y + 1);
            self.grid[(y + 1) as usize][(x - dir) as usize].updated_this_frame = true;
            return;
        }

        // Displace lighter materials (density-based)
        let below = self.get_cell(x, y + 1);
        if below.density() < current_cell.density() && below != Cell::Empty {
            self.swap(x, y, x, y + 1);
            self.grid[(y + 1) as usize][x as usize].updated_this_frame = true;
            return;
        }

        // Flow horizontally (liquids spread)
        let dir = if rand::gen_range(0, 2) == 0 { -1 } else { 1 };

        if self.is_empty(x + dir, y) {
            self.swap(x, y, x + dir, y);
            self.grid[y as usize][(x + dir) as usize].updated_this_frame = true;
            self.grid[y as usize][(x + dir) as usize].velocity_x = dir as f32;
            return;
        } else if self.is_empty(x - dir, y) {
            self.swap(x, y, x - dir, y);
            self.grid[y as usize][(x - dir) as usize].updated_this_frame = true;
            self.grid[y as usize][(x - dir) as usize].velocity_x = -dir as f32;
            return;
        }

        self.grid[y as usize][x as usize].velocity_y = 0.0;
    }

    fn update_lava(&mut self, x: i32, y: i32) {
        // Lava behaves like liquid but can also ignite/melt things
        self.update_liquid(x, y);

        // Chance to create steam when touching water
        for dy in -1..=1 {
            for dx in -1..=1 {
                if self.get_cell(x + dx, y + dy) == Cell::Water {
                    if rand::gen_range(0, 10) < 3 {
                        if self.in_bounds(x + dx, y + dy) {
                            self.grid[(y + dy) as usize][(x + dx) as usize] =
                                Particle::new(Cell::Steam);
                        }
                    }
                }
            }
        }
    }

    fn update_gas(&mut self, x: i32, y: i32) {
        // Gases rise
        if self.is_empty(x, y - 1) {
            self.swap(x, y, x, y - 1);
            self.grid[(y - 1) as usize][x as usize].updated_this_frame = true;
            return;
        }

        // Try diagonal up
        let dir = if rand::gen_range(0, 2) == 0 { -1 } else { 1 };
        if self.is_empty(x + dir, y - 1) {
            self.swap(x, y, x + dir, y - 1);
            self.grid[(y - 1) as usize][(x + dir) as usize].updated_this_frame = true;
            return;
        } else if self.is_empty(x - dir, y - 1) {
            self.swap(x, y, x - dir, y - 1);
            self.grid[(y - 1) as usize][(x - dir) as usize].updated_this_frame = true;
            return;
        }

        // Spread horizontally
        if rand::gen_range(0, 2) == 0 {
            if self.is_empty(x + dir, y) {
                self.swap(x, y, x + dir, y);
                self.grid[y as usize][(x + dir) as usize].updated_this_frame = true;
                return;
            }
        }

        // Steam condenses at top or randomly
        if y < 5 || rand::gen_range(0, 1000) < 1 {
            self.grid[y as usize][x as usize] = Particle::new(Cell::Water);
        }
    }

    fn update_temperature(&mut self, x: i32, y: i32) {
        if !self.in_bounds(x, y) {
            return;
        }

        let temp = self.grid[y as usize][x as usize].temperature;

        // Water evaporates near lava
        if self.grid[y as usize][x as usize].cell == Cell::Water && temp > 80 {
            if rand::gen_range(0, 100) < 5 {
                self.grid[y as usize][x as usize] = Particle::new(Cell::Steam);
            }
        }
    }

    fn draw(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let particle = &self.grid[y][x];
                if particle.cell != Cell::Empty {
                    draw_rectangle(
                        x as f32 * CELL_SIZE,
                        y as f32 * CELL_SIZE,
                        CELL_SIZE,
                        CELL_SIZE,
                        particle.cell.color(),
                    );
                }
            }
        }
    }
}

#[macroquad::main("Noita-like Particle Simulation")]
async fn main() {
    let mut world = World::new(GRID_WIDTH, GRID_HEIGHT);

    // Create some initial stone platforms
    for x in 50..150 {
        world.set_cell(x, 140, Cell::Stone);
    }
    for x in 20..80 {
        world.set_cell(x, 100, Cell::Stone);
    }
    for x in 120..180 {
        world.set_cell(x, 80, Cell::Stone);
    }

    let mut selected_material = Cell::Sand;
    let mut brush_size = 2;

    loop {
        clear_background(BLACK);

        // Handle input
        if is_key_pressed(KeyCode::Key1) {
            selected_material = Cell::Sand;
        }
        if is_key_pressed(KeyCode::Key2) {
            selected_material = Cell::Water;
        }
        if is_key_pressed(KeyCode::Key3) {
            selected_material = Cell::Stone;
        }
        if is_key_pressed(KeyCode::Key4) {
            selected_material = Cell::Empty;
        }
        if is_key_pressed(KeyCode::Key5) {
            selected_material = Cell::Steam;
        }
        if is_key_pressed(KeyCode::Key6) {
            selected_material = Cell::Lava;
        }
        if is_key_pressed(KeyCode::Key7) {
            selected_material = Cell::Oil;
        }

        // Brush size control
        if is_key_pressed(KeyCode::Equal) {
            brush_size = (brush_size + 1).min(10);
        }
        if is_key_pressed(KeyCode::Minus) {
            brush_size = (brush_size - 1).max(1);
        }

        // Place particles with mouse
        if is_mouse_button_down(MouseButton::Left) {
            let (mouse_x, mouse_y) = mouse_position();
            let grid_x = (mouse_x / CELL_SIZE) as i32;
            let grid_y = (mouse_y / CELL_SIZE) as i32;

            // Place in a radius based on brush size
            for dy in -brush_size..=brush_size {
                for dx in -brush_size..=brush_size {
                    if dx * dx + dy * dy <= brush_size * brush_size {
                        let px = grid_x + dx;
                        let py = grid_y + dy;
                        if px >= 0 && py >= 0 {
                            world.set_cell(px as usize, py as usize, selected_material);
                        }
                    }
                }
            }
        }

        // Update physics
        world.update();

        // Draw world
        world.draw();

        // Draw UI
        let material_name = match selected_material {
            Cell::Sand => "Sand (1)",
            Cell::Water => "Water (2)",
            Cell::Stone => "Stone (3)",
            Cell::Empty => "Eraser (4)",
            Cell::Steam => "Steam (5)",
            Cell::Lava => "Lava (6)",
            Cell::Oil => "Oil (7)",
        };
        draw_text(
            &format!("Selected: {} | Brush: {} (+/-)", material_name, brush_size),
            10.0,
            20.0,
            20.0,
            WHITE,
        );
        draw_text("Click and drag to place particles", 10.0, 40.0, 20.0, WHITE);
        draw_text(&format!("FPS: {}", get_fps()), 10.0, 60.0, 20.0, WHITE);

        next_frame().await
    }
}
