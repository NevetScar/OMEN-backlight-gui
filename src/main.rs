use eframe::egui;
use std::fs;
use std::io::Write;

const SYSFS_PATH: &str = "/sys/devices/platform/hp-wmi/fourzone_color";

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };
    eframe::run_native(
        "OMEN Backlight Control",
        options,
        Box::new(|_cc| Box::new(OmenApp::default())),
    )
}

struct OmenApp {
    zones: [[u8; 3]; 4],
}

impl Default for OmenApp {
    fn default() -> Self {
        let mut zones = [[255, 255, 255]; 4];
        if let Ok(content) = fs::read_to_string(SYSFS_PATH) {
            // sysfs might return space-separated or raw hex, adjusting for standard hex string
            if let Ok(bytes) = hex::decode(content.trim()) {
                for i in 0..4 {
                    if let (Some(&r), Some(&g), Some(&b)) = (bytes.get(i*3), bytes.get(i*3+1), bytes.get(i*3+2)) {
                        zones[i] = [r, g, b];
                    }
                }
            }
        }
        Self { zones }
    }
}

impl OmenApp {
    fn write_to_sysfs(&self) {
        let mut data = Vec::new();
        for zone in &self.zones {
            data.extend_from_slice(zone);
        }
        let hex_str = hex::encode(data);
        if let Err(e) = fs::OpenOptions::new().write(true).open(SYSFS_PATH).and_then(|mut f| f.write_all(hex_str.as_bytes())) {
            eprintln!("Failed to write to sysfs: {}", e);
        }
    }
}

impl eframe::App for OmenApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("OMEN Keyboard Backlight");
            
            ui.add_space(10.0);

            for i in 0..4 {
                ui.horizontal(|ui| {
                    ui.label(format!("Zone {}:", i + 1));
                    
                    if ui.button("Set").clicked() {
                        self.write_to_sysfs();
                    }

                    let mut color = [
                        self.zones[i][0] as f32 / 255.0,
                        self.zones[i][1] as f32 / 255.0,
                        self.zones[i][2] as f32 / 255.0,
                    ];
                    if ui.color_edit_button_rgb(&mut color).changed() {
                        self.zones[i] = [
                            (color[0] * 255.0) as u8,
                            (color[1] * 255.0) as u8,
                            (color[2] * 255.0) as u8,
                        ];
                    }
                });
                ui.add_space(5.0);
            }

            ui.separator();
            if ui.button("Set All Zones").clicked() {
                self.write_to_sysfs();
            }
        });
    }
}
