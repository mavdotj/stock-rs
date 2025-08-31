use wasm_bindgen::prelude::*;

use crate::{interpreter::Stack, parser::Program};
mod parser;
mod interpreter;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen(js_name = Stack)]
pub struct JsStack {
    stack: Stack
}

#[wasm_bindgen(js_class = Stack)]
impl JsStack {
    #[wasm_bindgen(constructor)]
    pub fn new() -> JsStack {
        JsStack {
            stack: Stack::new()
        }
    }

    #[wasm_bindgen(getter, js_name = feed)]
    pub fn get_feed(&self) -> Vec<u8> {
        self.stack.get_stack_data().to_vec()
    }
}

#[wasm_bindgen(js_name = Program)]
pub struct JsProgram {
    program: Program
}

#[wasm_bindgen(js_class = Program)]
impl JsProgram {
    #[wasm_bindgen(getter)]
    pub fn functions(&self) -> Vec<String> {
        self.program.0.keys().map(|key| key.to_string()).collect()
    }

    #[wasm_bindgen]
    pub fn call(&self, function_name: &str, stack: &mut JsStack) {
        self.program.run_function(&mut stack.stack, function_name);
    }
}

impl From<Program> for JsProgram {
    fn from(program: Program) -> JsProgram {
        JsProgram {
            program
        }
    }
}

#[wasm_bindgen]
pub fn parse(input: &str, filename: String) -> JsProgram {
    parser::parse_program(input, filename).unwrap().into()
}
