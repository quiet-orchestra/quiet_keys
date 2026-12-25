use crate::{
    KeyboardLayout, RegionColor, RegionMaker, key_editor::KeyEditor,
    keyboard_widget::KeyboardWidget, premade_layouts::ansi104, search::SearchWidget,
};
use egui::{Pos2, Vec2};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)] // if we add new fields, give them default values when deserializing old state
pub struct QuietKeysApp {
    menu_settings: MenuSettings,

    keyboard_layout: KeyboardLayout,

    #[serde(skip)] // This how you opt-out of serialization of a field
    selected_switch: Option<u16>,
    
    search_entry: String, //Need to move into search widget
    keyboard_scene_rect: egui::Rect,
    firmware_layer: usize,
    keyboard_widget: KeyboardWidget,

}

impl Default for QuietKeysApp {
    fn default() -> Self {
        Self {
            search_entry: "".to_owned(),
            keyboard_layout: ansi104::build_keyboard(),
            selected_switch: None,
            keyboard_scene_rect: egui::Rect::ZERO,
            firmware_layer: 0,
            menu_settings: MenuSettings::default(),
            keyboard_widget: KeyboardWidget::new(),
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
    fn draw_top_ribbon(&mut self, ui: &mut egui::Ui) -> f32 {
        let panel = egui::Panel::top("top_panel")
            .show_separator_line(false)
            .show(ui, |ui| {
                // The top panel is often a good place for a menu bar:

                egui::MenuBar::new().ui(ui, |ui| {
                    // NOTE: no File->Quit on web pages!
                    ui.menu_button("File", |ui| {
                        ui.menu_button("Premade Layouts", |ui| {
                            if ui.button("ANSI 104").clicked() {
                                self.keyboard_layout = ansi104::build_keyboard();
                            }
                        });
                        if ui.button("Quit").clicked() {
                            ui.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    });
                    ui.menu_button("Editor", |ui| {
                        if ui.button("Text Map Layout").clicked() {}
                        if ui.button("Physical Layout").clicked() {}
                        if ui.button("Firmware Layout").clicked() {}
                        if ui.button("Modifier").clicked() {}
                        if ui.button("Settings").clicked() {}
                    });

                    ui.with_layout(egui::Layout::left_to_right(egui::Align::RIGHT), |ui| {
                        egui::widgets::global_theme_preference_buttons(ui);
                    });
                });
                ui.take_available_space();
            });
        return panel.response.rect.height();
    }

    fn draw_bottom_bar(&mut self, ui: &mut egui::Ui) -> f32 {
        let panel = egui::Panel::bottom("Bottom Bar").show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::RIGHT), |ui| {
                powered_by_egui_and_eframe(ui);
                egui::warn_if_debug_build(ui);
            });
        });
        return panel.response.rect.height();
    }

    fn draw_character_search(&mut self, region_maker: &mut RegionMaker, ui: &mut egui::Ui, rect: egui::Rect) {
        ui.vertical_centered_justified(|ui| {
            region_maker.render_region(rect, RegionColor::Celeste, ui, |ui| {
                SearchWidget::render(&mut self.search_entry, ui);
            });
        });
        if cfg!(debug_assertions) {
            let region_painter = ui.layer_painter(egui::LayerId { order: egui::Order::Debug, id: egui::Id::unique("Region Painter".to_owned()) });
            region_painter.debug_rect(
                rect,
                egui::Color32::CYAN,
                "Search",
            );
        }
    }

    fn draw_key_editor(&mut self, region_maker: &mut RegionMaker, ui: &mut egui::Ui, rect: egui::Rect) {
        region_maker.render_region(rect, RegionColor::Beige, ui, |ui| {
            ui.vertical(|ui| {
                let mut key_editor = KeyEditor::default();
                key_editor.front_visible = self.keyboard_widget.front_visible;
                key_editor.render(
                    &mut self.keyboard_layout,
                    self.firmware_layer,
                    &mut self.selected_switch,
                    ui,
                );
            });
        });
        if cfg!(debug_assertions) {
            let region_painter = ui.layer_painter(egui::LayerId { order: egui::Order::Debug, id: egui::Id::unique("Region Painter".to_owned()) });
            region_painter.debug_rect(
                rect,
                egui::Color32::YELLOW,
                "Editor",
            );
        }
    }
}

#[derive(Default, serde::Deserialize, serde::Serialize)]
struct MenuSettings {
    premade_layouts_popup_open: bool,
}

impl eframe::App for QuietKeysApp {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {

        let available_size = ui.available_size();
        let aspect_ratio = available_size.y / available_size.x;
        let x_scale = available_size.x / crate::REF_HEIGHT;
        let y_scale = available_size.y / crate::REF_HEIGHT;
        let mut region_maker = RegionMaker::new(x_scale, y_scale);

        let bg_color = ui.visuals().panel_fill;
        let region_frame = egui::Frame::new()
            .inner_margin(region_maker.spacing() * 2.)
            .fill(bg_color);

        let ribbon_height = self.draw_top_ribbon(ui);
        let bottom_bar_height = self.draw_bottom_bar(ui);

        let keyboard_height_ratio = 0.55;
        let key_editor_height_ratio = 0.45;

        let keyboard_height = keyboard_height_ratio * available_size.y - ribbon_height;
        let bottom_panel_height = key_editor_height_ratio * available_size.y - bottom_bar_height;

        let ribbon_pos = Pos2::ZERO;
        let keyboard_vis_pos = ribbon_pos + Vec2::new(0., ribbon_height);
        let bottom_panel_pos = keyboard_vis_pos + Vec2::new(0., keyboard_height);

        let keyboard_vis_rect = egui::Rect::from_min_size(
            keyboard_vis_pos,
            Vec2::new(available_size.x, keyboard_height),
        )
        .shrink(region_maker.spacing() * 2.);
        let bottom_panel_rect = egui::Rect::from_min_size(
            bottom_panel_pos,
            Vec2::new(available_size.x, bottom_panel_height),
        )
        .shrink(region_maker.spacing() * 2.);

        if cfg!(debug_assertions) {
            let region_painter = ui.layer_painter(egui::LayerId { order: egui::Order::Debug, id: egui::Id::unique("Region Painter".to_owned()) });
            region_painter.debug_rect(
                egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2 { x: available_size.x, y: ribbon_height }
                ),
                egui::Color32::from_black_alpha(70),
                "Menu Bar",
            );
            region_painter.debug_rect(
                bottom_panel_rect,
                egui::Color32::RED,
                "Bottom Panel",
            );
        }

        region_frame.show(ui, |ui| {
            //Keyboard Vis
            region_maker.render_region(keyboard_vis_rect, RegionColor::BubbleGum, ui, |ui| {
                egui::ScrollArea::both().show(ui, |ui| {
                    self.keyboard_widget.render(
                        ui,
                        &self.keyboard_layout,
                        self.firmware_layer,
                        &mut self.selected_switch,
                        &mut self.keyboard_scene_rect,
                    );
                });
            });

            if cfg!(debug_assertions) {
                let region_painter = ui.layer_painter(egui::LayerId { order: egui::Order::Debug, id: egui::Id::unique("Region Painter".to_owned()) });
                region_painter.debug_rect(
                    keyboard_vis_rect,
                    egui::Color32::GREEN,
                    "Keyboard",
                );
            }
            //Editor and Search

            //Portrait
            if aspect_ratio > 1. {
                let mut key_editor_rect = bottom_panel_rect.clone();
                *key_editor_rect.bottom_mut() -= 0.3 * bottom_panel_height;
                let search_rect = key_editor_rect.clone().translate(Vec2 {
                    x: 0.,
                    y: key_editor_rect.height(),
                });

                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.draw_key_editor(&mut region_maker,ui, key_editor_rect);
                    self.draw_character_search(&mut region_maker, ui, search_rect);
                });
            }
            //Landscape
            else {
                let mut key_editor_rect = bottom_panel_rect.clone();
                *key_editor_rect.right_mut() = available_size.x / 3.;
                let mut search_rect = bottom_panel_rect.clone();
                *search_rect.left_mut() = key_editor_rect.right();
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        self.draw_key_editor(&mut region_maker,ui, key_editor_rect);
                        self.draw_character_search(&mut region_maker, ui, search_rect);
                    })
                });
            };
            ui.take_available_space();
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
