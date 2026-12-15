use egui::{CentralPanel, Vec2};
use crate::{KeyboardLayout, RegionColor, RegionMaker, key_editor::KeyEditor, keyboard_widget::KeyboardWidget, premade_layouts::ansi104, search::SearchWidget};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct QuietKeysApp {

    keyboard_layout: KeyboardLayout,

    #[serde(skip)] // This how you opt-out of serialization of a field
    switch_selected: Option<u16>,
    search_entry: String,
    keyboard_scene_rect: egui::Rect,
    firmware_layer: usize,

}

impl Default for QuietKeysApp {
    fn default() -> Self {
        Self {
            // Example stuff:
            search_entry: "".to_owned(),
            keyboard_layout: ansi104::build_keyboard(),
            switch_selected: None,
            keyboard_scene_rect: egui::Rect::ZERO,
            firmware_layer: 0,
        }
    }
}

impl QuietKeysApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.
        //Set theme visuals
        let mut dark = egui::Visuals::dark();
        dark.override_text_color = Some(egui::Color32::LIGHT_GRAY);
        cc.egui_ctx.set_visuals_of(egui::Theme::Dark, dark);

        //Set fonts
        let mut fonts = egui::FontDefinitions::default();
        // fonts.font_data.
        let font_definitions = fonts;
        cc.egui_ctx.set_fonts(font_definitions);

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        // if let Some(storage) = cc.storage {
        //     eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        // } else {
            Default::default()
        // }
    }
}

impl eframe::App for QuietKeysApp {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let available_size = ui.available_size();
        let available_size = available_size * 0.9;
        let aspect_ratio = available_size.y / available_size.x;
        let x_scale = available_size.x / crate::REF_HEIGHT;
        let y_scale = available_size.y / crate::REF_HEIGHT;
        let region_maker = RegionMaker::new(x_scale, y_scale);

        let bg_color = ui.visuals().panel_fill;
        let region_frame = egui::Frame::new().inner_margin(region_maker.spacing()).fill(bg_color);

        let ribbon_height_ratio = 5;
        // let keyboard_height_ratio = 55;
        let key_editor_height_ratio = 45;

        let ribbon_height = ribbon_height_ratio as f32 * available_size.y / 100.;
        // let min_keyboard_height = 20.;
        let key_editor_height = key_editor_height_ratio as f32 * available_size.y / 100.;

        egui::Panel::top("top_panel")
        .show_separator_line(false)
        .default_size(ribbon_height)
        // .frame(region_frame)
        .show(ui, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                ui.menu_button("File", |ui| {
                    // if ui.button("Quit").clicked() {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    // }
                });
                ui.menu_button("Physical Layout", |ui| {
                    // if ui.button("Quit").clicked() {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    // }
                });
                ui.menu_button("Firmware Layout", |ui| {
                    // if ui.button("Quit").clicked() {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    // }
                });
                ui.menu_button("Output Layout", |ui| {
                    // if ui.button("Quit").clicked() {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    // }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::RIGHT), |ui| {
                    egui::widgets::global_theme_preference_buttons(ui);
                });
                
            });
            ui.take_available_space();
        });

        egui::Panel::bottom("Info Bar")
        .max_size(ribbon_height)
        .frame(region_frame)
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::RIGHT), |ui| {
                powered_by_egui_and_eframe(ui);
                egui::warn_if_debug_build(ui);
            });
        });
        
        // Key Editor and Search
        egui::Panel::bottom("settings panel")
        .frame(region_frame)
        .show_separator_line(false)
        .exact_size(key_editor_height)
        .show(ui, |ui| {
            let mut key_editor = |ui: &mut egui::Ui, max_size: Vec2, min_size: Vec2|{
                region_maker.render(RegionColor::Beige, ui,|ui|{
                    ui.set_max_size(max_size);//Needs moved into region maker
                    ui.set_min_size(min_size);
                    ui.vertical(|ui|{
                       KeyEditor::default().render(&mut self.keyboard_layout, self.firmware_layer, &mut self.switch_selected, ui);
                    });
                });
            };
            let mut editor_search = |ui: &mut egui::Ui, max_size: Vec2, min_size: Vec2| {
                ui.vertical_centered_justified(|ui|{
                    region_maker.render(RegionColor::Celeste, ui, |ui|{
                        ui.set_max_size(max_size);
                        ui.set_min_size(min_size);
                        SearchWidget::render(&mut self.search_entry, ui);
                    });
                });

            };
            let editor_available_size = ui.available_size();
            if aspect_ratio > 1. {
                egui::ScrollArea::vertical().show(ui, |ui|{
                    ui.vertical(|ui|{
                        let max_editor_size =  Vec2{x: editor_available_size.x - (region_maker.padding_width() + region_maker.spacing() / 2.), y: editor_available_size.x};
                        let max_search_size =  Vec2{x: editor_available_size.x - (region_maker.padding_width() + region_maker.spacing() / 2.), y: editor_available_size.x * 2.};
                        let min_size = Vec2{x: editor_available_size.x - region_maker.padding_width(), y: editor_available_size.y / 2. - region_maker.padding_width()};
                        key_editor(ui, max_editor_size, min_size);
                        editor_search(ui, max_search_size, min_size);
                    });
                });
            }
            else {
                egui::ScrollArea::horizontal().show(ui, |ui|{
                    ui.horizontal(|ui|{
                        let max_editor_size =  Vec2{x: editor_available_size.x * 1./3. - (region_maker.padding_width() + region_maker.spacing() / 2.), y: editor_available_size.y - region_maker.padding_width()};
                        let max_search_size =  Vec2{x: editor_available_size.x * 2./3. - (region_maker.padding_width() + region_maker.spacing() / 2.), y: editor_available_size.y - region_maker.padding_width()};
                        let min_size = Vec2{x: 0., y: editor_available_size.y - region_maker.padding_width()};
                        key_editor(ui, max_editor_size, min_size);
                        editor_search(ui, max_search_size, min_size);
                    });
                });
            };          
        });
     
        CentralPanel::default()
        .frame(region_frame)
        .show(ui, |ui| {
            region_maker.render(RegionColor::BubbleGum, ui, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    KeyboardWidget::render( ui, &self.keyboard_layout, self.firmware_layer, &mut self.switch_selected,  &mut self.keyboard_scene_rect);
                    ui.take_available_space();
                });
           });     
        });
    }
}

fn powered_by_egui_and_eframe(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label("Powered by ");
        ui.hyperlink_to("egui", "https://github.com/emilk/egui");
        ui.label(" and ");
        ui.hyperlink_to(
            "eframe",
            "https://github.com/emilk/egui/tree/master/crates/eframe",
        );
        ui.label(".");
    });
}

