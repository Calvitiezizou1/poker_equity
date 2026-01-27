use screenshots::Screen;
use image::GenericImageView;
use std::fs;
use std::io::{self, Write};

#[path = "../config.rs"]
mod config;

fn main() {
    let screens = Screen::all().unwrap();
    let screen = screens[0]; // Écran principal

    // On récupère le facteur de zoom du Mac (souvent 2.0)
    let scale_factor = screen.display_info.scale_factor;
    println!("Écran détecté : {}x{} (Échelle: {})", 
        screen.display_info.width, 
        screen.display_info.height, 
        scale_factor
    );

    fs::create_dir_all("assets/cards").unwrap();

    println!("--- GÉNÉRATEUR D'ASSETS (Patch Retina) ---");
    println!("Tapez le nom de la carte (ex: 'Ah') ou 'q' pour quitter.");

    loop {
        print!("> Nom : ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let name = input.trim();

        if name == "q" { break; }
        if name.is_empty() { continue; }

        let captured = screen.capture().unwrap();
        let dynamic_image = image::DynamicImage::ImageRgba8(captured);

        // --- CORRECTION MAJEURE ICI ---
        // On multiplie les coordonnées par le facteur d'échelle
        let (cfg_x, cfg_y, cfg_w, cfg_h) = config::MY_CARD_1_RECT;
        
        let x = (cfg_x as f32 * scale_factor) as u32;
        let y = (cfg_y as f32 * scale_factor) as u32;
        let w = (cfg_w as f32 * scale_factor) as u32;
        let h = (cfg_h as f32 * scale_factor) as u32;

        println!("  Découpe à : x={}, y={} (Original: {})", x, y, cfg_x);

        // On vérifie qu'on ne sort pas de l'image
        if x + w > dynamic_image.width() || y + h > dynamic_image.height() {
            println!("  ERREUR : La zone sort de l'écran ! Vérifiez le calibrage.");
            continue;
        }

        let crop = dynamic_image.crop_imm(x, y, w, h);
        let path = format!("assets/cards/{}.png", name);
        crop.save(&path).unwrap();
        println!(" Image sauvegardée : {}", path);
    }
}