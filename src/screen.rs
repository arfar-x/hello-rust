use std::{
    io::{stdout, Write},
    thread,
    time::Duration,
};

use crate::engine::Object;

#[derive(Debug)]
pub struct Screen {
    x_axis: u8,
    y_axis: u8,
    pub objects: Vec<Object>,
    pub on_render: Option<fn(&mut Object)>,
}

impl Screen {
    pub fn new_square(axis: u8) -> Self {
        Self::new(axis, axis / 2)
    }

    pub fn new(x_axis: u8, y_axis: u8) -> Self {
        Screen {
            x_axis,
            y_axis,
            objects: vec![],
            on_render: None,
        }
    }

    pub fn add_obj(&mut self, obj: Object) -> &mut Self {
        self.objects.push(obj);
        self
    }

    pub fn draw(&mut self) {
        // Clear screen and hide cursor
        print!("{esc}[2J{esc}[H{esc}[?25l", esc = 27 as char);

        for y in 0..self.y_axis {
            for x in 0..self.x_axis {
                let ch = if y == 0 && x == 0 {
                    '┏'
                } else if y == 0 && x == self.x_axis - 1 {
                    '┓'
                } else if y == self.y_axis - 1 && x == 0 {
                    '┗'
                } else if y == self.y_axis - 1 && x == self.x_axis - 1 {
                    '┛'
                } else if y == 0 || y == self.y_axis - 1 {
                    '━'
                } else if x == 0 || x == self.x_axis - 1 {
                    '┃'
                } else {
                    ' '
                };
                print!("{}", ch);
            }
            println!();
        }

        loop {
            for obj in &mut self.objects {
                Self::draw_obj(obj, self.x_axis, self.y_axis);
                if let Some(callback) = self.on_render {
                    callback(obj);
                }
            }

            stdout().flush().unwrap();
            thread::sleep(Duration::from_millis(200));
        }
    }

    fn draw_obj(obj: &mut Object, x_axis: u8, y_axis: u8) {
        let old_x: u8 = obj.x;
        let old_y: u8 = obj.y;
        
        if old_x > 0 && old_y > 0 {
            Self::clear_obj(old_y, old_x);
        }

        obj.move_by(obj.dx, obj.dy, x_axis, y_axis);
        
        // Draw new object
        print!(
            "{esc}[{row};{col}H{shape}",
            esc = 27 as char,
            row = obj.y + 1,
            col = obj.x + 1,
            shape = obj.shape
        );
    }

    fn clear_obj(row: u8, col: u8) {
        print!(
            "{esc}[{row};{col}H ",
            esc = 27 as char,
            row = row + 1,
            col = col + 1
        );
    }
}
