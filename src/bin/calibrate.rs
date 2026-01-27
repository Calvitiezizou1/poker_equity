

use device_query::{DeviceQuery, DeviceState, Keycode};
use std::{thread, time::Duration};

fn main() {
    let device_state = DeviceState::new();
    println!("=================================================");
    println!("   ASSISTANT DE CALIBRAGE POKER (macOS)          ");
    println!("=================================================");
    println!("INSTRUCTIONS :");
    println!("1. Ouvrez votre table de poker (ou une capture d'écran).");
    println!("2. Pour chaque zone demandée :");
    println!("   - Placez la souris sur le coin HAUT-GAUCHE -> Appuyez sur ESPACE.");
    println!("   - Placez la souris sur le coin BAS-DROIT   -> Appuyez sur ESPACE.");
    println!("   - Le script calculera la largeur/hauteur automatiquement.");
    println!("-------------------------------------------------");
    println!("Appuyez sur ESPACE pour commencer...");
    wait_for_space(&device_state);

    // 1. Calibrage Carte Gauche
    let c1 = calibrate_zone("MA CARTE GAUCHE", &device_state);
    
    // 2. Calibrage Carte Droite
    let c2 = calibrate_zone("MA CARTE DROITE", &device_state);
    
    // 3. Calibrage Zone Pot (Montant)
    let pot = calibrate_zone("MONTANT DU POT", &device_state);
    let board = calibrate_zone("BOARD (Toute la zone des 5 cartes)", &device_state);

    println!("\n\n=================================================");
    println!("   RÉSULTATS À COPIER DANS VOTRE CONFIG RUST     ");
    println!("=================================================");
    println!("// (x, y, width, height)");
    println!("const MY_CARD_1_RECT: (i32, i32, u32, u32) = {:?};", c1);
    println!("const MY_CARD_2_RECT: (i32, i32, u32, u32) = {:?};", c2);
    println!("const POT_RECT:       (i32, i32, u32, u32) = {:?};", pot);
    println!("const BOARD_RECT:     (i32, i32, u32, u32) = {:?};", board);
    println!("=================================================");
}

fn calibrate_zone(name: &str, device: &DeviceState) -> (i32, i32, u32, u32) {
    println!("\n>>> CONFIGURATION DE : [{}]", name);
    
    println!("1. Placez la souris au coin HAUT-GAUCHE et appuyez sur ESPACE.");
    wait_for_space(device);
    let p1 = device.get_mouse().coords;
    println!("   -> Point 1 enregistré : ({}, {})", p1.0, p1.1);
    
    // Petite pause pour éviter le double click
    thread::sleep(Duration::from_millis(500)); 

    println!("2. Placez la souris au coin BAS-DROIT et appuyez sur ESPACE.");
    wait_for_space(device);
    let p2 = device.get_mouse().coords;
    println!("   -> Point 2 enregistré : ({}, {})", p2.0, p2.1);
    thread::sleep(Duration::from_millis(500));

    // Calculs
    let x = p1.0;
    let y = p1.1;
    let width = (p2.0 - p1.0).abs() as u32;
    let height = (p2.1 - p1.1).abs() as u32;

    println!("   -> ZONE VALIDÉE : {}x{} pixels", width, height);
    
    (x, y, width, height)
}

fn wait_for_space(device: &DeviceState) {
    let mut pressed = false;
    loop {
        let keys = device.get_keys();
        if keys.contains(&Keycode::Space) {
            if !pressed {
                pressed = true;
                return; // On sort dès que c'est appuyé
            }
        } else {
            pressed = false;
        }
        // Afficher coordonnées en temps réel pour aider à viser
        let mouse = device.get_mouse();
        print!("\r   [Souris: X={:04} Y={:04}] ", mouse.coords.0, mouse.coords.1);
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        
        thread::sleep(Duration::from_millis(50));
    }
} 