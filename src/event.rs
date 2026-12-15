use crate::prelude::*;

#[derive(Event)]
pub struct TaggedEvent<E> {
    pub event: E,
    pub tag: &'static str,
}

impl<E> TaggedEvent<E> {
    pub fn new(event: E, tag: &'static str) -> Self {
        Self { event, tag }
    }
}
