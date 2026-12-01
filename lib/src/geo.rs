use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy, Hash, Default, PartialEq, PartialOrd, Eq, Ord)]
pub struct Vector {
    pub x: i64,
    pub y: i64,
}

impl Vector {
    pub fn new(x: impl Into<i64>, y: impl Into<i64>) -> Self {
        Self {
            x: x.into(),
            y: y.into(),
        }
    }
}

impl Add<Vector> for Vector {
    type Output = Vector;

    fn add(self, rhs: Vector) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub<Vector> for Vector {
    type Output = Vector;

    fn sub(self, rhs: Vector) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl<I: Into<i64>> Mul<I> for Vector {
    type Output = Vector;

    fn mul(self, rhs: I) -> Self::Output {
        let factor = rhs.into();
        Vector {
            x: self.x * factor,
            y: self.y * factor,
        }
    }
}

impl<I: Into<i64>> Div<I> for Vector {
    type Output = Vector;

    fn div(self, rhs: I) -> Self::Output {
        let i = rhs.into();
        Vector {
            x: self.x / i,
            y: self.y / i,
        }
    }
}
