#![warn(clippy::all, rust_2018_idioms)]

mod app;
pub use app::QuietKeysApp;

mod keyboard_layout;
pub use keyboard_layout::*;

mod ux;
pub use ux::*;

impl From<geometry::Rect> for egui::Rect {
    fn from(rect: geometry::Rect) -> Self {
        let point_a = rect.get_top_left().into();
        let point_b = rect.get_bottom_right().into();
        egui::Rect::from_two_pos(point_a, point_b)
    }
}

impl From<geometry::Point> for egui::Pos2 {
    fn from(point: geometry::Point) -> Self {
        egui::Pos2{x: point.x, y: point.y}
    }
}

impl From<egui::Pos2> for geometry::Point {
    fn from(point: egui::Pos2) -> Self {
        geometry::Point{x: point.x, y: point.y}
    }
}

pub const REF_HEIGHT: f32 = 640.;