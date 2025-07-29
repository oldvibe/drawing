pub mod geometrical_shapes {
    pub trait PixelColor {}

    pub trait DrawTarget<Color> {
        type Error;

        fn draw_pixel(&mut self, x: i32, y: i32, color: Color) -> Result<(), Self::Error>;
    }

    pub trait Drawable {
        type Color: PixelColor;
        type Output;

        // here for draw method .......
        fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
            where D: DrawTarget<Self::Color>;

        // here for color method  ......
        fn color<D>(&self) -> Self::Color;
    }

    pub trait Displayable {
        // here for method display .........
        fn display<D>(&self, target: &mut D) where D: core::fmt::Write;
    }
}
