use std::{io::Write, fs::OpenOptions};

use crate::gui::Gui;
use eframe::App;
use egui::Context;
use crate::passmaker::*;

impl App for Gui {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        let Self {
            length,
            password,
        } = self;

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("PassNova");
            ui.add(egui::Slider::new(length, 6..=64).text("Length"));
            if ui.button("Generate").clicked() {
                let mut passmaker = PassMaker::new(*length);
                passmaker.generate();
                *password = passmaker.password;
            }
            ui.label(format!("Password: {}", password));
            // text box
            ui.text_edit_singleline(password);
            if ui.button("Copy").clicked() {
                // windows ctrl-c
                let _ = clipboard_win::set_clipboard_string(password);
            }
            if ui.button("save").clicked() {
                // open file
                let mut file = OpenOptions::new()
                    .create(true)
                    .write(true)
                    .append(true)
                    .open("save.txt")
                    .unwrap();
                // write password to file
                file.write_all(password.as_bytes()).unwrap();
                // write new line to file
                std::io::Write::write_all(&mut file, b"\n").unwrap();
            }
        });

    }
}