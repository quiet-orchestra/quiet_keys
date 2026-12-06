use crate::KeyboardLayout;

pub fn render(current_switch: &Option<u16>, keyboard_layout: &mut KeyboardLayout, ui: &mut egui::Ui){

    ui.heading("Key Editor");

    if let Some(switch_selected) = current_switch {
        ui.label(format!("Current switch selected is {}", switch_selected));
    }
    

    ui.separator();

}
 
