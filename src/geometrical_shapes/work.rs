use crate::geometrical_shapes::{Drawable, DrawTarget};
use raster::Color;
use rand::Rng;

/******************************************** [POINT] *************************************************************************************/
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    /*********** New ************/
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    /*********** Random ************/
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        Point {
            x: rng.gen_range(0..width),
            y: rng.gen_range(0..height),
        }
    }
}

impl Drawable for Point {
    type Color = Color;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        target.draw_pixel(self.x, self.y, self.color::<D>())?;
        Ok(())
    }

    fn color<D>(&self) -> Self::Color {
        Color::rgb(255, 0, 0)
    }
}

/********************************************** [LINE] ***********************************************************************************/

#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub p1: Point,
    pub p2: Point,
}

impl Line {
    /*********** New ************/
    pub fn new(a: &Point, b: &Point) -> Self {
        Line {
            p1: *a,
            p2: *b,
        }
    }

    /*********** Random ************/
    pub fn random(width: i32, height: i32) -> Self {
        Line {
            p1: Point::random(width, height),
            p2: Point::random(width, height),
        }
    }

    // Bresenham's line algorithm
    fn get_line_points(&self) -> Vec<Point> {
        let mut points = Vec::new();
        let mut x0 = self.p1.x;
        let mut y0 = self.p1.y;
        let x1 = self.p2.x;
        let y1 = self.p2.y;

        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            points.push(Point::new(x0, y0));
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
        points
    }
}

impl Drawable for Line {
    type Color = Color;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let points = self.get_line_points();
        for point in points {
            target.draw_pixel(point.x, point.y, self.color::<D>())?;
        }
        Ok(())
    }

    fn color<D>(&self) -> Self::Color {
        Color::rgb(0, 255, 0)
    }
}

/******************************************** [TRIANGLE] *************************************************************************************/

pub struct Triangle {
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
}

impl Triangle {

   /*********** New ************/
    pub fn new(a: &Point, b: &Point, c: &Point) -> Self {
        Triangle {
            p1: *a,
            p2: *b,
            p3: *c,
        }
    }
}

impl Drawable for Triangle {
    type Color = Color;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let line1 = Line::new(&self.p1, &self.p2);
        let line2 = Line::new(&self.p2, &self.p3);
        let line3 = Line::new(&self.p3, &self.p1);

        line1.draw(target)?;
        line2.draw(target)?;
        line3.draw(target)?;

        Ok(())
    }

    fn color<D>(&self) -> Self::Color {
        Color::rgb(0, 0, 255)
    }
}


// /*********************************************** [RECTANGLE] **********************************************************************************/
pub struct Rectangle {
    p1: Point,
    p2: Point,
}

impl Rectangle {
    /*********** New ************/
    pub fn new(a: &Point, b: &Point) -> Self {
        Rectangle {
            p1: *a,
            p2: *b,
        }
    }

    // /*********** rectangle algo  ************/
    fn get_rectangle_points(&self) -> (i32, i32, i32, i32) {
        let x0 = self.p1.x;
        let y0 = self.p1.y;
        let x1 = self.p2.x;
        let y1 = self.p2.y;
        (x0, y0, x1, y1)
    }
}

impl Drawable for Rectangle {
    type Color = Color;
    type Output = ();

    fn draw<D>(&self, target: &mut D) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let (x0, y0, x1, y1) = self.get_rectangle_points();
        Line::new(&Point::new(x0, y0), &Point::new(x0, y1)).draw(target);
        Line::new(&Point::new(x0, y0), &Point::new(x1, y0)).draw(target);
        Line::new(&Point::new(x1, y1), &Point::new(x0, y1)).draw(target);
        Line::new(&Point::new(x1, y1), &Point::new(x1, y0)).draw(target);
        // for point in points {
        //     target.draw_pixel(point.x, point.y, self.color::<D>())?;
        // }
        Ok(())
    }

    fn color<D>(&self) -> Self::Color {
        Color::rgb(0, 0, 255)
    }
}

/*********************************************************************************************************************************/

// Implement PixelColor for raster::Color so it can be used as the Color type in Drawable
impl crate::geometrical_shapes::PixelColor for Color {}