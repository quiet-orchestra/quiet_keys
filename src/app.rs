use egui::{CentralPanel, Color32, Frame, Shadow, Ui, Vec2, scroll_area};

use crate::{KeyboardLayout, keyboard_widget::{self, KeyboardWidget}, premade_layouts::ansi104};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct QuietKeysApp {

    
    keyboard_layout: KeyboardLayout,
    

    #[serde(skip)] // This how you opt-out of serialization of a field
    current_switch: u16,
    search_entry: String,

}

impl Default for QuietKeysApp {
    fn default() -> Self {
        Self {
            // Example stuff:
            search_entry: "".to_owned(),
            keyboard_layout: ansi104::build_keyboard(),
            current_switch: 2,
        }
    }
}

impl QuietKeysApp {
    /// Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // This is also where you can customize the look and feel of egui using
        // `cc.egui_ctx.set_visuals` and `cc.egui_ctx.set_fonts`.

        // Load previous app state (if any).
        // Note that you must enable the `persistence` feature for this to work.
        if let Some(storage) = cc.storage {
            eframe::get_value(storage, eframe::APP_KEY).unwrap_or_default()
        } else {
            Default::default()
        }
    }
}

const REGION_CORNER_RADIUS: u8 = 6;
const REGION_PADDING: i8 = 12;
const CONTENT_CORNER_RADIUS: u8 = 3;
const CONTENT_PADDING: i8 = 2;

const KEYBOARD_BACKGROUND_COLOR: Color32 = Color32::from_rgb(190, 140, 180);
const KEYBOARD_CONTENT_COLOR: Color32 = Color32::from_rgb(200, 160, 200);
const EDITOR_BACKGROUND_COLOR: Color32 = Color32::from_rgb(190, 180, 140);
const EDITOR_CONTENT_COLOR: Color32 = Color32::from_rgb(200, 200, 160);
const SEARCH_BACKGROUND_COLOR: Color32 = Color32::from_rgb(140, 180, 190);
const SEARCH_CONTENT_COLOR: Color32 = Color32::from_rgb(160, 200, 200);
const DROP_SHADOW: Shadow = Shadow {
        offset: [0, 4],
        blur: 8,
        spread: 0,
        color: egui::Color32::from_black_alpha(80),
    };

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

        let ribbon_height_ratio = 5;
        // let keyboard_height_ratio = 55;
        let key_editor_height_ratio = 45;

        let ribbon_height = ribbon_height_ratio as f32 * available_size.y / 100.;
        // let min_keyboard_height = 20.;
        let key_editor_height = key_editor_height_ratio as f32 * available_size.y / 100.;

        egui::Panel::top("top_panel")
            .default_size(ribbon_height)
            .show(ui, |ui| {
            // The top panel is often a good place for a menu bar:

            egui::MenuBar::new().ui(ui, |ui| {
                // NOTE: no File->Quit on web pages!
                ui.menu_button("File", |ui| {
                    // if ui.button("Quit").clicked() {
                    //     ui.send_viewport_cmd(egui::ViewportCommand::Close);
                    // }
                });
                ui.menu_button("Edit", |ui| {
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
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::RIGHT), |ui| {
                powered_by_egui_and_eframe(ui);
                egui::warn_if_debug_build(ui);
            });
        });
        

        egui::Panel::bottom("settings panel")
        .exact_size(key_editor_height)
        .show(ui, |ui| {
            let mut key_editor = |ui: &mut egui::Ui, max_size: Vec2, min_size: Vec2|{
                render_region(ui, EDITOR_BACKGROUND_COLOR, EDITOR_CONTENT_COLOR, |ui|{
                    ui.set_max_size(max_size);
                    ui.set_min_size(min_size);
                    ui.vertical(|ui|{
                        ui.heading("Key Editor");

                        ui.add(egui::Slider::new(&mut self.current_switch, 0..=10).text("value"));
                        if ui.button("Increment").clicked() {
                            self.current_switch += 1;
                        }

                        ui.separator();



                    });
                });
            };
            let mut editor_search = |ui: &mut egui::Ui, max_size: Vec2, min_size: Vec2| {
                ui.vertical_centered_justified(|ui|{
                    render_region(ui,  SEARCH_BACKGROUND_COLOR, SEARCH_CONTENT_COLOR, |ui|{
                        ui.set_max_size(max_size);
                        ui.set_min_size(min_size);
                        ui.heading("Search");
                        ui.horizontal(|ui|{
                            ui.label("Search");
                            ui.text_edit_singleline(&mut self.search_entry);
                        });
                        ui.separator();
                    });
                });

            };
            let editor_available_size = ui.available_size();
            if aspect_ratio > 1. {
                egui::ScrollArea::vertical().show(ui, |ui|{
                    ui.vertical(|ui|{
                        let max_editor_size =  Vec2{x: editor_available_size.x - REGION_PADDING as f32 * 2.5, y: editor_available_size.x};
                        let max_search_size =  Vec2{x: editor_available_size.x - REGION_PADDING as f32 * 2.5, y: editor_available_size.x * 2.};
                        let min_size = Vec2{x: editor_available_size.x - REGION_PADDING as f32 * 2.5, y: 0.};
                        key_editor(ui, max_editor_size, min_size);
                        editor_search(ui, max_search_size, min_size);
                    });
                });
            }
            else {
                egui::ScrollArea::horizontal().show(ui, |ui|{
                    ui.horizontal(|ui|{
                        let max_editor_size =  Vec2{x: editor_available_size.x * 1./3. - REGION_PADDING as f32 * 2.5, y: editor_available_size.y - REGION_PADDING as f32 * 2.5};
                        let max_search_size =  Vec2{x: editor_available_size.x * 2./3. - REGION_PADDING as f32 * 3.0, y: editor_available_size.y - REGION_PADDING as f32 * 2.5};
                        let min_size = Vec2{x: 0., y: editor_available_size.y - REGION_PADDING as f32 * 2.5};
                        key_editor(ui, max_editor_size, min_size);
                        editor_search(ui, max_search_size, min_size);
                    });
                });
            };
        
            
        });
     
        
        CentralPanel::default()
        .show(ui, |ui| {
            render_region(ui, KEYBOARD_BACKGROUND_COLOR, KEYBOARD_CONTENT_COLOR, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    KeyboardWidget::render( ui, &self.keyboard_layout);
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

fn render_region(
    ui: &mut egui::Ui,
    background_color: Color32, 
    content_color: Color32, 
    content:  impl FnOnce(&mut Ui)){

    Frame::new()
    .fill(background_color)
    .corner_radius(REGION_CORNER_RADIUS)
    .inner_margin(REGION_PADDING)
    .show(ui, |ui|{
        Frame::new()
        .fill(content_color)
        .corner_radius(CONTENT_CORNER_RADIUS)
        .inner_margin(CONTENT_PADDING)
        .shadow(DROP_SHADOW)
        .show(ui, |ui| {
            content(ui);
        });
        
    });
}