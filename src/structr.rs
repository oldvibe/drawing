/******************************************** [POINT] *************************************************************************************/

#[derive(Debug, Clone, Copy)]
pub struct Point  {
    pub x : i32,
    pub y : i32
}

impl Point {

    /*********** New ************/
    pub fn new(a : &Point, b : &Point) -> Self {
        Point {
            x : *a,
            y : *b,
        }
    }

    /*********** Random ************/
    fn random() -> Self {
        let mut rng = rand::thread_rng();
        Point {
            x: rng.gen(),
            y: rng.gen(),
        }
    }
}

/********************************************** [LINE] ***********************************************************************************/

#[derive(Debug, Clone, Copy)]
pub struct Line  {
    pub p1 : Point,
    pub p2 : Point
}

impl Line {
    /*********** New ************/
    pub fn new(a : &Point, b : &Point) -> Self {
        Line {
            p1 : *a,
            p2 : *b,
        }
    }

    /*********** Random ************/
    fn random() -> Self {
        Line {
            start: Point::random(),
            end: Point::random(),
        }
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

/*********************************************** [RECTANGLE] **********************************************************************************/
pub struct Rectangle  {
    p1 : Point,
    p2 : Point
}

impl Rectangle {

   /*********** New ************/
    pub fn new(a: &Point, b: &Point) -> Self {
        Rectangle {
            p1 : *a,
            p2 : *b,
        }
    }
}

/************************************************** [CIRCLE] *******************************************************************************/

#[derive(Debug, Clone, Copy)]
pub struct Circle  {
    center : Point,
    radius :  i32
}

impl Circle {

   /*********** New ************/
    pub fn new(a : &Point, new : i32) {
        Circle {
            center : *a,
            radius : *new,
        }
    }
    /*********** Random ************/
    fn random() -> Self {
        let mut rng = rand::thread_rng();
        Circle {
            center: Point::random(),
            radius: rng.gen(),
        }
    }
}

/*********************************************************************************************************************************/
