// password maker
#![windows_subsystem = "windows"]

use eframe::*;
use egui::*;
use passnova::gui;
use image::{codecs::png::PngDecoder, DynamicImage};
use image::EncodableLayout;
use eframe::IconData;

fn main() {
    let icon = include_bytes!("../icon/icon.png");
    let icon_data = DynamicImage::from_decoder(PngDecoder::new(&icon[..]).unwrap()).unwrap().to_rgba8();

    let mut native_options = eframe::NativeOptions {
        vsync: false,
        centered: true,
        icon_data: Some(IconData {
            rgba: icon_data.as_bytes().to_vec(),
            width: 64,
            height: 64,
        }),
        ..Default::default()
    };

    native_options.initial_window_size = Some(vec2(300.0, 300.0));
    native_options.min_window_size = Some(vec2(300.0, 300.0));
    native_options.transparent = true;
    
    let _ = run_native(
        "PassNova",
        native_options, 
        Box::new(|_| Box::new(gui::Gui::new())),
    );
}
