use crate::geometrical_shapes::{ Drawable, DrawTarget };
use raster::Color;
use rand::Rng;
use rand::thread_rng;

/******************************************** [POINT] *************************************************************************************/
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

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

    fn draw_with_color<D>(
        &self,
        target: &mut D,
        color: &Self::Color
    ) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        target.draw_pixel(self.x, self.y, color)?;
        Ok(())
    }

    fn color(&self) -> Self::Color {
        Color::rgba(241, 255, 38, 1)
    }
}

/********************************************** [LINE] ***********************************************************************************/

#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub p1: Point,
    pub p2: Point,
}

impl Line {
    pub fn new(a: &Point, b: &Point) -> Self {
        Line {
            p1: *a,
            p2: *b,
        }
    }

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

    fn color(&self) -> Self::Color {
        Color::rgb(240, 200, 0)
    }

    fn draw_with_color<D>(
        &self,
        target: &mut D,
        color: &Self::Color
    ) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let points = self.get_line_points();
        for point in points {
            target.draw_pixel(point.x, point.y, color)?;
        }
        Ok(())
    }
}

/******************************************** [TRIANGLE] *************************************************************************************/

pub struct Triangle {
    pub p1: Point,
    pub p2: Point,
    pub p3: Point,
}

impl Triangle {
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

    fn color(&self) -> Self::Color {
        Color::rgb(255, 255, 255)
    }

    fn draw_with_color<D>(&self,target: &mut D,color: &Self::Color) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let line1 = Line::new(&self.p1, &self.p2);
        let line2 = Line::new(&self.p2, &self.p3);
        let line3 = Line::new(&self.p3, &self.p1);

        line1.draw_with_color(target, color)?;
        line2.draw_with_color(target, color)?;
        line3.draw_with_color(target, color)?;

        Ok(())
    }
}

/*********************************************** [RECTANGLE] **********************************************************************************/
pub struct Rectangle {
    p1: Point,
    p2: Point,
}

impl Rectangle {
    pub fn new(a: &Point, b: &Point) -> Self {
        Rectangle {
            p1: *a,
            p2: *b,
        }
    }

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

    fn color(&self) -> Self::Color {
        Color::rgb(255, 255, 255)
    }

    fn draw_with_color<D>(&self, target: &mut D, color: &Self::Color) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let (x0, y0, x1, y1) = self.get_rectangle_points();

        Line::new(&Point::new(x0, y0), &Point::new(x0, y1)).draw_with_color(target, color)?;
        Line::new(&Point::new(x0, y0), &Point::new(x1, y0)).draw_with_color(target, color)?;
        Line::new(&Point::new(x1, y1), &Point::new(x0, y1)).draw_with_color(target, color)?;
        Line::new(&Point::new(x1, y1), &Point::new(x1, y0)).draw_with_color(target, color)?;

        Ok(())
    }
}


#[derive(Debug, Clone, Copy)]
pub struct Circle {
    center: Point,
    radius: i32,
}

impl Circle {
    /*********** New ************/
    pub fn new(center: &Point, radius: i32) -> Self {
        Circle {
            center: *center,
            radius,
        }
    }

    /*********** Random ************/
    pub fn random(width: i32, height: i32) -> Self {
        let mut rng = rand::thread_rng();
        let max_radius = (width.min(height) / 4).max(10); // Reasonable max radius
        Circle {
            center: Point::random(width, height),
            radius: rng.gen_range(10..=max_radius),
        }
    }

    // Bresenham's circle algorithm
    fn get_circle_points(&self) -> Vec<Point> {
        let mut points = Vec::new();
        let xc = self.center.x;
        let yc = self.center.y;
        let r = self.radius;
        
        let mut x = 0;
        let mut y = r;
        let mut p = 1 - r;

        let mut add_symmetric_points = |px: i32, py: i32| {
            points.push(Point::new(xc + px, yc + py));
            points.push(Point::new(xc - px, yc + py));
            points.push(Point::new(xc + px, yc - py));
            points.push(Point::new(xc - px, yc - py));
            points.push(Point::new(xc + py, yc + px));
            points.push(Point::new(xc - py, yc + px));
            points.push(Point::new(xc + py, yc - px));
            points.push(Point::new(xc - py, yc - px));
        };

        add_symmetric_points(x, y);

        while x < y {
            x += 1;
            if p < 0 {
                p += 2 * x + 1;
            } else {
                y -= 1;
                p += 2 * x - 2 * y + 1;
            }
            add_symmetric_points(x, y);
        }
        
        points
    }
}

impl Drawable for Circle {
    type Color = Color;
    type Output = ();

    fn color(&self) -> Self::Color {
        let mut rng = rand::thread_rng();
        Color::rgb(rng.gen_range(0..=255), rng.gen_range(0..=255),rng.gen_range(0..=255))
    }

    fn draw_with_color<D>(&self, target: &mut D, color: &Self::Color) -> Result<Self::Output, D::Error>
        where D: DrawTarget<Self::Color>
    {
        let points = self.get_circle_points();
        for point in points {
            target.draw_pixel(point.x, point.y, color)?;
        }
        Ok(())
    }
}
impl crate::geometrical_shapes::PixelColor for Color {}

impl crate::geometrical_shapes::DrawTarget<raster::Color> for raster::Image {
    type Error = raster::error::RasterError;

    fn draw_pixel(&mut self, x: i32, y: i32, color: &raster::Color) -> Result<(), Self::Error> {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.set_pixel(x, y, color.clone())
        } else {
            Ok(())
        }
    }
}
