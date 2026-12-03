use egui::{Vec2, ViewportBuilder};
use lib::cheats::player;

#[derive(Debug, Default)]
struct App {
    pid: i32,
    health: f32,
    armor: f32,
    money: i32,
    health_slider: f32,
    armor_slider: f32,
    money_slider: i32,
    inf_ammo: bool,
}

impl App {
    fn new(_: &eframe::CreationContext) -> Self {
        let Some(pid) = lib::util::get_gta_sa_pid() else {
            panic!("Game not running!");
        };
        let pid = pid as i32;
        Self {
            pid,
            health: player::health::get(pid).unwrap_or(100.0),
            armor: player::armor::get(pid).unwrap_or(0.0),
            money: player::money::get(pid).unwrap_or(500),
            health_slider: 150.0,
            armor_slider: 150.0,
            money_slider: player::money::get(pid).unwrap_or(250_000),
            inf_ammo: player::infinite_ammo::is_enabled(pid).unwrap_or(false)
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, _: &egui::Context, _: &mut eframe::Frame) {
        if let Ok(health) = player::health::get(self.pid) { self.health = health; }
        if let Ok(armor)  = player::armor::get(self.pid)  { self.armor = armor; }
        if let Ok(money)  = player::money::get(self.pid)  { self.money = money; }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("GTA:SA Trainer");
            ui.separator();
            egui::Grid::new("status")
            .num_columns(2)
            .cell_margin([5, 2])
            .show(ui, |ui| {
                ui.label("Health");
                ui.label(self.health.to_string());
                ui.end_row();
                ui.label("Armor");
                ui.label(self.armor.to_string());
                ui.end_row();
                ui.label("Money");
                ui.label(self.money.to_string());
                ui.end_row();
            });
            ui.separator();
            egui::Grid::new("set_values")
            .num_columns(3)
            .cell_margin([5, 2])
            .show(ui, |ui| {
                ui.label("Health");
                ui.add_sized(ui.available_size(), egui::DragValue::new(&mut self.health_slider).speed(1.0).range(0.0..=150.0));
                if ui.button("Set").clicked() {
                    let _ = player::health::set(self.pid, self.health_slider);
                }
                ui.end_row();
                ui.label("Armor");
                ui.add_sized(ui.available_size(), egui::DragValue::new(&mut self.armor_slider).speed(1.0).range(0.0..=150.0));
                if ui.button("Set").clicked() {
                    let _ = player::armor::set(self.pid, self.armor_slider);
                }
                ui.end_row();
                ui.label("Money");
                ui.add_sized(ui.available_size(), egui::DragValue::new(&mut self.money_slider).speed(500).range(0..=1_000_000));
                if ui.button("Set").clicked() {
                    let _ = player::money::set(self.pid, self.money_slider);
                }
                ui.end_row();
            });
            ui.separator();
            egui::Grid::new("functions")
            .num_columns(2)
            .cell_margin([5, 2])
            .show(ui, |ui| {
                ui.label("Infinite Ammo");
                if ui.checkbox(&mut self.inf_ammo, "Enabled").clicked() {
                    if self.inf_ammo {
                        let _ = player::infinite_ammo::enable(self.pid);
                    } else {
                        let _ = player::infinite_ammo::disable(self.pid);
                    }
                }
                ui.end_row();
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder {
            maximized: Some(false),
            resizable: Some(false),
            inner_size: Some(Vec2::new(300.0, 400.0)),
            ..Default::default()
        },
        centered: true,
        ..Default::default()
    };
    eframe::run_native("GTA:SA Trainer", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}