pub trait PixelColor {}

pub trait DrawTarget<Color> {
    type Error;

    fn draw_pixel(&mut self, x: i32, y: i32, color: &Color) -> Result<(), Self::Error>;
}

pub trait Drawable {
    type Color: PixelColor;
    type Output;

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        self.draw_with_color(target, &self.color())
    }

    fn draw_with_color<D>(&self, target: &mut D, color: &Self::Color) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>;

    fn color(&self) -> Self::Color;
}

pub trait Displayable {
    fn display<D>(&self, target: &mut D) where D: core::fmt::Write;
}

mod work;
pub use self::work::{Line, Point, Triangle, Rectangle, Circle};