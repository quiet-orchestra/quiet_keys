use egui::Color32;

pub mod top_ribbon;
pub mod keyboard_widget;
pub mod key_editor;
pub mod search;

pub struct RegionMaker{
    region_corner_radius: f32,
    region_padding: f32,
    content_corner_radius: f32,
    content_padding: f32,
    region_spacing: f32,
}

impl RegionMaker {
    pub fn new(x_scale: f32, y_scale: f32) -> RegionMaker {
        RegionMaker { 
            region_corner_radius: REGION_CORNER_RADIUS_RATIO * y_scale, 
            region_padding: REGION_PADDING_RATIO * y_scale, 
            content_corner_radius: CONTENT_CORNER_RADIUS_RATIO * y_scale, 
            content_padding: CONTENT_PADDING_RATIO * y_scale,
            region_spacing: PANEL_SPACING * x_scale,
        }
    }
    pub fn padding_width(&self) -> f32 {
        (self.region_padding + self.content_padding) * 2.
    } 

    pub fn spacing(&self) -> f32 {
        self.region_spacing
    }

    pub fn render_region(
    &mut self,
    rect: egui::Rect,
    color: RegionColor,
    ui: &mut egui::Ui,
    content:  impl FnOnce(&mut egui::Ui)){
        
        let region = egui::Frame::new()//Region
        .show(ui, |ui|{
            ui.set_min_size(rect.size());
            ui.set_max_size(rect.size());
            let (background_color, content_color) = Self::color_map(color, ui);
            let frame = egui::Frame::new()//background
            .fill(background_color)
            .corner_radius(self.region_corner_radius)
            .inner_margin(self.region_padding)
            .outer_margin(self.region_spacing);
            frame
            .show(ui, |ui|{
                egui::Frame::new()//content frame
                .fill(content_color)
                .corner_radius(self.content_corner_radius)
                .inner_margin(self.content_padding)
                .shadow(DROP_SHADOW)
                .show(ui, |ui| {
                    content(ui);
                    ui.take_available_space();
                });
            });
        });

        if cfg!(debug_assertions) {
            let region_painter = ui.layer_painter(egui::LayerId { order: egui::Order::Debug, id: egui::Id::unique("Region Painter".to_owned()) });
            region_painter.debug_rect(
                region.response.rect,
                egui::Color32::DEBUG_COLOR,
                " ",
            );
        }
    }

    fn color_map(color: RegionColor, ui: &mut egui::Ui) -> (Color32,Color32){
        if ui.ctx().theme() == egui::Theme::Light{
            match color {
                RegionColor::BubbleGum => (Color32::from_rgb(190, 140, 180), Color32::from_rgb(200, 160, 200)),
                RegionColor::Beige => (Color32::from_rgb(190, 180, 140), Color32::from_rgb(200, 200, 160)),
                RegionColor::Celeste => (Color32::from_rgb(140, 180, 190), Color32::from_rgb(160, 200, 200)),
            }
        }
        else {
            match color {
                RegionColor::BubbleGum => (Color32::from_rgb(100, 50, 90), Color32::from_rgb(110, 70, 110)),
                RegionColor::Beige => (Color32::from_rgb(100, 90, 50), Color32::from_rgb(110, 110, 70)),
                RegionColor::Celeste => (Color32::from_rgb(50, 90, 100), Color32::from_rgb(70, 120, 110)),
            }
        }

    }
}

pub enum RegionColor {
    BubbleGum,
    Beige,
    Celeste,
}

const DROP_SHADOW: egui::Shadow = egui::Shadow {
        offset: [0, 4],
        blur: 8,
        spread: 0,
        color: egui::Color32::from_black_alpha(80),
};

const REGION_CORNER_RADIUS_RATIO: f32 = 6.;
const REGION_PADDING_RATIO: f32 = 12.;
const CONTENT_CORNER_RADIUS_RATIO: f32 = 3.;
const CONTENT_PADDING_RATIO: f32 = 2.;
pub const PANEL_SPACING: f32 = 1.;