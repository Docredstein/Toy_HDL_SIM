use crate::error::Error;

pub struct Value<A: Into<u64>> {
    current_val: A,
    next_val: Option<A>,
}

impl<A: Into<u64>> Value<A> {
    fn assign(&mut self, new_val: A) -> Result<(), Error> {
        if self.next_val.is_some() {
            return Err(Error::UndefinedBehaviour);
        }
        self.next_val = Some(new_val);
        Ok(())
    }
    ///Return True if the value has changed else false
    fn apply_pending(&mut self) -> bool {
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
