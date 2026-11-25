use std::fmt::Display;

use crate::error::Error;
#[derive(Debug, Default)]
pub struct Value {
    current_val: u64,
    next_val: Option<u64>,
}

impl Value {
    pub fn get(&self) -> u64 {
        self.current_val
    }
    pub fn assign(&mut self, new_val: u64) -> Result<(), Error> {
        if self.next_val.is_some() {
            return Err(Error::UndefinedBehaviour);
        }
        self.next_val = Some(new_val);
        Ok(())
    }
    //Directly assign without waiting for next delta
    pub(crate) fn bypass_assign(&mut self, new_val: u64) {
        self.current_val = new_val;
        self.next_val = None
    }
    ///Return True if the value has changed else false
    pub fn apply_pending(&mut self) -> bool {
        let temp = self.next_val.take();
        match temp {
            None => false,
            Some(value) => {
                self.current_val = value;
                true
            }
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"current : {}, next : {:?}", self.current_val,self.next_val)
    }
}
