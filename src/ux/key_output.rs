use crate::KeyboardLayout;

pub fn render(current_switch: &mut u16, keyboard_layout: &mut KeyboardLayout, ui: &mut egui::Ui){

    ui.heading("Key Editor");

    ui.add(egui::Slider::new(current_switch, 0..=10).text("value"));
    if ui.button("Increment").clicked() {
        *current_switch += 1;
    }

    ui.separator();

}
 
