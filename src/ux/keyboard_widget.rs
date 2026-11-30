use egui::{Color32, Pos2, Rect, Scene, Stroke, Ui, Vec2, vec2};
use crate::{key_output_collection::KeyOutputMap, keyboard_layout::*, keys::Key,};

pub struct KeyboardWidget{
    
}

impl KeyboardWidget {
    pub fn render(ui: &mut Ui, keyboard_layout: &KeyboardLayout, scene_rect: &mut egui::Rect) {
        ui.label(format!("Keyboard Layout {}", keyboard_layout.metadata));
        
        let mut render_rect = ui.max_rect();
        render_rect.set_top(render_rect.top() + render_rect.height() - ui.available_height());

        let keyboard_rect: egui::Rect = keyboard_layout.get_rect().into();
        let keylist = keyboard_layout.clone().to_keylist();

        let vertical_scale = render_rect.height() / keyboard_rect.height();
        let horizontal_scale = render_rect.width() / keyboard_rect.width();
        let keyboard_scale = vec2(horizontal_scale,vertical_scale, );
        let keyboard_rect = keyboard_rect.scale_from_center2(keyboard_scale);
        if scene_rect.area() == 0.0{
            *scene_rect = keyboard_rect.clone().scale_from_center2(Vec2 { x: 1.1, y: 1.1 });
        }
        Scene::new()
        .zoom_range(0.75..=5.)
        .show(ui, scene_rect, |ui|{
            
            // let painter = ui.painter();
            // painter.rect(keyboard_rect, 0, Color32::TRANSPARENT, Stroke::new(2., Color32::BLUE), egui::StrokeKind::Middle);
            for key in keylist.keylist {
                draw_key(&key, Vec2::splat(keyboard_scale.x), Vec2 { x: (render_rect.width() - horizontal_scale )/ -2., y: (render_rect.height() - vertical_scale) / -2. }, ui);
            }
        });
    }
}

fn draw_key(key: &Key, scale: Vec2, offset: Vec2, ui: &mut Ui) -> (u16, geometry::Rect) {
    let painter = ui.painter();
    let color = match key.key_output_maps.clone().pop().unwrap().key_output{
        key_output_collection::KeyOutput::Single(key_output_type) => match  key_output_type {
            key_output_collection::KeyOutputType::TextOutputKey(_) => Color32::WHITE,
            key_output_collection::KeyOutputType::ModifierKey { modifier_index: _, labels: _ } => Color32::BLUE,
            key_output_collection::KeyOutputType::ActionKey(_) => Color32::RED,
        },
        key_output_collection::KeyOutput::Locktype(_) => Color32::PURPLE,
    };
    let switch_rect = key.switch_map.rect.scale_points(scale.into()).offset(offset.into());
    painter.rect(switch_rect.into(), 2., color, Stroke::new(2., Color32::BLACK), egui::StrokeKind::Inside);
    (key.switch_map.switch_id, switch_rect)
}

impl From<Vec2> for geometry::Point {
    fn from(vec2: Vec2) -> Self {
        geometry::Point::new(vec2.x, vec2.y)
    }
} 
