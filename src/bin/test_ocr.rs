use screenshots::Screen;
use image::{DynamicImage, GenericImageView, ImageBuffer, Luma};
use rusty_tesseract::{Args, Image};
use regex::Regex;
use std::collections::HashMap;
use std::{thread, time};

// On importe ton fichier de config pour tester les vraies zones
#[path = "../config.rs"]
mod config;

fn main() {
    let screens = Screen::all().unwrap();
    let screen = screens[0];
    let scale = screen.display_info.scale_factor;

    println!("--- TEST OCR ARGENT ---");
    println!("Ouvre ta table de poker. Je scanne POT et CALL toutes les secondes.");
    println!("Regarde aussi les fichiers 'temp_ocr_...' qui apparaissent dans le dossier !");

    loop {
        let captured = screen.capture().unwrap();
        let full_img = DynamicImage::ImageRgba8(captured);

        // Test du Pot
        let pot = extract_money(&full_img, config::POT_RECT, scale, "POT");
        
        // Test du Call
        let call = extract_money(&full_img, config::CALL_RECT, scale, "CALL");

        println!("LU: Pot = {:.2} | Call = {:.2}", pot, call);

        thread::sleep(time::Duration::from_secs(1));
    }
}

// J'ai ajouté un argument 'label' pour que les images de debug aient des noms clairs
fn extract_money(full_img: &DynamicImage, rect: (i32, i32, u32, u32), scale: f32, label: &str) -> f64 {
    let (rx, ry, rw, rh) = rect;
    let x = (rx as f32 * scale) as u32;
    let y = (ry as f32 * scale) as u32;
    let w = (rw as f32 * scale) as u32;
    let h = (rh as f32 * scale) as u32;
    if label == "CALL" {
        println!("🔍 DEBUG CALL: Capture écran = {}x{}", full_img.width(), full_img.height());
        println!("               Tentative crop = x:{} y:{} w:{} h:{}", x, y, w, h);
        println!("               Limite X (x+w) = {} (Max autorisé: {})", x+w, full_img.width());
        println!("               Limite Y (y+h) = {} (Max autorisé: {})", y+h, full_img.height());
    }
    // -------------------

    if x + w > full_img.width() || y + h > full_img.height() { 
        println!("❌ ERREUR: La zone '{}' sort de l'écran !", label);
        return 0.0; 
    }

    if x + w > full_img.width() || y + h > full_img.height() { return 0.0; }

    // 1. DÉCOUPAGE
    let crop = full_img.crop_imm(x, y, w, h);

    // 2. PRÉ-TRAITEMENT (Noir et Blanc)
    let gray = crop.to_luma8();
    let mut binary = gray.clone();
    
    // IMPORTANT : C'est ici qu'on règle la sensibilité
    // Si tes images de debug sont toutes blanches, AUGMENTE ce chiffre (ex: 200)
    // Si elles sont toutes noires, BAISSE ce chiffre (ex: 100)
    let threshold_val = 150; 

    for pixel in binary.pixels_mut() {
            if pixel.0[0] < threshold_val {
                pixel.0[0] = 255; // Les parties sombres deviennent BLANCHES (le papier)
            } else {
                pixel.0[0] = 0;   // Les parties claires deviennent NOIRES (l'encre)
            }
        }

    // Sauvegarde pour que tu puisses vérifier visuellement
    let temp_path = format!("debug_ocr_{}.png", label);
    binary.save(&temp_path).unwrap();

    // 3. TESSERACT
    let img_obj = Image::from_path(&temp_path).unwrap();
    let args = Args {
        lang: "eng".to_string(),
        config_variables: HashMap::from([
            ("tessedit_pageseg_mode".into(), "7".into()) // Mode 7 = Traiter l'image comme une seule ligne de texte
        ]),
        ..Args::default()
    };

    let text_output = rusty_tesseract::image_to_string(&img_obj, &args)
        .unwrap_or_else(|_| "".to_string());

    // Petite modif pour voir ce que Tesseract voit vraiment avant nettoyage
    // println!("   (Raw Tesseract pour {}: '{}')", label, text_output.trim());

    // 4. NETTOYAGE
    let clean_text = text_output.replace(",", ".");
    let re = Regex::new(r"(\d+(\.\d+)?)").unwrap();
    
    if let Some(caps) = re.captures(&clean_text) {
        if let Some(val) = caps.get(1) {
            return val.as_str().parse::<f64>().unwrap_or(0.0);
        }
    }

    0.0
}