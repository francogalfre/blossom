use std::sync::{Mutex, PoisonError};

use blossom_infrastructure::plugin::Clock;
use blossom_protocol::plugin::{Moment, Refusal};

pub(crate) struct StoppedClock {
    moment: Mutex<Moment>,
}

impl StoppedClock {
    pub(crate) fn at(moment: Moment) -> Self {
        Self {
            moment: Mutex::new(moment),
        }
    }

    pub(crate) fn set(&self, moment: Moment) {
        *self.moment.lock().unwrap_or_else(PoisonError::into_inner) = moment;
    }
}

impl Clock for StoppedClock {
    fn now(&self) -> Result<Moment, Refusal> {
        Ok(*self.moment.lock().unwrap_or_else(PoisonError::into_inner))
    }
}
