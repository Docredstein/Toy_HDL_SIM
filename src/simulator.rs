use std::collections::{HashMap, VecDeque};

use crate::{
    bank::Bank,
    error::Error::{self, InvalidPhase},
    process::Process,
};

#[derive(Debug, Default)]
pub enum Phase {
    #[default]
    Setup,
    Running,
    Stopping,
    Stopped,
}
#[derive(Debug, Default)]
struct TimedEvent {
    pub(crate) time: usize,
    pub(crate) pid: usize,
}
#[derive(Debug, Default)]
struct DeltaEvent {
    pub(crate) cycle: usize,
    pub(crate) pid: usize,
}

#[derive(Default, Debug)]
pub struct Simulator {
    bank: Bank,
    /// Event queue contain the time at which the event must be triggered and the process id
    timed_event_queue: VecDeque<TimedEvent>,
    /// Event queue contain target_cycle and pid
    delta_event_queue: VecDeque<DeltaEvent>,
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
        if let Some(vars) = proc.used_variable() {
            for var in vars {
                //We purposefully ignore the error as it can only be a redefinition but we are in the setup phase so they must be in their default state
                let _ = self.bank.add_variable(&var);
            }
        }
        if let Some(sensitivies) = proc.sensitivities() {
            for sensitivity in sensitivies {
                self.sensibilities
                    .entry(sensitivity)
                    .or_default()
                    .push(new_index);
            }
        }
        self.procs.push(proc);
        Ok(())
    }

    fn get_next_time(&self) -> Option<usize> {
        match (
            self.timed_event_queue.front(),
            self.bank.get_next_delayed_time().as_ref(),
        ) {
            (Some(event), Some(time)) => Some(*time.min(&event.time)),
            (Some(event), None) => Some(event.time),
            (None, Some(time)) => Some(*time),
            _ => None,
        }
    }

    fn start_or_stall(&mut self) -> Result<(), Error> {
        let mut starting_point_found = false;
        for pid in 0..self.procs.len() {
            let proc = self.procs.get_mut(pid).unwrap();
            //We are looking to execute each process that doesn't depend on another (otherwise we brute force and launch each process at least once)
            if proc.sensitivities().is_none() {
                starting_point_found = true;
                println!("[Start] Executing {}", proc);
                if let Some(time) = proc.run(self.time, &mut self.bank)? {
                    self.add_time_event(time, pid);
                }
            }
        }
        if !starting_point_found {
            for pid in 0..self.procs.len() {
                let proc = self.procs.get_mut(pid).unwrap();
                println!("[Stall] Executing {}", proc);
                if let Some(time) = proc.run(self.time, &mut self.bank)? {
                    self.add_time_event(time, pid);
                }
            }
        }
        Ok(())
    }
    fn add_time_event(&mut self, event_time: usize, pid: usize) {
        if event_time < self.time {
            return;
        }
        let index = match self
            .timed_event_queue
            .binary_search_by(|event| event.time.cmp(&event_time))
        {
            Err(i) => i,
            Ok(i) => i,
        };
        self.timed_event_queue.insert(
            index,
            TimedEvent {
                pid,
                time: event_time,
            },
        );
    }
    fn add_modified_variable_event(&mut self, vars: Vec<String>) {
        println!("Modifieds : {vars:?}");
        for var in vars {
            if let Some(entry) = self.sensibilities.get(&var) {
                for pid in entry.iter() {
                    println!("[PID {pid}] will wake up due to sensitivity");
                    self.delta_event_queue.push_back(DeltaEvent {
                        cycle: self.delta_cycle + 1,
                        pid: *pid,
                    });
                }
            }
        }
    }

    fn process_events(&mut self) -> Result<(), Error> {
        while let Some(entry) = self
            .delta_event_queue
            .pop_front_if(|val| val.cycle == self.delta_cycle)
        {
            let proc = self.procs.get_mut(entry.pid).unwrap();
            println!("Running {} after sensitivity", proc);
            if let Some(time) = proc.run(self.time, &mut self.bank)? {
                self.add_time_event(time, entry.pid);
            }
        }
        while let Some(entry) = self
            .timed_event_queue
            .pop_front_if(|val| val.time <= self.time)
        {
            let proc = self.procs.get_mut(entry.pid).unwrap();
            println!("Running {} after delay", proc);
            if let Some(time) = proc.run(self.time, &mut self.bank)? {
                self.add_time_event(time, entry.pid);
            }
        }
        Ok(())
    }

    fn nothing_to_do(&self) -> bool {
        self.timed_event_queue.is_empty()
            && self.bank.get_next_delayed_time().is_none()
            && self.delta_event_queue.is_empty()
    }

    pub fn run(&mut self, max_iter: usize) -> Result<(), Error> {
        self.phase = match self.phase {
            Phase::Setup => Phase::Running,
            _ => return Err(InvalidPhase),
        };
        while self.delta_cycle <= max_iter {
            println!("###########################################");
            println!("Iteration : {}", self.delta_cycle);
            println!("Time : {} ns", self.time);
            println!("Start : \n{}", self.bank);
            
            if self.nothing_to_do() {
                //Apparently we have nothing to do, maybe it's the first step or the last
                match self.phase {
                    Phase::Running => Phase::Stopping,
                    Phase::Stopping => break, //Two iteration with nothing to do, it must be the end
                    _ => return Err(InvalidPhase),
                };
                self.start_or_stall()?;
            } else {
                //There is something to do so we comeback to the running state
                self.phase = Phase::Running;
                self.time = self.get_next_time().unwrap();
                let modified_var = self.bank.apply_delayed(self.time)?;
                self.add_modified_variable_event(modified_var);
                self.process_events()?;
            }
            println!("End : \n{}", self.bank);
            let modified_var = self.bank.apply_pending()?;
            self.add_modified_variable_event(modified_var);
            self.delta_cycle += 1;
            println!("\n\n");
        }
        self.phase = Phase::Stopped;
        Ok(())
    }
}
