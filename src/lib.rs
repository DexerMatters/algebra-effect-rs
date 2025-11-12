use std::marker::PhantomData;

use crate::basic::{Bool, False};

mod basic;

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub trait Element {}

pub trait Row {
    type Push<T: Element>: Row;
    type Exist<T: Element>: Bool;
    type Tail: Row;
    fn push<T: Element>(self, value: T) -> Cons<T, Self>
    where
        Self: Sized,
    {
        Cons(value, self)
    }
    fn tail(self) -> Self::Tail;
}

pub struct Nil;

pub struct Cons<T: Element, Tail: Row>(T, Tail);

impl Row for Nil {
    type Push<T: Element> = Cons<T, Self>;
    type Exist<T: Element> = False;
    type Tail = Nil;

    fn tail(self) -> Self::Tail {
        self
    }
}
impl<T: Element, Tail: Row> Row for Cons<T, Tail> {
    type Push<U: Element> = Cons<U, Self>;
    type Exist<U: Element> = /* implement it! */;
    type Tail = Tail;

    fn tail(self) -> Self::Tail {
        self.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let row = Cons(1u32, Cons("hello", Nil));
        let row = row.push(3.14f64);
    }
}
