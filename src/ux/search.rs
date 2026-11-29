use egui::{Color32, Pos2, Stroke, Ui,};

pub struct SearchWidget{
}

impl SearchWidget {
    pub fn render(search_entry: &mut String, ui: &mut Ui){
        ui.horizontal(|ui|{
            ui.label("Search");
            ui.text_edit_singleline(search_entry);
        });
        ui.separator();
    }
}