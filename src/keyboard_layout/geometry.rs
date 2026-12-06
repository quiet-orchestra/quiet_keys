use num_traits::{Euclid, Float, FloatConst, One};
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Angle<T> {
    Degrees(T),
    Radians(T),
    Turns(T),
}

impl<T: Float + FloatConst + Euclid + Copy> Default for Angle<T> {
    fn default() -> Self {
        Self::Radians(T::zero())
    }
}

impl<T: Float + FloatConst + Euclid + Copy> Angle<T> {
    //Convert between angle types
    pub fn to_radians(self) -> Self {
        Self::Radians(self.in_radians())
    }

    pub fn to_degrees(self) -> Self {
        Self::Degrees(self.in_degrees())
    }

    pub fn to_turns(self) -> Self {
        Self::Turns(self.in_turns())
    }

    //Convert the value between angle types
    pub fn in_radians(self) -> T {
        match self {
            Self::Degrees(v) => v * T::PI() / T::from(180.).unwrap(),
            Self::Radians(v) => v,
            Self::Turns(v) => v * T::TAU(),
        }
    }
    
    pub fn in_degrees(self) -> T {
        match self {
            Self::Degrees(v) => v,
            Self::Radians(v) => v * T::from(180.).unwrap() * T::FRAC_1_PI(),
            Self::Turns(v) => v * T::from(360.).unwrap(),
        }
    }
    
    pub fn in_turns(self) -> T {
        match self {
            Self::Degrees(v) => v * T::from(1./360.).unwrap(),
            Self::Radians(v) => v * T::one() / T::TAU(),
            Self::Turns(v) => v,
        }
    }

    pub fn wrapped(self) -> Self{
        match self {
            Self::Degrees(v) => Self::Degrees(v.rem_euclid(&T::from(360.0).unwrap())),
            Self::Radians(v) => Self::Radians(v.rem_euclid(&T::TAU())),
            Self::Turns(v) => Self::Turns(v.rem_euclid(&T::one())),
        }
    }

    pub fn add(&mut self, angle: Angle<T>) -> Angle<T> {
        match self {
            Self::Degrees(v) => *v =  *v + angle.in_degrees(),
            Self::Radians(v) => *v = *v + angle.in_radians(),
            Self::Turns(v) => *v =  *v + angle.in_turns(),
        }
        *self
    }

        pub fn multiply(&mut self, operand: T) -> Angle<T> {
        match self {
            Self::Degrees(v) => *v =  *v * operand,
            Self::Radians(v) => *v = *v * operand,
            Self::Turns(v) => *v =  *v * operand,
        }
        *self
    }

    //Trig ratios
    pub fn sin(self) -> T {
        self.in_radians().sin()
    }
    
    pub fn cos(self) -> T {
        self.in_radians().cos()
    }
    
    pub fn tan(self) -> T {
        self.in_radians().tan()
    }

    pub fn sinh(self) -> T {
        self.in_radians().sinh()
    }

    pub fn cosh(self) -> T {
        self.in_radians().cosh()
    }

    pub fn tanh(self) -> T {
        self.in_radians().tanh()
    }

    //Trig angles
    pub fn asin(v: T) -> Self {
        Self::Radians(v.asin())
    }

    pub fn acos(v: T) -> Self {
        Self::Radians(v.acos())
    }

    pub fn atan(v: T) -> Self {
        Self::Radians(v.atan())
    }

    pub fn atan2(y: T, v: T) -> Self {
        Self::Radians(y.atan2(v))
    }

    pub fn asinh(v: T) -> Self {
        Self::Radians(v.asinh())
    }    
    
    pub fn acosh(v: T) -> Self {
        Self::Radians(v.acosh())
    }

    pub fn atanh(v: T) -> Self {
        Self::Radians(v.atanh())
    }
    
}

pub fn angle_is_zero(angle: &Angle<f32>) -> bool {
    angle.in_turns() == 0.
}

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    #[serde(skip_serializing_if = "is_one")]
    pub width: f32,
    #[serde(skip_serializing_if = "is_one")]
    pub height: f32,
}

impl Default for Rect {
    fn default() -> Self {
        Rect {x: 0., y: 0., width: 1., height: 1.}
    }
}

impl Rect {
    pub fn new(point_one: Point, point_two: Point) -> Rect {
        Rect { x: point_one.x, y: point_one.y, width: point_two.x - point_one.x, height: point_two.y - point_one.y }
    }

    pub fn zero() -> Rect {
        Rect { x: 0., y: 0., width: 0., height: 0. }
    }

    pub fn within_rect(&self, point: Point) -> bool {
        point.x > self.x && 
        point.x < self.x2() &&
        point.y > self.y &&
        point.y < self.y2()
    }

    pub fn scale_points(self, scale: Point) -> Self{
        let points = self.get_points();
        Self::new(points.0.scale(scale), points.1.scale(scale))
    }

    // pub fn scale_from_points(self, scale: Point, origin: Point, destination: Point) -> Self{
    //     let points = self.get_points();
    //     Self::new(points.0.scale(scale), points.1.scale(scale))
    // }

    pub fn offset(self, offset: Point) -> Self {
        Rect { 
            x: self.x + offset.x,
            y: self.y + offset.y, 
            width: self.width, 
            height: self.height 
        }
    }

    pub fn x2(&self) -> f32{
        self.x + self.width
    }

    pub fn y2(&self) -> f32{
        self.y + self.height
    }

    pub fn get_top_left(&self) -> Point{
        Point { x: self.x, y: self.y }
    }

    pub fn get_top_right(&self) -> Point{
        Point { x: self.x2(), y: self.y }
    }

    pub fn get_bottom_left(&self) -> Point{
        Point { x: self.x, y: self.y2() }
    }

    pub fn get_bottom_right(&self) -> Point{
        Point { x: self.x2(), y: self.y2() }
    }

    pub fn get_center(&self) -> Point{
        Point { x: self.x + (self.width / 2.) , y: self.y + (self.height / 2.)}
    }

    pub fn resize_from_center(self, width_scale: f32, height_scale: f32) -> Self {
        let center = self.get_center();
        let Rect { x: _, y: _, width, height } = self;

        let width = width * width_scale;
        let height = height * height_scale;

        let x = center.x - (width / 2.);
        let y: f32 = center.y - (height / 2.);
        return Rect { x, y, width, height };
    }

    pub fn get_points(&self) -> (Point,Point) {
        (
            Point{
                x: self.x, 
                y: self.y,
            },
            Point{
                x: self.x2(), 
                y: self.y2(),
            },
        )
    }

    pub fn scale(self, width_scale: f32, height_scale: f32) -> Self {
        let Rect { x, y, width, height } = self;

        let width = width * width_scale;
        let height = height * height_scale;

        let x = x * width_scale;
        let y: f32 = y * height_scale;
        return Rect { x, y, width, height };
    }

}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}
impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Point {x, y}
    }
    pub fn scale(self, scale: Point) -> Self {
        Point { x: self.x * scale.x, y: self.y * scale.y }
    }
}

fn is_one<T: One + PartialEq>(value: &T) -> bool {
    value.is_one()
}