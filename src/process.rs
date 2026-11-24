use std::collections::HashMap;

use crate::values::Value;

pub trait Process<A:Into<u64>> {
    fn sensitivities() -> Option<Vec<String>>;
    fn run(&mut self,time:usize, vars: &mut HashMap<String,Value<A>>);
    
}
