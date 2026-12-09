use egui::{Color32, accesskit::ScrollHint::TopLeft};

use crate::{KeyboardLayout, key_output_collection::{KeyOutput, KeyOutputType, TextOutput}, labels::{Label, LabelPosition}, modifiers::ModifierList};

#[derive(Debug, Default)]
pub struct KeyEditor {
    key_output_settings_visible: bool,
    label_advance_setting_visible: bool,
}

impl KeyEditor {
    pub fn render(&mut self, keyboard_layout: &mut KeyboardLayout, firmware_layer: usize, current_switch: &Option<u16>, ui: &mut egui::Ui){

        // ui.heading("Key Editor");

        egui::ScrollArea::vertical()
        .show(ui, |ui|{
            if let Some(switch_selected) = current_switch {
                // ui.label(format!("Current switch selected is {}", switch_selected));
                // ui.separator();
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
    }
    
    fn render_lock_option(&mut self, key_output: &mut KeyOutput, modifier_list: &ModifierList, ui: &mut egui::Ui){
        //Move to combobox and add key out type option
        // ui.horizontal(|ui|{
        //     let single_button = ui.button("Single");
        //     if single_button.clicked() && let KeyOutput::Locktype(lock_output) = key_output {
        //         *key_output = KeyOutput::Single(lock_output[0].clone());
        //     }
        //     let locktype_button = ui.button("Locktype");
        //     if locktype_button.clicked() && let KeyOutput::Single(single_output) = key_output {
        //         *key_output = KeyOutput::Locktype([
        //             single_output.clone(),
        //             KeyOutputType::ActionKey(Label::default().with_text("N/A")),
        //         ]);
        //     }
        // });
        match key_output {
        KeyOutput::Single(key_output_type) => {
            self.render_key_output_type(key_output_type, modifier_list, ui);
        },
        KeyOutput::Locktype(key_output_types) => {
            self.render_key_output_type(&mut key_output_types[0], modifier_list, ui);
            self.render_key_output_type(&mut key_output_types[1], modifier_list, ui);
        },
    }
    }

    fn render_key_output_type(&mut self, key_output_type: &mut KeyOutputType, modifier_list: &ModifierList, ui: &mut egui::Ui) {
        //Possibly put type options here
        match key_output_type {
            //Need to convert to table
            KeyOutputType::TextOutputKey(text_outputs) => {
                ui.heading("Text Output Key");
                ui.separator();
                ui.horizontal(|ui|{
                    ui.label("Modifier ");
                    ui.separator();
                    ui.label("Text Output");
                    ui.separator();
                });
                for text_output in text_outputs {                  
                    self.render_text_output(text_output, modifier_list, ui);
                }
            },
            KeyOutputType::ModifierKey { modifier_index, labels } => {
                ui.heading("Modifier Key");
                ui.separator();
                ui.horizontal(|ui|{
                    ui.label(modifier_index.text_from_list(modifier_list));
                });
                for label in labels {
                    self.render_label_editor(label, ui);
                }
            },
            KeyOutputType::ActionKey(label) => {
                ui.heading("Action Key");
                ui.separator();
                self.render_label_editor(label, ui);
            },
        }
        ui.separator();
    }

    fn render_text_output(&mut self, text_output: &mut TextOutput, modifier_list: &ModifierList, ui: &mut egui::Ui){
        ui.horizontal(|ui|{
            ui.label(text_output.modifier_mask.to_text(modifier_list));
            ui.separator();
            let output_text_textbox_label = ui.label("Output Text: ");
            ui.add(egui::TextEdit::singleline(&mut text_output.output_text)
            .desired_width(0.0)
            .clip_text(false)
            .background_color(Color32::from_black_alpha(225)))
            .labelled_by(output_text_textbox_label.id);
            self.render_label_editor(&mut text_output.label, ui);
        });
    }

    fn render_label_editor(&mut self, label: &mut Label, ui: &mut egui::Ui){
        ui.horizontal(|ui|{
            let mut custom_text_active= label.custom_text.is_some();
            ui.checkbox(&mut custom_text_active, "Label");
            if custom_text_active {
                let custom_text = label.custom_text.get_or_insert("".to_string());
                ui.add(egui::TextEdit::singleline(custom_text)
                .desired_width(0.0)
                .clip_text(false)
                .background_color(Color32::from_black_alpha(225)));
            }
            else {
                label.custom_text = None;
            }
            ui.label("Position:");
            egui::containers::ComboBox::from_label(label.position.to_string())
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
                //Need front toggle added
                // ui.selectable_value(&mut label.position, LabelPosition::FrontLeft, LabelPosition::FrontLeft.to_string());
                // ui.selectable_value(&mut label.position, LabelPosition::FrontCenter, LabelPosition::FrontCenter.to_string());
                // ui.selectable_value(&mut label.position, LabelPosition::FrontRight, LabelPosition::FrontRight.to_string());

            });
            ui.checkbox(&mut label.visible, "Visible");//Need to move to button with image when I get an image drawn.
            ui.checkbox(&mut self.label_advance_setting_visible, "Advanced");
            if self.label_advance_setting_visible {
                //font and font size
                //Need to figure out how to deal with point size and key size scaling
            }
        });
    }
}