//! What was done, so that it can be undone.

/// Something as it is now, was before each change, and was before that was undone.
#[derive(Debug)]
pub struct History<T> {
    past: Vec<Step<T>>,
    future: Vec<Step<T>>,
    next: u64,
    /// The number of the change after which it was saved.
    saved: Option<u64>,
}

#[derive(Debug)]
struct Step<T> {
    name: &'static str,
    number: u64,
    state: T,
}

impl<T> Default for History<T> {
    fn default() -> History<T> {
        History { past: Vec::new(), future: Vec::new(), next: 1, saved: Some(0) }
    }
}

impl<T> History<T> {
    /// Remembers what was before a change.
    pub fn remember(&mut self, name: &'static str, before: T) {
        self.past.push(Step { name, number: self.next, state: before });
        self.next += 1;
        self.future.clear();
    }

    /// Goes back, or forward again. Answers whether there was somewhere to go.
    pub fn go(&mut self, is_back: bool, now: &mut T) -> bool {
        let (from, to) = if is_back {
            (&mut self.past, &mut self.future)
        } else {
            (&mut self.future, &mut self.past)
        };
        let Some(mut step) = from.pop() else { return false };
        std::mem::swap(&mut step.state, now);
        to.push(step);
        true
    }

    fn number(&self) -> u64 {
        self.past.last().map_or(0, |it| it.number)
    }

    /// Whether something was done since it was saved.
    pub fn is_changed(&self) -> bool {
        self.saved != Some(self.number())
    }

    /// Says that it is saved as it is now, or that it isn't however much is undone.
    pub fn set_saved(&mut self, is_saved: bool) {
        self.saved = is_saved.then(|| self.number());
    }

    /// What would be undone, or done again.
    pub fn name(&self, is_back: bool) -> Option<&'static str> {
        (if is_back { &self.past } else { &self.future }).last().map(|it| it.name)
    }
}
