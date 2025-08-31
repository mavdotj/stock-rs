#![allow(dead_code, unused_variables)]

use crate::{log, parser::{
    Command::{self, *},
    Parity::*,
    Program,
}};

pub struct Stack {
    pointer: u8,
    stack_data: [u8; 255],
}

impl Stack {
    pub fn new() -> Self {
        Self {
            pointer: 0,
            stack_data: [0; 255],
        }
    }

    pub fn get_stack_data(&self) -> [u8; 255] {
        self.stack_data
    }

    fn run_command(&mut self, command: &Command) {
        match command {
            Move(parity) => {
                if self.pointer == 0 || self.pointer == 255 {
                    // throw OutOfBounds
                }
                match parity {
                    Left => self.pointer -= 1,
                    Right => self.pointer += 1,
                };
            }
            Add(parity) => {
                let rhs_pointer = match parity {
                    Left => self.pointer - 1,
                    Right => self.pointer + 1,
                };
                self.stack_data[self.pointer as usize] += self.stack_data[rhs_pointer as usize];
            }
            Subtract(parity) => {
                let rhs_pointer = match parity {
                    Left => self.pointer - 1,
                    Right => self.pointer + 1,
                };
                self.stack_data[self.pointer as usize] -= self.stack_data[rhs_pointer as usize];
            },
            Clone(parity) => {
                let rhs_pointer = match parity {
                    Left => self.pointer - 1,
                    Right => self.pointer + 1,
                };
                self.stack_data[rhs_pointer as usize] = self.stack_data[self.pointer as usize];
            },
            Swap(parity) => {
                let rhs_pointer = match parity {
                    Left => self.pointer - 1,
                    Right => self.pointer + 1,
                } as usize;
                let rhs = self.stack_data[rhs_pointer];
                let lhs = self.stack_data[self.pointer as usize];
                self.stack_data[self.pointer as usize] = rhs;
                self.stack_data[rhs_pointer as usize] = lhs;
            },
            Reverse => {
                self.stack_data.reverse();
            },
            OutNumber => {
                log(format!("{}", self.stack_data[self.pointer as usize]).as_str());
            },
            OutString => {
                log(format!("{}", self.stack_data[self.pointer as usize] as char).as_str());
            },
            Equals => todo!(),
            NotEquals => todo!(),
            Set(value) => {
                self.stack_data[self.pointer as usize] = *value;
            },
            _ => panic!("Invalid command"),
        }
    }
}

impl Program {
    pub fn run_function(&self, stack: &mut Stack, function_name: &str) {
        let function = self.0.get(function_name).unwrap();

        for command in function.0.iter() {
            match command {
                Command::CallFn(name) => {
                    if name != function_name {
                        self.run_function(stack, &name);
                    }
                }
                _ => stack.run_command(command),
            }
        }
    }
}
