//! Fixture for symbol queries with many matches.

pub struct A;
pub struct B;
pub struct C;

impl A {
    pub fn go(&self) {}
}

impl B {
    pub fn go(&self) {}
}

impl C {
    pub fn go(&self) {}
}

pub mod go {
    pub fn go() {}
}

#[cfg(test)]
mod tests {
    pub fn go() {}
}

pub mod outer {
    pub fn outer() {}
}
