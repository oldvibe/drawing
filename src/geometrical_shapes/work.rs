use crate::geometrical_shapes::{ Drawable, DrawTarget };
use raster::Color;
use rand::Rng;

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
        Color::rgb(200, 50, 0)
    }

    fn draw_with_color<D>(
        &self,
        target: &mut D,
        color: &Self::Color
    ) -> Result<Self::Output, D::Error>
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
        Color::rgb(0, 0, 255)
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

// #[derive(Debug, Clone, Copy)]
// pub struct Circle {
//     center: Point,
//     radius: i32,
// }

// impl Circle {
//     /*********** New ************/
//     pub fn new(a: &Point, new: i32) {
//         Circle {
//             center: *a,
//             radius: *new,
//         }
//     }
//     /*********** Random ************/
//     fn random() -> Self {
//         let mut rng = rand::thread_rng();
//         Circle {
//             center: Point::random(),
//             radius: rng.gen(),
//         }
//     }

//     impl Drawable for Circle {
//         type Color = Color;
//         type Output = ();


//         fn color(&self) -> Self::Color {
//             Color::rgb(115, 0, 83)
//         }

//         fn draw_with_color<D>(&self, target: &mut D, color: &Self::Color) -> Result<Self::Output, D::Error>
//             where D: DrawTarget<Self::Color>
    
//             // let (x , y) =  get_circle_points();
//             Point::new();


//     }
// }

impl crate::geometrical_shapes::PixelColor for Color {}
