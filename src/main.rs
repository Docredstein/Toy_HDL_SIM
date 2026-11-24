mod process;
mod values;
mod error;
use process::Process;


struct P1 {
    last_time_wait:usize,
    current_line:usize
}
impl Process<bool> for P1 {
    fn run(&mut self, time:usize, vars: &mut std::collections::HashMap<String,values::Value<bool>>) {
        match self.current_line {
            0 => vars["H"]
            1 => (),
            2 => (),
            3 => {
                if time-self.last_time_wait >=10 {
                    
                }
                self.current_line=0
            },
            _ => self.current_line=0

        };
    }
    fn sensitivities() -> Option<Vec<String>> {
        None
    }
}

fn main() {
    println!("Hello, world!");
}
