use egui::{Align2, Color32, FontId, Pos2, Rect, Scene, Stroke, Ui, Vec2, vec2};
use crate::{firmware_collection::FIRMWARE_LAYER_LIMIT, key_output, key_output_collection::*, keyboard_layout::*, keys::{Key, KeyList}, labels::Label as KeyLabel, physical_collection::SwitchMap};

pub struct KeyboardWidget{
    
}

impl KeyboardWidget {
    pub fn render(ui: &mut Ui, keyboard_layout: &KeyboardLayout, switch_selected: &mut Option<u16>, scene_rect: &mut egui::Rect) {
        ui.label(format!("Keyboard Layout {}", keyboard_layout.metadata));
        if let Some(current_switch) = switch_selected {
            ui.add(egui::Slider::new(current_switch, 0..=10).text("value"));
            if ui.button("Click to deselect").clicked() {
                *switch_selected = None;
            }
        }
        else {
            if ui.button("Click to select").clicked() {
                *switch_selected = Some(1);
            }
        }

        
        let mut render_rect = ui.max_rect();
        render_rect.set_top(render_rect.top() + render_rect.height() - ui.available_height());

        let keyboard_rect: egui::Rect = keyboard_layout.get_rect().into();
        let keylist = keyboard_layout.to_keylist();
      
        if scene_rect.area() == 0.0{
            *scene_rect = keyboard_rect.clone().scale_from_center2(Vec2 { x: 1.1, y: 1.1 });
        }
        Scene::new()
        .zoom_range(0.75..=5.)
        .show(ui, scene_rect, |ui|{
            let keyboard_container = KeyboardContatiner::build_from_keylist(keylist, keyboard_rect, render_rect);
            let painter = ui.painter();
            painter.rect(render_rect, 0, Color32::TRANSPARENT, Stroke::new(2., Color32::BLUE), egui::StrokeKind::Outside);
            keyboard_container.render(0,ui);


        });
    }
}

impl From<Vec2> for geometry::Point {
    fn from(vec2: Vec2) -> Self {
        geometry::Point::new(vec2.x, vec2.y)
    }
} 

#[derive(Clone, Debug)]
struct KeyboardContatiner{
    render_rect: Rect,
    keyboard_rect: Rect,
    keys: Vec<KeyContatiner>,
}

impl KeyboardContatiner {
    fn new(
        render_rect: Rect,
        keyboard_rect: Rect,
    ) -> Self {
        KeyboardContatiner { 
            render_rect, 
            keyboard_rect,
            keys: Vec::new(),
        }
    }

    fn get_scale(&self) -> Vec2 {
        let (render_rect, keyboard_rect) = (self.render_rect, self.keyboard_rect);
        let vertical_scale = render_rect.height() / keyboard_rect.height();
        let horizontal_scale = render_rect.width() / keyboard_rect.width();

        Vec2 { x: horizontal_scale, y: vertical_scale }
    } 

    fn render(&self, layer: usize, ui: &mut Ui){
        for key_contatiner in &self.keys {
            key_contatiner.render(layer, ui);
        }
    }

        
    fn build_from_keylist(keylist: KeyList, keyboard_rect: Rect, render_rect: Rect) -> Self {
        let mut keyboard_container = Self { render_rect, keyboard_rect, keys: Vec::new() };
        keyboard_container.keys = KeyContatiner::from_keylist(keylist.keylist, keyboard_container.get_scale());
        keyboard_container
    }
}

// const LEGEND_LIMIT: usize = 12;
#[derive(Clone, Debug)]
struct KeyContatiner {
    id: u16,
    rect: Rect,
    labels: [Vec<KeyLabel>;FIRMWARE_LAYER_LIMIT]

}

impl KeyContatiner {
    fn from_keylist(key_list: Vec<Key>, scale: Vec2) -> Vec<Self> {
        let mut key_containter_list = Vec::new();
        for key in key_list {
            let mut labels = [const { Vec::new() };FIRMWARE_LAYER_LIMIT];
            for layer_id in 0..FIRMWARE_LAYER_LIMIT {
                if let Some((_, key_output_map)) = &key.hid_keycode_key_output_map_pairs[layer_id] {
                    labels[layer_id] = key_output_map.get_position_labels();
                }
            }
            key_containter_list.push(
                KeyContatiner { 
                    id: key.switch_map.switch_id, 
                    rect: key.switch_map.rect.scale(scale.x, scale.y).into(), 
                    labels
                }
            );
        }
        key_containter_list
    }

    fn render(&self, layer_id: usize, ui: &mut Ui){
        let painter = ui.painter();
        let rect = self.rect;
        painter.rect(rect, 4., Color32::WHITE, Stroke::new(2., Color32::BLACK), egui::StrokeKind::Inside);
        if let Some(label) = self.labels[0].first(){
            let text = label.custom_text.clone().unwrap_or("N/A".to_string());
            painter.text(rect.center(), Align2::CENTER_CENTER, text, FontId::default(), Color32::BLACK);
        }
        
    }
}

impl KeyOutputMap {
    fn get_position_labels(&self) -> Vec<KeyLabel>{
        let key_output = &self.key_output;
        match key_output{
            KeyOutput::Single(key_output_type) => {
                key_output_type.get_position_labels()
            },
            KeyOutput::Locktype(key_output_types) => {
                let mut labels = key_output_types[0].get_position_labels();
                labels.append(&mut key_output_types[1].get_position_labels());
                labels
            },
        }
    }
}

impl KeyOutputType {
    fn get_position_labels(&self) -> Vec<KeyLabel> {
        match self {
            KeyOutputType::TextOutputKey(text_outputs) => {
                text_outputs.iter().map(|text_output|{
                    let text = text_output.output_text.to_owned();
                    text_output.label.clone().with_text(text)
                }).collect()
            },
            KeyOutputType::ModifierKey { modifier_index: _, labels } => {
                labels.iter().map(|modifier_label|{
                    modifier_label.clone()
                }).collect()
            },
            KeyOutputType::ActionKey(label) => vec![label.clone()],
        }
    }
}