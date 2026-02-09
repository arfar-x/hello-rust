#![allow(unused)]

static HADNLING_SIMULATION: [DirectionHandleCommand; 4] = [
    DirectionHandleCommand::Up,
    DirectionHandleCommand::Down,
    DirectionHandleCommand::Left,
    DirectionHandleCommand::Right,
];

struct HandleCommand;

pub enum DirectionHandleCommand {
    Up,
    Down,
    Left,
    Right,
}
