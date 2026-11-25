mod bank;
mod error;
mod process;
mod simulator;
mod values;

use std::fmt::Display;

use process::Process;

use crate::{bank::Bank, error::Error, simulator::Simulator};

/* P1

H <= 0;
#10;
H <= 1;
#10;

 */
#[derive(Debug)]
struct P1 {
    current_line: usize,
}
impl Process for P1 {
    fn run(&mut self, time: usize, bank: &mut Bank) -> Result<Option<usize>, Error> {
        match self.current_line {
            0 => {
                bank.assign("H", 1)?;
                self.current_line = 1;
                Ok(Some(time + 10))
            }
            1 => {
                bank.assign("H", 0)?;
                self.current_line = 0;
                Ok(Some(time + 10))
            }
            _ => {
                self.current_line = 0;
                Ok(Some(time))
            }
        }
    }
    fn sensitivities(&self) -> Option<Vec<String>> {
        None
    }
    fn used_variable(&self) -> Option<Vec<String>> {
        Some(vec!["H".to_string()])
    }
}
impl Display for P1 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "P1")
    }
}

/*@(H);
if H ==1
Q <= D;
 */
#[derive(Debug)]
struct P2 {}
impl Process for P2 {
    fn run(&mut self, _time: usize, bank: &mut Bank) -> Result<Option<usize>, Error> {
        
        if bank.get("H")? == 1 {
            bank.assign("Q", bank.get("D")?)?;
        }
        Ok(None)
    }
    fn sensitivities(&self) -> Option<Vec<String>> {
        Some(vec!["H".to_string()])
    }
    fn used_variable(&self) -> Option<Vec<String>> {
        Some(vec!["H".to_string(), "Q".to_string(), "D".to_string()])
    }
}
impl Display for P2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "P2")
    }
}

/*
@(Q);
D <= #15 Q+1;
*/
#[derive(Debug)]
struct P3 {}
impl Process for P3 {
    fn run(&mut self, time: usize, bank: &mut Bank) -> Result<Option<usize>, Error> {
        bank.delayed_assign("D", time + 15, bank.get("Q")?.overflowing_add(1).0)?;
        Ok(None)
    }
    fn sensitivities(&self) -> Option<Vec<String>> {
        Some(vec!["Q".to_string()])
    }
    fn used_variable(&self) -> Option<Vec<String>> {
        Some(vec!["D".to_string(), "Q".to_string()])
    }
}
impl Display for P3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "P3")
    }
}


fn main() -> Result<(), Error> {
   

    let mut simulator = Simulator::default();
    simulator.add_process(Box::new(P1 { current_line: 0 }))?;
    simulator.add_process(Box::new(P2 {}))?;
    simulator.add_process(Box::new(P3 {}))?;
    simulator.run(100)?;
    Ok(())
}
