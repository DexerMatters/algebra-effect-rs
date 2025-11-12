pub trait Bool {
    type Not: Bool;
    const VALUE: bool;
}
pub struct True;
pub struct False;

impl Bool for True {
    type Not = False;
    const VALUE: bool = true;
}

impl Bool for False {
    type Not = True;
    const VALUE: bool = false;
}
