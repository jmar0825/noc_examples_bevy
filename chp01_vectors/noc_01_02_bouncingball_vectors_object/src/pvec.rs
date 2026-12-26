use std::ops::{Add, Mul, Sub};

#[derive(Copy, Clone)]
pub struct PVec2<T: Num> {
    pub x: T,
    pub y: T,
}

impl<T: Num> PVec2<T> {
    pub fn new(x: T, y: T) -> Self {
        PVec2::<T> { x, y }
    }
}

impl<T: Num> Add for PVec2<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl<T: Num> Mul<T> for PVec2<T> {
    type Output = Self;
    fn mul(self, rhs: T) -> Self {
        Self {
            x: self.x * rhs.clone(),
            y: self.y * rhs.clone(),
        }
    }
}

pub trait Num: PartialEq + NumOps + Sized + Copy + Clone {}

pub trait NumOps<Rhs = Self, Output = Self>:
    Add<Rhs, Output = Output> + Sub<Rhs, Output = Output> + Mul<Rhs, Output = Output>
{
}

impl NumOps for f32 {}
impl Num for f32 {}

impl NumOps for f64 {}
impl Num for f64 {}

impl NumOps for i32 {}
impl Num for i32 {}

impl NumOps for i64 {}
impl Num for i64 {}

impl NumOps for u32 {}
impl Num for u32 {}

impl NumOps for u64 {}
impl Num for u64 {}
