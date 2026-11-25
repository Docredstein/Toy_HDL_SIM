use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
};

use crate::{error::Error, values::Value};
#[derive(Debug, Default)]
pub struct Bank {
    names: HashMap<String, usize>,
    values: Vec<Value>,
    changed_var: HashSet<String>,
    pending_assign: VecDeque<(String, usize, u64)>,
}

impl Bank {
    pub fn get(&self, name: &str) -> Result<u64, Error> {
        let index = *self.names.get(name).ok_or(Error::VariableNotDefined)?;
        Ok(self.values.get(index).unwrap().get())
    }
    pub fn assign(&mut self, name: &str, new_value: u64) -> Result<(), Error> {
        let index = *self.names.get(name).ok_or(Error::VariableNotDefined)?;
        self.values
            .get_mut(index)
            .unwrap()
            .assign(new_value)
            .unwrap();
        self.changed_var.insert(name.to_string());
        Ok(())
    }
    pub fn delayed_assign(&mut self, name: &str, time: usize, value: u64) -> Result<(), Error> {
        if !self.names.contains_key(name) {
            return Err(Error::VariableNotDefined);
        }
        let index = match self
            .pending_assign
            .binary_search_by(|(_, val, _)| val.cmp(&time))
        {
            Err(i) => i,
            Ok(i) => i,
        };
        self.pending_assign
            .insert(index, (name.to_owned(), time, value));
        Ok(())
    }
    pub fn get_next_delayed_time(&self) -> Option<usize> {
        self.pending_assign.front().and_then(|a| Some(a.1))
    }
    pub fn apply_delayed(&mut self, time: usize) -> Result<Vec<String>, Error> {
        let mut out = Vec::new();
        while let Some((name, trigger_time, value)) =
            self.pending_assign.pop_front_if(|val| val.1 <= time)
        {
            let index = self.names.get(&name).ok_or(Error::VariableNotDefined)?;
            self.values.get_mut(*index).unwrap().bypass_assign(value);
            out.push(name.to_owned());
        }
        Ok(out)
    }
    pub fn apply_pending(&mut self) -> Result<Vec<String>, Error> {
        for name in self.changed_var.iter() {
            let index = *self.names.get(name).ok_or(Error::VariableNotDefined)?;
            self.values.get_mut(index).unwrap().apply_pending();
        }
        let out = self.changed_var.drain().collect();

        Ok(out)
    }
    pub fn add_variable(&mut self, name: &str) -> Result<(), Error> {
        if self.names.contains_key(name) {
            Err(Error::VariableAlreadyUsed)
        } else {
            let new_index = self.values.len();
            self.values.push(Value::default());
            self.names.insert(name.to_owned(), new_index);
            Ok(())
        }
    }
    pub fn contain_variable(&self, name: &str) -> bool {
        self.names.contains_key(name)
    }
}

impl Display for Bank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "-------------- Variable --------------")?;
        for (var_name, var_id) in self.names.iter() {
            let val = self.values.get(*var_id).unwrap();
            writeln!(f, "{var_name} : {}", val)?
        }
        writeln!(f, "-------------- Propagating Writes --------------")?;
        for (name, time, value) in self.pending_assign.iter() {
            writeln!(f, "{name} : {} scheduled for {time} ns", *value)?
        }
        if self.pending_assign.is_empty() {
            writeln!(f,"None")?;
        }
        Ok(())
    }
}
