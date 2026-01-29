// c'est OK !!!


use screenshots::Screen;
use image::{DynamicImage, GenericImageView};
use std::{thread, time};
use std::fs;

// On importe la config pour utiliser les vraies coordonnées
#[path = "../config.rs"]
mod config;

fn main() {
    let screens = Screen::all().unwrap();
    let screen = screens[0];
    let scale = screen.display_info.scale_factor;

    println!("--- TEST VISION BOARD (CADRAGE) ---");
    println!("Ce script va découper le board en 5 images.");
    println!("Vérifie les fichiers 'debug_board_0.png' à 'debug_board_4.png'.");

    loop {
        let captured = screen.capture().unwrap();
        let full_img = DynamicImage::ImageRgba8(captured);

        // 1. Récupération des coordonnées du Config
        let (bx, by, bw, bh) = config::BOARD_RECT;
        
        // 2. Calcul de la largeur d'une carte (théorique)
        let slot_width = bw / 5;

        println!("📸 Capture en cours...");

        // On boucle sur les 5 emplacements (Flop 1, 2, 3, Turn, River)
        for i in 0..5 {
            // MÊME LOGIQUE QUE DANS LE BOT PRINCIPAL
            // On ajoute le décalage de +5px comme prévu
            let card_x = bx + (i as i32 * slot_width as i32) + 5; 
            let card_rect = (card_x, by, slot_width - 10, bh);

            // Découpage et Sauvegarde
            save_debug_card(&full_img, card_rect, scale, i);
        }

        println!("✅ 5 images générées. Pause de 2 secondes.");
        thread::sleep(time::Duration::from_secs(2));
    }
}

fn save_debug_card(full_img: &DynamicImage, rect: (i32, i32, u32, u32), scale: f32, index: usize) {
    let (rx, ry, rw, rh) = rect;
    let x = (rx as f32 * scale) as u32;
    let y = (ry as f32 * scale) as u32;
    let w = (rw as f32 * scale) as u32;
    let h = (rh as f32 * scale) as u32;

    if x + w > full_img.width() || y + h > full_img.height() {
        println!("❌ Erreur : La carte {} sort de l'écran !", index);
        return;
    }

    let crop = full_img.crop_imm(x, y, w, h);
    
    // On sauvegarde l'image brute
    let filename = format!("debug_board_{}.png", index);
    crop.save(&filename).unwrap();
}