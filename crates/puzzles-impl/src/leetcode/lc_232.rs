//! 232. Implement Queue using Stacks

use super::*;

struct MyQueue1 {
    a: Vec<i32>,
    b: Vec<i32>,
}

impl MyQueue1 {
    fn new() -> Self {
        Self {
            a: Vec::new(),
            b: Vec::new(),
        }
    }

    fn push(&mut self, x: i32) {
        while let Some(n) = self.a.pop() {
            self.b.push(n);
        }
        self.b.push(x);
    }

    fn pop(&mut self) -> i32 {
        while let Some(n) = self.b.pop() {
            self.a.push(n);
        }
        self.a.pop().unwrap()
    }

    fn peek(&mut self) -> i32 {
        while let Some(n) = self.b.pop() {
            self.a.push(n);
        }
        self.a[self.a.len() - 1]
    }

    fn empty(&self) -> bool {
        self.a.len() + self.b.len() == 0
    }
}
