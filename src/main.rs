use rs_poker::core::{Deck, Card, Suit, Value, Hand, Rankable};
use screenshots::Screen;
use image::{GenericImageView, DynamicImage};
use std::{fs, ptr::eq};
use std::collections::HashMap;
use std::time::Instant;
use itertools::Itertools;
use rand::seq::SliceRandom;
use rand::thread_rng;
use regex::Regex;
use rusty_tesseract::{Args, Image};





//
//
// reste a implementer : verifier vision boadds, finir bdd et verifier quity
//, Vision POt !, pot odds, Ranges , 
//
//


mod config;

fn main() {
    println!("Chargement des images de référence...");
    let reference_images = load_reference_images("assets/cards");
    if reference_images.is_empty() {
        panic!("ERREUR: Aucune image dans assets/cards ! Lance generate_assets d'abord.");
    }
    println!("{} cartes apprises.", reference_images.len());
    let board_refs = load_reference_images("assets/board");



    let screens = Screen::all().unwrap();
    let screen = screens[0];
    let scale = screen.display_info.scale_factor;

    println!("Recherche de carte ...");

     

    loop {
        // capture d'ecran
        let start_loop = Instant::now();

        let captured = screen.capture().unwrap();
        let screen_img = DynamicImage::ImageRgba8(captured);


        let pot_amount : f64 = extract_money(&screen_img,config::POT_RECT, scale);
        let call_amount: f64 = extract_money(&screen_img, config::CALL_RECT, scale);


 
        let c1_name = identify_card(&screen_img, config::MY_CARD_1_RECT, scale, &reference_images);
        
        let c2_name = identify_card(&screen_img, config::MY_CARD_2_RECT, scale, &reference_images);
        let board_cards = scan_board(&screen_img, scale, &board_refs);
        // LOGIQUE DE DÉCISION
        match (c1_name, c2_name) {
            (Some(n1), Some(n2)) => {
                println!("Tu as : [ {} ] et [ {} ]", n1, n2);
                
                // Conversion String -> Card pour le calcul mathématique
                if let (Some(card1), Some(card2)) = (parse_card(&n1), parse_card(&n2)) {
                    let hero_hand = vec![card1, card2];
                    
                    
                    let equity = calculate_equity(&hero_hand, &board_cards, 10_000); 
                    let total_pot_after_call = pot_amount + call_amount;
                    let ev = (total_pot_after_call *equity) - call_amount;
                    print_status(&hero_hand, &board_cards, equity,ev);
                }
            },
            _ => {
                println!("Rien");
            }
        }

        // Pause pour économiser le CPU
        let duration = start_loop.elapsed();
        if duration < std::time::Duration::from_millis(500) {
            std::thread::sleep(std::time::Duration::from_millis(500) - duration);
        }
    }
}
fn print_status(hand: &Vec<Card>, board: &Vec<Card>, equity: f64 , ev :f64) {
    // On efface la ligne précédente ou on fait un affichage clair
    println!("--------------------------------");
    print!("MAIN  : [{} {}]", hand[0], hand[1]);
    
    if board.is_empty() {
        print!(" | PRÉ-FLOP");
    } else {
        print!(" |  BOARD : [");
        for c in board { print!("{} ", c); }
        print!("]");
    }
    
    println!("\n ÉQUITÉ : {:.2}%", equity * 100.0);
    println!("\n EV : {:.2}$",ev);
    
}


// Computer vision pour l'equity , on fera les ranges apres sah
// Pour les ranges on fera de l'ocr et on utilisera Tesseract 

// Charge toutes les images du dossier assets en mémoire RAM
fn load_reference_images(folder: &str) -> HashMap<String, DynamicImage> {
    let mut images = HashMap::new();
    let paths = fs::read_dir(folder).unwrap();

    for path in paths {
        let path = path.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) == Some("png") {
            let file_name = path.file_stem().unwrap().to_str().unwrap().to_string();
            let img = image::open(&path).expect("Impossible d'ouvrir l'image");
            images.insert(file_name, img);
        }
    }
    images
}

// Compare une zone de l'écran avec la banque d'images
// Version DEBUG de identify_card
// Nouvelle version de identify_card avec tolérance de mouvement
fn identify_card(
    full_screen: &DynamicImage, 
    rect: (i32, i32, u32, u32), 
    scale: f32,
    refs: &HashMap<String, DynamicImage>
) -> Option<String> {
    let (rx, ry, rw, rh) = rect;
    let x = (rx as f32 * scale) as u32;
    let y = (ry as f32 * scale) as u32;
    let w = (rw as f32 * scale) as u32;
    let h = (rh as f32 * scale) as u32;

    if x + w > full_screen.width() || y + h > full_screen.height() { return None; }

    // 1. On capture la zone
    let crop = full_screen.crop_imm(x, y, w, h);
    
    // 2. NORMALISATION : On réduit tout en 20x20 pixels (petite taille = moins de bruit)
    // On garde la couleur (pas de grayscale) pour différencier Rouge/Noir
    let capture_small = crop.resize_exact(20, 20, image::imageops::FilterType::Triangle);

    let mut best_match = None;
    let mut lowest_diff = u64::MAX;

    
    // Seuil ajusté pour des images 20x20 couleur
    // Comme il y a moins de pixels, le score total sera plus bas
    let threshold = 15_000; 

    for (name, ref_img) in refs {
        // On normalise aussi la référence
        let ref_small = ref_img.resize_exact(20, 20, image::imageops::FilterType::Triangle);
        
        // On utilise la comparaison avec "Jitter" (décalage)
        let diff = compare_with_jitter(&capture_small, &ref_small);
        
        if diff < lowest_diff {
            lowest_diff = diff;
            best_match = Some(name.clone());
        }
    }

    // Debugging propre
    if lowest_diff < threshold {
        best_match
    } else {
        None
    }
}

// Cette fonction essaye de décaler l'image pour trouver le meilleur alignement
fn compare_with_jitter(img1: &DynamicImage, img2: &DynamicImage) -> u64 {
    let mut best_score = u64::MAX;

    // On teste le décalage : -1, 0, +1 pixel en X et Y
    // Comme l'image fait 20x20, 1 pixel représente 5% de l'image, c'est suffisant
    for dx in -1..=1 {
        for dy in -1..=1 {
            let score = diff_pixel_shifted(img1, img2, dx, dy);
            if score < best_score {
                best_score = score;
            }
        }
    }
    best_score
}

// Comparaison pixel par pixel avec décalage
fn diff_pixel_shifted(img1: &DynamicImage, img2: &DynamicImage, dx: i32, dy: i32) -> u64 {
    let buffer1 = img1.to_rgba8();
    let buffer2 = img2.to_rgba8(); // On utilise RGBA pour la couleur
    let w = buffer1.width() as i32;
    let h = buffer1.height() as i32;

    let mut diff: u64 = 0;

    for y in 0..h {
        for x in 0..w {
            // Coordonnées décalées
            let x2 = x + dx;
            let y2 = y + dy;

            // Si on sort de l'image à cause du décalage, on ignore (ou on penalise légèrement)
            if x2 < 0 || x2 >= w || y2 < 0 || y2 >= h {
                continue;
            }

            let p1 = buffer1.get_pixel(x as u32, y as u32);
            let p2 = buffer2.get_pixel(x2 as u32, y2 as u32);

            // Différence R + G + B
            let r_d = (p1[0] as i32 - p2[0] as i32).abs();
            let g_d = (p1[1] as i32 - p2[1] as i32).abs();
            let b_d = (p1[2] as i32 - p2[2] as i32).abs();

            diff += (r_d + g_d + b_d) as u64;
        }
    }
    diff
}

// --- FONCTIONS POKER (Parsing) ---

// retourne un Option Card avec la valeur et la couleur
fn parse_card(name: &str) -> Option<Card> {
    if name.len() < 2 { return None; }
    let chars: Vec<char> = name.chars().collect();
    
    let value = match chars[0] {
        'A' => Value::Ace,
        'K' => Value::King,
        'Q' => Value::Queen,
        'J' => Value::Jack,
        'T' => Value::Ten,
        '9' => Value::Nine,
        '8' => Value::Eight,
        '7' => Value::Seven,
        '6' => Value::Six,
        '5' => Value::Five,
        '4' => Value::Four,
        '3' => Value::Three,
        '2' => Value::Two,
        _ => return None,
    };

    let suit = match chars[1] {
        's' => Suit::Spade,
        'h' => Suit::Heart,
        'd' => Suit::Diamond,
        'c' => Suit::Club,
        _ => return None,
    };

    Some(Card::new(value, suit))
}



// 
// Calcule de l'equité : le moteur de caclul, on utilise une mehode montecarlo 
//
fn calculate_equity(hero_hand: &Vec<Card>, board: &Vec<Card>, iterations: u32) -> f64 {

    // simu MC on joue des miliers de fois pour obtenir une probas, big number law
    let mut rng = thread_rng();
    let mut wins = 0.0;
    let mut ties = 0.0;

    let base_deck: Vec<Card> = Deck::default().into_iter().filter(|c| !hero_hand.contains(c) && !board.contains(c)).collect();

    let mut sim_board = Vec::with_capacity(5);

    for _ in 0..iterations {
        let mut deck = base_deck.clone();
        deck.shuffle(&mut rng);

        let villain_hand: Vec<Card> = deck.drain(0..2).collect();
        let cards_to_deal = 5 - board.len();
        sim_board.clear();
        sim_board.extend_from_slice(board);
        sim_board.extend(deck.drain(0..cards_to_deal));

        let hero_score: rs_poker::core::Rank = get_best_rank(hero_hand, &sim_board);
        let villain_score = get_best_rank(&villain_hand, &sim_board);

        if hero_score > villain_score { wins += 1.0; } 
        else if hero_score == villain_score { ties += 1.0; }
    }
    (wins + (ties / 2.0)) / iterations as f64
}

fn get_best_rank(hand: &Vec<Card>, board: &Vec<Card>) -> rs_poker::core::Rank {
    hand.iter().chain(board.iter()).combinations(5)
        .map(|cards| Hand::new_with_cards(cards.into_iter().cloned().collect()).rank())
        .max().unwrap()
}

fn scan_board(
    screen_img: &DynamicImage,
    scale: f32,
    refs: &HashMap<String, DynamicImage>
) -> Vec<Card> {
    let mut detected_cards = Vec::new();
    
    
    let (bx, by, bw, bh) = config::BOARD_RECT;
    
    // On calcule la largeur d'un emplacement de carte (Largeur totale / 5)
    let slot_width = bw / 5;

    // On boucle sur les 5 emplacements possibles (0 à 4)
    for i in 0..5 {
        // Calcul de la position X de la carte 'i'
        // On ajoute un petit décalage (+5px) pour ne pas être collé au bord gauche
        let card_x = bx + (i as i32 * slot_width as i32) + 3; 
        
        // On définit le rectangle à scanner pour CETTE carte précise
        // On réduit un peu la largeur (-10px) pour ne pas déborder sur la carte suivante
        let card_rect = (card_x, by, slot_width - 10, bh);

        // 4. On demande à identify_card : "Vois-tu quelque chose ici ?"
        // Note : identify_card utilise ta nouvelle méthode "Jitter" (tremblement)
        if let Some(name) = identify_card(screen_img, card_rect, scale, refs) {
            // Si on trouve une carte, on la convertit en objet Card (ex: "Ah" -> Ace of Hearts)
            if let Some(card) = parse_card(&name) {
                detected_cards.push(card);
            }
        }
    }
    
    // On renvoie la liste des cartes trouvées (ex: 3 cartes pour le Flop)
    detected_cards
}



// fonction OCR pour savoir le montant d'un call ou le montant du POT


fn extract_money(full_img: &DynamicImage, rect: (i32, i32, u32, u32), scale: f32) -> f64 {
    let (rx, ry, rw, rh) = rect;
    let x = (rx as f32 * scale) as u32;
    let y = (ry as f32 * scale) as u32;
    let w = (rw as f32 * scale) as u32;
    let h = (rh as f32 * scale) as u32;

    if x + w > full_img.width() || y + h > full_img.height() { return 0.0; }

    // 1. DÉCOUPAGE
    let crop = full_img.crop_imm(x, y, w, h);

    // 2. PRÉ-TRAITEMENT MANUEL (Correction ici)
    let gray = crop.to_luma8();
    
    // On crée une copie qu'on va modifier
    let mut binary = gray.clone();
    let threshold_val = 150; // Seuil de luminosité (0-255)

    // On parcourt chaque pixel pour le forcer en Noir ou Blanc pur
    for pixel in binary.pixels_mut() {
            if pixel.0[0] < threshold_val {
                pixel.0[0] = 255; // Les parties sombres deviennent BLANCHES (le papier)
            } else {
                pixel.0[0] = 0;   // Les parties claires deviennent NOIRES (l'encre)
            }
        }

    // Sauvegarde temporaire pour vérification (à supprimer plus tard)
    let temp_path = format!("temp_ocr_{}_{}.png", x, y);
    binary.save(&temp_path).unwrap();

    // 3. LECTURE AVEC TESSERACT
    let img_obj = Image::from_path(&temp_path).unwrap();
    
    let args = Args {
        lang: "eng".to_string(),
        // On autorise chiffres, points, et symboles monétaires
        config_variables: HashMap::from([
            ("tessedit_pageseg_mode".into(), "7".into()) 
        ]),
        ..Args::default()
    };

    let text_output = rusty_tesseract::image_to_string(&img_obj, &args)
        .unwrap_or_else(|_| "".to_string());

    // 4. NETTOYAGE (REGEX)
    // On cherche un motif de prix (ex: 10.50 ou 10,50)
    // On remplace les virgules par des points pour le parsing
    let clean_text = text_output.replace(",", ".");
    let re = Regex::new(r"(\d+(\.\d+)?)").unwrap();
    
    if let Some(caps) = re.captures(&clean_text) {
        if let Some(val) = caps.get(1) {
            return val.as_str().parse::<f64>().unwrap_or(0.0);
        }
    }

    0.0
}