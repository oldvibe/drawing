mod geometrical_shapes;

use geometrical_shapes as gs;
use gs::{Displayable, Drawable};
use raster::Color;
use raster::Image;
use crate::geometrical_shapes::DrawTarget;

impl DrawTarget<Color> for Image {
    type Error = raster::error::RasterError;

    fn draw_pixel(&mut self, x: i32, y: i32, color: Color) -> Result<(), Self::Error> {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color)
        } else {
            Ok(())
        }
    }
}

fn main() {
    let mut image = Image::blank(1000, 1000);

    gs::Line::random(image.width, image.height).draw(&mut image);

    gs::Point::random(image.width, image.height).draw(&mut image);

    // image.display();

    // let rectangle = gs::Rectangle::new(&gs::Point::new(150, 150), &gs::Point::new(50, 50));
    // rectangle.draw(&mut image);

    // let triangle = gs::Triangle::new (
    //         &gs::Point::new(500, 500),
    //         &gs::Point::new(250, 700),
    //         &gs::Point::new(700, 800),
    // );
    // triangle.draw(&mut image);

    // for _ in 1..50 {
    //     gs::Circle::random(image.width, image.height).draw(&mut image);
    // }

    raster::save(&image, "image.png").unwrap();
}

impl Displayable for Image {
    fn display<D>(&self, _target: &mut D)
    where
        D: std::fmt::Write,
    {
        raster::save(self, "displayed_image.png").unwrap();
        println!("Image displayed (saved as displayed_image.png)");
    }
}
