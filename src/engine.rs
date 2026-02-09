use crate::screen::Screen;

#[derive(Debug)]
pub struct Object {
    pub x: u8,
    pub y: u8,
    pub dx: i8,
    pub dy: i8,
    pub shape: char,
    pub direction: ObjectDirection,
}

impl Object {
    pub fn new_sample() -> Self {
        Object {
            x: 1,
            y: 1,
            dx: 0,
            dy: 0,
            shape: '*',
            direction: ObjectDirection::Right,
        }
    }

    pub fn move_to(&mut self, x: u8, y: u8) {
        self.x = x;
        self.y = y;
    }

    /// Moves the object by the given delta values and handles screen boundary collisions.
    ///
    /// The object’s position is updated by adding `dx` and `dy` to its current
    /// coordinates. If the new position would place the object outside the
    /// drawable screen area, the object is clamped to the boundary and its
    /// direction is reversed using the appropriate border-hit handler.
    ///
    /// # Parameters
    /// - `dx`: Horizontal movement delta (can be negative).
    /// - `dy`: Vertical movement delta (can be negative).
    /// - `max_x`: Width of the screen (right boundary).
    /// - `max_y`: Height of the screen (bottom boundary).
    ///
    /// # Behavior
    /// - The object cannot move into the screen border.
    /// - Hitting the left/right border reverses horizontal velocity (`dx`).
    /// - Hitting the top/bottom border reverses vertical velocity (`dy`).
    pub fn move_by(&mut self, dx: i8, dy: i8, max_x: u8, max_y: u8) {
        let new_x = self.x as i8 + dx;
        let new_y = self.y as i8 + dy;

        if new_x <= 1 {
            self.x = 1;
            self.hit_screen_border_x();
        } else if new_x >= (max_x as i8 - 2) {
            self.x = max_x - 2;
            self.hit_screen_border_x();
        } else {
            self.x = new_x as u8;
        }

        if new_y <= 1 {
            self.y = 1;
            self.hit_screen_border_y();
        } else if new_y >= (max_y as i8 - 2) {
            self.y = max_y - 2;
            self.hit_screen_border_y();
        } else {
            self.y = new_y as u8;
        }
    }

    pub fn hit_screen_border_x(&mut self) {
        self.dx *= -1;
        self.x = (self.x as i8 + self.dx) as u8; // step back inside
        self.reverse_direction();
    }

    pub fn hit_screen_border_y(&mut self) {
        self.dy *= -1;
        self.y = (self.y as i8 + self.dy) as u8;
        self.reverse_direction();
    }

    pub fn reverse_direction(&mut self) {
        match self.direction {
            ObjectDirection::Up => self.direction = ObjectDirection::Down,
            ObjectDirection::Down => self.direction = ObjectDirection::Up,
            ObjectDirection::Left => self.direction = ObjectDirection::Right,
            ObjectDirection::Right => self.direction = ObjectDirection::Left,
        };
    }
}

#[derive(Debug)]
pub enum ObjectDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
pub struct Engine {
    pub screen: Screen,
}

impl Engine {
    pub fn new(axis: u8) -> Engine {
        let screen: Screen = Screen::new_square(axis);

        Self::new_engine(screen)
    }

    pub fn new_engine(screen: Screen) -> Engine {
        Engine { screen }
    }

    pub fn run(&mut self) {
        self.screen.draw();
    }
}
