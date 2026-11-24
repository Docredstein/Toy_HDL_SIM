use std::collections::{HashMap, VecDeque};

use crate::{
    bank::Bank, error::Error::{self, InvalidPhase}, process::Process, 
};

#[derive(Debug)]
pub enum Phase {
    Setup,
    Running,
    Stopping,
    Stopped,
}
impl Default for Phase {
    fn default() -> Self {
        Phase::Setup
    }
}
#[derive(Default, Debug)]
pub struct Simulator {
    bank: Bank,
    /// Event queue contain the time at which the event must be triggered and the process id
    event_queue: VecDeque<(usize, usize)>,
    delta_cycle: usize,
    time: usize,
    procs: Vec<Box<dyn Process>>,
    sensibilities: HashMap<String, Vec<usize>>,
    phase: Phase,
}

impl Simulator {
    pub fn add_process(&mut self, proc: Box<dyn Process>) -> Result<(), Error> {
        match self.phase {
            Phase::Setup => (),
            _ => return Err(Error::InvalidPhase),
        };
        let new_index = self.procs.len();
        match proc.used_variable() {
            Some(vars) => {
                for var in vars {
                    //We purposefully ignore the error as it can only be a redefinition but we are in the setup phase so they must be in their default state
                    let _ = self.bank.add_variable(&var);
                }
            }
            None => (),
        }
        match proc.sensitivities() {
            Some(sensitivies) => {
                for sensitivity in sensitivies {
                    self.sensibilities
                        .entry(sensitivity)
                        .or_default()
                        .push(new_index);
                }
            }
            None => (),
        }
        self.procs.push(proc);
        Ok(())
    }
    pub fn run(&mut self, max_iter: usize) -> Result<(), Error> {
        self.phase = match self.phase {
            Phase::Setup => Phase::Running,
            _ => return Err(InvalidPhase),
        };
        while self.delta_cycle <= max_iter {
            println!("Iteration : {}",self.delta_cycle);
            println!("Time : {} ns",self.time);
            println!("Memory : {}",self.bank);
            if self.event_queue.len()==0 && self.bank.get_next_delayed_time().is_none() {
                //Apparently we have nothing to do, maybe it's the first step or the last
                match self.phase {
                    Phase::Running => Phase::Stopping,
                    Phase::Stopping => break, //Two iteration with nothing to do, it must be the end
                    _ => return Err(InvalidPhase)
                };
                let mut starting_point_found = false;
                for proc in self.procs.iter_mut() {
                    //We are looking to execute each process that doesn't depend on another (otherwise we brute force and launch each process at least once)
                    if proc.sensitivities().is_none() {
                        starting_point_found = true;
                        println!("[Start] Executing {}",proc);
                        proc.run(self.time, &mut self.bank)?;
                    }
                }
                if !starting_point_found {
                     for proc in self.procs.iter_mut() {
                        println!("[Stall] Executing {}",proc);
                        proc.run(self.time, &mut self.bank)?;
                     }
                }
            }
            else {
                //There is something to do so we comeback to the running state
                self.phase = Phase::Running;
            }
        }
        self.phase = Phase::Stopped;
        Ok(())
    }
}
