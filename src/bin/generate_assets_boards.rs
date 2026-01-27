use screenshots::Screen;
use image::GenericImageView;
use std::fs;
use std::io::{self, Write};

#[path = "../config.rs"]
mod config;

fn main() {
    let screens = Screen::all().unwrap();
    let screen = screens[0];
    let scale = screen.display_info.scale_factor;

    // CHOISIS LE DOSSIER ICI
    let folder = "assets/board"; // <--- ON CHANGE ICI POUR LE BOARD
    fs::create_dir_all(folder).unwrap();

    println!("--- GÉNÉRATEUR ASSETS BOARD ---");
    println!("Dossier cible : {}", folder);
    println!("1. Attends qu'une carte tombe au FLOP (1ère carte à gauche).");
    println!("2. Tape son nom (ex: 'Ah') et Entrée.");

    loop {
        print!("> Nom : ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let name = input.trim();
        if name == "q" { break; }

        let captured = screen.capture().unwrap();
        let full_img = image::DynamicImage::ImageRgba8(captured);

        // --- CALCUL DE LA ZONE BOARD (Carte 1 seulement) ---
        let (bx, by, bw, bh) = config::BOARD_RECT;
        let slot_width = bw / 5;
        
        // On prend la 1ère case, avec les mêmes marges que dans le bot principal
        let x_log = bx + 5; 
        let y_log = by;
        let w_log = slot_width - 10;
        let h_log = bh;

        // Conversion Retina
        let x = (x_log as f32 * scale) as u32;
        let y = (y_log as f32 * scale) as u32;
        let w = (w_log as f32 * scale) as u32;
        let h = (h_log as f32 * scale) as u32;

        let crop = full_img.crop_imm(x, y, w, h);
        
        // Sauvegarde
        let path = format!("{}/{}.png", folder, name);
        crop.save(&path).unwrap();
        println!("📸 Carte Board sauvegardée : {}", path);
    }
}