use raster::Color;
use raster::Image;

pub trait PixelColor {}

pub trait DrawTarget<Color> {
    fn draw_pixel(&mut self, x: i32, y: i32, color: &Color);
}

pub trait Drawable {
    type Color: PixelColor;
    type Output;

    fn draw(&self, target: &mut Image) {
        self.draw_with_color(target, &self.color())
    }

    fn draw_with_color(&self, target: &mut Image, color: &Self::Color);

    fn color(&self) -> Self::Color;
}

pub trait Displayable {
    fn display(&mut self, x: i32, y: i32, color: Color);
}

mod work;
pub use self::work::*;