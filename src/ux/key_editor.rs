use egui::{Color32, WidgetText};

use crate::{KeyboardLayout, key_output_collection::{KeyOutput, KeyOutputType, TextOutput}, labels::{Label, LabelPosition}, modifiers::{ModifierIndex, ModifierList, ModifierMask}};

#[derive(Debug, Default)]
pub struct KeyEditor {
    key_output_settings_visible: bool,
    label_advance_setting_visible: bool,
    pub front_visible: bool,
}

impl KeyEditor {
    pub fn new() -> Self {
        KeyEditor::default()
    }

    pub fn render(&mut self, keyboard_layout: &mut KeyboardLayout, firmware_layer: usize, current_switch: &Option<u16>, ui: &mut egui::Ui){
        /*
        
            I really need to move labels out of text output and into physical layout options.
        
        
        
         */
        ui.heading("Key Editor");
        let current_visual_widgets = ui.visuals().widgets.clone();
        ui.visuals_mut().widgets.inactive.weak_bg_fill = egui::Color32::from_black_alpha(5);
        ui.visuals_mut().widgets.active.weak_bg_fill = egui::Color32::from_gray(4);
        
        egui::ScrollArea::both()
        .show(ui, |ui|{
            if let Some(switch_selected) = current_switch {
                let mut key_list = keyboard_layout.to_keylist();
                if let Some(key) = key_list.keylist.iter_mut().find(| key|{ key.switch_map.switch_id == *switch_selected}){
                    if let Some(hid_code_key_output_pair) = &mut key.hid_keycode_key_output_map_pairs[firmware_layer]{
                        let key_output = &mut hid_code_key_output_pair.1.key_output;
                        self.render_lock_option( key_output, &key_list.modifier_list, ui);
                        *keyboard_layout = key_list.into_keyboard();
                    }
                }
            }
        });
        ui.take_available_space();
        ui.visuals_mut().widgets = current_visual_widgets;
    }
    
    fn render_lock_option(&mut self, key_output: &mut KeyOutput, modifier_list: &ModifierList, ui: &mut egui::Ui){
        //Move to combobox and add key out type option
        ui.horizontal(|ui|{
            let mut single_button = ui.button("Single");
            let mut locktype_button = ui.button("Locking");
            match key_output {
                KeyOutput::Single(_) => {
                    single_button = single_button.highlight();
                },
                KeyOutput::Locking(_) => {
                    locktype_button = locktype_button.highlight();
                },
            }
            if single_button.clicked() && let KeyOutput::Locking(lock_output) = key_output {
                *key_output = KeyOutput::Single(lock_output[0].clone());
            }
            if locktype_button.clicked() && let KeyOutput::Single(single_output) = key_output {
                *key_output = KeyOutput::Locking([
                    single_output.clone(),
                    KeyOutputType::ActionKey(Label::default().with_text("N/A")),
                ]);
            }
        });
        match key_output {
        KeyOutput::Single(key_output_type) => {
            self.render_key_output_type(key_output_type, modifier_list, ui);
        },
        KeyOutput::Locking(key_output_types) => {
            self.render_key_output_type(&mut key_output_types[0], modifier_list, ui);
            ui.separator();
            self.render_key_output_type(&mut key_output_types[1], modifier_list, ui);
        },
    }
    }

    fn render_key_output_type(&mut self, key_output_type: &mut KeyOutputType, modifier_list: &ModifierList, ui: &mut egui::Ui) {
        self.render_key_output_type_heading_selector(key_output_type, ui);
        match key_output_type {
            //Need to convert to table
            KeyOutputType::TextOutputKey{text_output_list, caps_sensitive} => {
                let label_positions_available_list = KeyLabelPositions::from_text_output(text_output_list, self.front_visible);
                ui.checkbox(caps_sensitive, "Capslock Sensitive");
                ui.separator();
                ui.horizontal(|ui|{
                    ui.label("      ");
                    ui.separator();
                    ui.label("Modifier ");
                    ui.separator();
                    ui.label("Text Output");
                    ui.separator();
                });
                let mut remove_text_output = None;
                for (index, text_output) in text_output_list.iter_mut().enumerate() {  
                    let mut removed = false;                
                    self.render_text_output(text_output, modifier_list, &mut removed, ui);
                    if removed {
                        remove_text_output = Some(index);
                    }
                    ui.separator();
                }
                if let Some(index) = remove_text_output {
                    text_output_list.remove(index);
                }
                if let Some(available_position) = label_positions_available_list.get_next_available_position() {
                    let add_button = ui.button("+");
                    if add_button.clicked() {
                        text_output_list.push(TextOutput{output_text: "a".to_string(),..Default::default()}.with_position(available_position));
                    }
                }
            },
            KeyOutputType::ModifierKey { modifier_index, label, composed_modifiers } => {
                let mut label_positions_available_list = KeyLabelPositions::new(self.front_visible);
                label_positions_available_list.remove_label_position(label.position);
                //Need to add index and composition editor
                ui.separator();
                ui.horizontal(|ui|{
                    ui.label(modifier_index.text_from_list(modifier_list));
                });
                self.render_label_editor(label, ui);
                ui.separator();
                let mut index_of_removed = None;
                for (index,(_,label)) in composed_modifiers.iter_mut().enumerate()  {
                    label_positions_available_list.remove_label_position(label.position);
                    ui.horizontal(|ui|{
                        let remove_button = ui.button("-");
                        ui.separator();
                        self.render_label_editor(label,  ui);
                        if remove_button.clicked() {
                            index_of_removed = Some(index);
                        }
                    });
                    
                    ui.separator();
                }
                if let Some(index) = index_of_removed {
                    composed_modifiers.remove(index);
                }
                if let Some(available_position) = label_positions_available_list.get_next_available_position() {
                    let add_button = ui.button("+");
                    if add_button.clicked() {
                        composed_modifiers.push((ModifierMask::base(),Label::default().with_position(available_position)));
                    }
                }
            },
            KeyOutputType::ActionKey(label) => {
                ui.separator();
                self.render_label_editor(label, ui);
            },
        }
    }

    fn render_text_output(&mut self, text_output: &mut TextOutput, modifier_list: &ModifierList, removed: &mut bool, ui: &mut egui::Ui){
        
        ui.horizontal_wrapped(|ui|{
            let remove_button = ui.button("-");
            ui.separator();
            ui.label(text_output.modifier_mask.to_text(modifier_list));
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut text_output.output_text)
            .clip_text(false)
            .desired_width(0.0)
            .char_limit(2)
            .background_color(TEXT_BOX_COLOR));
            self.render_label_editor(&mut text_output.label, ui);
            if remove_button.clicked() {
                *removed = true;
            }
        });
    }

    fn render_label_editor(&mut self, label: &mut Label, ui: &mut egui::Ui){
        let mut custom_text_active= label.custom_text.is_some();
        ui.checkbox(&mut custom_text_active, "Label");
        if custom_text_active {
            let custom_text = label.custom_text.get_or_insert("".to_string());
            ui.add(egui::TextEdit::singleline(custom_text)
            .desired_width(0.0)
            .clip_text(false)
            .background_color(TEXT_BOX_COLOR));
        }
        else {
            label.custom_text = None;
        }
        
        let visible_text = if label.visible { "👁" } else { "—" };
        let visible_label_button = ui.button(visible_text);

        if visible_label_button.clicked(){
            label.visible = !label.visible;
        }
        

        ui.horizontal(|ui|{
            ui.label("Position:");
            egui::containers::ComboBox::from_id_salt(label.position.to_string())
            .selected_text(label.position.to_string())
            .show_ui(ui, |ui|{
                ui.selectable_value(&mut label.position, LabelPosition::TopLeft, LabelPosition::TopLeft.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::TopCenter, LabelPosition::TopCenter.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::TopRight, LabelPosition::TopRight.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::MiddleLeft, LabelPosition::MiddleLeft.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::MiddleCenter, LabelPosition::MiddleCenter.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::MiddleRight, LabelPosition::MiddleRight.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::BottomLeft, LabelPosition::BottomLeft.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::BottomCenter, LabelPosition::BottomCenter.to_string());
                ui.selectable_value(&mut label.position, LabelPosition::BottomRight, LabelPosition::BottomRight.to_string());
                if self.front_visible {
                    ui.selectable_value(&mut label.position, LabelPosition::FrontLeft, LabelPosition::FrontLeft.to_string());
                    ui.selectable_value(&mut label.position, LabelPosition::FrontCenter, LabelPosition::FrontCenter.to_string());
                    ui.selectable_value(&mut label.position, LabelPosition::FrontRight, LabelPosition::FrontRight.to_string());
                }


            });
        });

        
        // ui.checkbox(&mut self.label_advance_setting_visible, "Advanced");//Move to another location
        if self.label_advance_setting_visible {
            //font and font size
            //Need to figure out how to deal with point size and key size scaling
        }
    }

    fn render_key_output_type_heading_selector(&self, key_output_type: &mut KeyOutputType, ui: &mut egui::Ui) {
        let current_header = key_output_type.to_string();
        let current_label = key_output_type.get_first_label();
        egui::ComboBox::from_id_salt(&current_header)
        .selected_text(WidgetText::Text(current_header.clone()).heading())
        .show_ui(ui, |ui|{
            let text_output_button = ui.selectable_label(current_header == KeyOutputType::text_output_header_string(), KeyOutputType::text_output_header_string());
            let modifier_button = ui.selectable_label(current_header == KeyOutputType::modifier_header_string(), KeyOutputType::modifier_header_string());
            let action_button = ui.selectable_label(current_header == KeyOutputType::action_header_string(), KeyOutputType::action_header_string());

            if text_output_button.clicked() 
            && current_header != KeyOutputType::text_output_header_string(){
                *key_output_type = KeyOutputType::TextOutputKey{
                    text_output_list: vec![TextOutput {output_text:"A".to_owned(), modifier_mask: ModifierMask::base(), label: current_label }],
                    caps_sensitive: false,
                };
            }
            else if modifier_button.clicked() 
            && current_header != KeyOutputType::modifier_header_string(){
                *key_output_type = KeyOutputType::ModifierKey{ modifier_index: ModifierIndex::shift(), label: current_label, composed_modifiers: Vec::new() };
            }
            else if action_button.clicked() 
            && current_header != KeyOutputType::action_header_string(){
                *key_output_type = KeyOutputType::ActionKey(current_label);
            };
        });
    }
}

const TEXT_BOX_COLOR: Color32 = Color32::from_black_alpha(20);

const LABEL_LIMIT: usize = 12;
const KEY_FACE_POSITION_LIMIT: usize = 9;
struct KeyLabelPositions {
    label_position_taken_list: [bool;LABEL_LIMIT],
    front_visible: bool,
}

impl KeyLabelPositions{
    fn new(front_visible: bool) -> Self {
        KeyLabelPositions { 
            label_position_taken_list: [false;LABEL_LIMIT], 
            front_visible 
        }
    }
    fn from_text_output(text_output_list: &Vec<TextOutput>, front_visible: bool) -> Self {
        let mut label_position_taken_list = [false;LABEL_LIMIT];
        for text_output in text_output_list {
            label_position_taken_list[text_output.label.position as usize] = true; 
        }
        KeyLabelPositions {
            label_position_taken_list,
            front_visible
        }  
    }
    fn get_next_available_position(&self) -> Option<LabelPosition> {
        for (index, position_filled) in self.label_position_taken_list.iter().enumerate() {
            if (!position_filled && self.front_visible) || (!position_filled && index < KEY_FACE_POSITION_LIMIT) {
                return LabelPosition::from_index(index);
            }
        }
        return None;
    }
    fn remove_label_position(&mut self, position: LabelPosition) {
        self.label_position_taken_list[position as usize] = true;
    }

}