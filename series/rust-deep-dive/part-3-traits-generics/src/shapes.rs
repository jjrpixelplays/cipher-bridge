//! Static dispatch (generics) vs dynamic dispatch (dyn Trait).
pub trait Shape {
    fn area(&self) -> f64;
    /// Default method: every Shape gets it for free.
    fn describe(&self) -> String {
        format!("shape with area {:.2}", self.area())
    }
}

pub struct Circle(pub f64);
pub struct Square(pub f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
}
impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

/// Monomorphised: one copy per T, calls can be inlined.
pub fn total_static<T: Shape>(shapes: &[T]) -> f64 {
    shapes.iter().map(Shape::area).sum()
}

/// One copy for all types: each call goes through a vtable.
pub fn total_dyn(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

/// Blanket impl: every Shape inside a Box is a Shape too.
impl<T: Shape + ?Sized> Shape for Box<T> {
    fn area(&self) -> f64 {
        (**self).area()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_dispatch_styles_agree() {
        let sq = [Square(2.0), Square(3.0)];
        let boxed: Vec<Box<dyn Shape>> =
            vec![Box::new(Square(2.0)), Box::new(Square(3.0))];
        assert_eq!(total_static(&sq), 13.0);
        assert_eq!(total_dyn(&boxed), 13.0);
        assert_eq!(total_static(&boxed), 13.0); // via the blanket impl
        assert_eq!(Circle(1.0).describe(), "shape with area 3.14");
    }
}
