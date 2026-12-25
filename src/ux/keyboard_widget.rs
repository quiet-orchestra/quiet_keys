use egui::{Align2, Color32, FontId, Scene, Stroke, Ui, Vec2};
use crate::{firmware_collection::FIRMWARE_LAYER_LIMIT, key_output_collection::*, keyboard_layout::*, keys::{Key, KeyList}, labels::Label as KeyLabel, modifiers::ModifierMask};

#[derive(serde::Deserialize, serde::Serialize)]
pub struct KeyboardWidget{
    pub front_visible: bool,
}

const TEXT_SCALING_FACTOR: f32 = 4.;
const FONT_SIZE: f32 = 18. * TEXT_SCALING_FACTOR;
const KEY_RADIUS: f32 = 4. * TEXT_SCALING_FACTOR;
const KEY_STROKE_WIDTH: f32 = 0.8 * TEXT_SCALING_FACTOR;
const SELECTION_RADIUS: f32 = 2. * TEXT_SCALING_FACTOR;
const SELECTION_WIDTH:f32 = 10. * TEXT_SCALING_FACTOR;

impl KeyboardWidget {
    pub fn new() -> KeyboardWidget{
        KeyboardWidget { front_visible: false }
    }
    pub fn render(&mut self, ui: &mut Ui, keyboard_layout: &KeyboardLayout, firmware_layer: usize, selected_switch: &mut Option<u16>, scene_rect: &mut egui::Rect) {
        ui.horizontal_top(|ui|{
            ui.label(format!("Keyboard Layout {}", keyboard_layout.metadata.lines().next().unwrap_or("undefined")));
            if ui.button("Front Visible").clicked(){
                self.front_visible = !self.front_visible;
            }
        });
        ui.add_space(0.001);

        let mut render_rect = ui.max_rect();
        let text_scale = render_rect.height() / crate::REF_HEIGHT;
        // render_rect.set_top(render_rect.top() + render_rect.height() - ui.available_height());

        let keyboard_rect: egui::Rect = keyboard_layout.get_rect().into();
        let keylist = keyboard_layout.to_keylist();

        let render_rect_width_offset = ((render_rect.height()/keyboard_rect.height() * keyboard_rect.width()) - render_rect.width()) / 2.;
        render_rect.min.x -= render_rect_width_offset;
        render_rect.max.x += render_rect_width_offset;
        let render_rect = render_rect.scale_from_center(TEXT_SCALING_FACTOR);

        if scene_rect.area() == 0.0 {
            *scene_rect = render_rect.clone().scale_from_center2(Vec2 { x: 1.1, y: 1.1 });
        }
        Scene::new()
        .zoom_range(0.05..=5.)
        .show(ui, scene_rect, |ui|{
            let keyboard_container = KeyboardContatiner::build_from_keylist(keylist, keyboard_rect, render_rect, self.front_visible);
            keyboard_container.render(firmware_layer, text_scale, selected_switch, ui);

            if cfg!(debug_assertions) {
                let region_painter = ui.layer_painter(egui::LayerId { order: egui::Order::Debug, id: egui::Id::unique("Region Painter".to_owned()) });
                region_painter.debug_rect(render_rect, Color32::BLUE, "Keyboard");
            }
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
    render_rect: egui::Rect,
    keyboard_rect: egui::Rect,
    keys: Vec<KeyContatiner>,
    front_visible: bool,
}

impl KeyboardContatiner {

    fn get_scale(&self) -> Vec2 {
        let (render_rect, keyboard_rect) = (self.render_rect, self.keyboard_rect);
        let vertical_scale = render_rect.height() / keyboard_rect.height();
        let horizontal_scale = render_rect.width() / keyboard_rect.width();

        Vec2 { x: horizontal_scale, y: vertical_scale }
    } 

    fn render(&self, firmware_layer: usize, text_scale: f32,  selected_switch: &mut Option<u16>, ui: &mut Ui){

        let mut selection_rect = None;
        for key_contatiner in &self.keys {
            key_contatiner.render(firmware_layer, text_scale, self.front_visible, selected_switch, &mut selection_rect, ui);
        }
        if let Some(rect) = selection_rect {
            ui.painter().rect(rect, SELECTION_RADIUS, Color32::TRANSPARENT, Stroke::new(SELECTION_WIDTH, Color32::BLUE), egui::StrokeKind::Outside);
        }
    }
        
    fn build_from_keylist(keylist: KeyList, keyboard_rect: egui::Rect, render_rect: egui::Rect, front_visible: bool) -> Self {
        let mut keyboard_container = Self { render_rect, keyboard_rect, keys: Vec::new(), front_visible };
        keyboard_container.keys = KeyContatiner::from_keylist(keylist.keylist, keyboard_container.get_scale(), render_rect.left_top());
        keyboard_container
    }
}

// const LEGEND_LIMIT: usize = 12;
#[derive(Clone, Debug)]
struct KeyContatiner {
    id: u16,
    rect: egui::Rect,
    labels: [Vec<KeyLabel>;FIRMWARE_LAYER_LIMIT],
}

impl KeyContatiner {
    fn from_keylist(key_list: Vec<Key>, scale: Vec2, offset: egui::Pos2,) -> Vec<Self> {
        let mut key_containter_list = Vec::new();
        for key in key_list {
            let mut labels = [const { Vec::new() };FIRMWARE_LAYER_LIMIT];
            for firmware_layer_id in 0..FIRMWARE_LAYER_LIMIT {
                if let Some((_, key_output_map)) = &key.hid_keycode_key_output_map_pairs[firmware_layer_id] {
                    labels[firmware_layer_id] = key_output_map.get_position_labels();
                }
            }
            key_containter_list.push(
                KeyContatiner { 
                    id: key.switch_map.switch_id, 
                    rect: key.switch_map.rect.scale(scale.x, scale.y).offset(offset.into()).into(), 
                    labels,
                }
            );
        }
        key_containter_list
    }

    fn render(&self, firmware_layer_id: usize, text_scale: f32, front_visible: bool, selected_switch: &mut Option<u16>, selection_rect: &mut Option<egui::Rect>, ui: &mut Ui){
        let interaction = ui.interact(self.rect, ui.scope_id().with(self.id), egui::Sense::click());

        if interaction.clicked() {
            *selected_switch = Some(self.id);
        }
        
        const KEY_INNER_PADDING: f32 = 0.85;
        let text_size = text_scale * FONT_SIZE;
        let painter = ui.painter();
        let key_rect = self.rect.scale_from_center(0.98);
        let mut face_rect = key_rect.scale_from_center(KEY_INNER_PADDING);// Need to a change if key_front is visible
        let mut front_rect = key_rect.scale_from_center(0.);
        let (key_color, stroke_color) = (ui.visuals().panel_fill, ui.visuals().text_color());
        painter.rect(key_rect, KEY_RADIUS, key_color, Stroke::new(KEY_STROKE_WIDTH, stroke_color), egui::StrokeKind::Inside);
        if front_visible || self.labels[firmware_layer_id].iter().any(|label| {
            match label.position {
                labels::LabelPosition::FrontLeft |
                labels::LabelPosition::FrontCenter |
                labels::LabelPosition::FrontRight => true,
                _ => false,
            }
        }){
            let edge_position = egui::Pos2::new(key_rect.left(), key_rect.top() + key_rect.height() * 0.75);
            face_rect = key_rect.clone();
            *face_rect.bottom_mut() = edge_position.y;
            face_rect = face_rect.scale_from_center(KEY_INNER_PADDING);
            front_rect = key_rect.clone();
            *front_rect.top_mut() = edge_position.y;
            front_rect = front_rect.scale_from_center(KEY_INNER_PADDING);
            painter.line_segment(
                [edge_position, egui::Pos2::new(key_rect.right(), edge_position.y)], 
                Stroke::new(KEY_STROKE_WIDTH, stroke_color.lerp_to_gamma(key_color, 0.5))
            );
        }

        for label in &self.labels[firmware_layer_id] {
            let (label_axis,text_alignment, rect_position) = match label.position {
                labels::LabelPosition::TopLeft => (LabelAxis::FACE, Align2::LEFT_TOP, face_rect.left_top()),
                labels::LabelPosition::TopCenter => (LabelAxis::FACE, Align2::CENTER_TOP, face_rect.center_top()),
                labels::LabelPosition::TopRight => (LabelAxis::FACE, Align2::RIGHT_TOP, face_rect.right_top()),
                labels::LabelPosition::MiddleLeft => (LabelAxis::FACE, Align2::LEFT_CENTER, face_rect.left_center()),
                labels::LabelPosition::MiddleCenter => (LabelAxis::FACE, Align2::CENTER_CENTER, face_rect.center()),
                labels::LabelPosition::MiddleRight => (LabelAxis::FACE, Align2::RIGHT_CENTER, face_rect.right_center()),
                labels::LabelPosition::BottomLeft => (LabelAxis::FACE, Align2::LEFT_BOTTOM, face_rect.left_bottom()),
                labels::LabelPosition::BottomCenter => (LabelAxis::FACE, Align2::CENTER_BOTTOM, face_rect.center_bottom()),
                labels::LabelPosition::BottomRight => (LabelAxis::FACE, Align2::RIGHT_BOTTOM, face_rect.right_bottom()),
                //TODO: Add toggle for keys to render front text
                labels::LabelPosition::FrontLeft => (LabelAxis::FRONT, Align2::LEFT_CENTER, front_rect.left_center()),
                labels::LabelPosition::FrontCenter => (LabelAxis::FRONT, Align2::CENTER_CENTER, front_rect.center()),
                labels::LabelPosition::FrontRight => (LabelAxis::FRONT, Align2::RIGHT_CENTER, face_rect.right_center()),
            };
            match label_axis {
                LabelAxis::FACE => {
                    let text = label.custom_text.clone().unwrap_or("N/A".to_string());
                    if label.visible {
                        painter.text(rect_position, text_alignment, text, FontId::monospace(text_size), stroke_color);
                    }
                },
                LabelAxis::FRONT => {
                    let text = label.custom_text.clone().unwrap_or("N/A".to_string());
                    if label.visible {
                        painter.text(rect_position, text_alignment, text, FontId::monospace(text_size), stroke_color);
                    }
                },
            }
            
        }

        if let Some(id) = selected_switch && *id == self.id {
            *selection_rect = Some(self.rect);
        }
        
    }
}

enum LabelAxis {
    FACE,
    FRONT,
}

impl KeyOutputMap {
    fn get_position_labels(&self) -> Vec<KeyLabel>{
        let key_output = &self.key_output;
        match key_output{
            KeyOutput::Single(key_output_type) => {
                key_output_type.get_position_labels()
            },
            KeyOutput::Locking(key_output_types) => {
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
            KeyOutputType::TextOutputKey{text_output_list,..} => {
                text_output_list.iter().map(|text_output|{
                    let text_label = text_output.label.custom_text.as_ref().unwrap_or(&text_output.output_text);
                    text_output.label.clone().with_text(text_label)
                }).collect()
            },
            KeyOutputType::ModifierKey { modifier_index: _, label, composed_modifiers} => {
                let mut label_list_first = vec![label.clone()];
                let (_, mut label_list): (Vec<ModifierMask>,Vec<KeyLabel>) = composed_modifiers.iter().cloned().unzip();
                label_list_first.append(& mut label_list);
                label_list_first
            },
            KeyOutputType::ActionKey(label) => vec![label.clone()],
        }
    }
}