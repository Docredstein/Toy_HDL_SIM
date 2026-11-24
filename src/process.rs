use std::fmt::{Debug, Display};

use crate::{bank::Bank, error::Error};

pub trait Process:Debug+Display {
    //Here we use option to be a bit clearer but it may be better to just return an empty vec
    fn sensitivities(&self) -> Option<Vec<String>>;
    fn used_variable(&self) -> Option<Vec<String>>;
    fn run(&mut self,time:usize, bank: &mut Bank) -> Result<Option<usize>,Error>;
    
}
