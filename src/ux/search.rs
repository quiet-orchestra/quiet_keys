use egui::{Color32, Pos2, Stroke, Ui,};

pub struct SearchWidget{
}

impl SearchWidget {
    pub fn render(search_entry: &mut String, ui: &mut Ui){
        ui.horizontal(|ui|{
            ui.label("Search");
            set_searchbar(ui, |ui|{
                ui.text_edit_singleline(search_entry);
            });
        });
        ui.separator();
    }
}

fn set_searchbar(ui: &mut Ui, content: impl FnOnce(&mut Ui) ) {
    let current_bg = ui.visuals_mut().text_edit_bg_color();
    
    content(ui);
    // ui.visuals_mut().text_edit_bg_color = Some(current_bg);

}