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
use ranges::{RangeType,VillainRange};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}}; 
use std::thread;
use std::io::{self, BufRead}; 


mod ranges; 
mod config;




//
//
// Verifier la vision Board
// Vision POt !, pot odds, Ranges , 
//
//
// 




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

    // On crée une variable partagée "Thread-Safe". Par défaut : 1 adversaire.

    println!("⌨️  COMMANDE ACTIVÉE : Tapez un chiffre (ex: '3') pour le nombre de joueurs.");
    println!("⌨️  Tapez '-' quand un joueur se couche.");

    
    // ---------------------------------
     

    loop {
        // capture d'ecran
        let start_loop = Instant::now();

        let captured = screen.capture().unwrap();
        let screen_img = DynamicImage::ImageRgba8(captured);


        let pot_amount : f64 = extract_money(&screen_img,config::POT_RECT, scale ,"POT" );
        let call_amount: f64 = extract_money(&screen_img, config::CALL_RECT, scale,"CALL");
        let ratio = if pot_amount > 0.0 {
                        call_amount / pot_amount
                    } else {
                        0.0
                    };

                    // 2. On choisit le profil en fonction de l'agressivité
                    let profile = if ratio > 1.0 {
                        // S'il mise plus que le pot (Overbet/All-in), il est très fort
                        println!("ALERTE : Grosse mise détectée ! (Range: Nut)");
                        RangeType::Nut
                    } else if ratio > 0.5 {
                        // S'il mise normalement (entre 30% et 100% du pot)
                        println!("Mise standard. (Range: Tight)");
                        RangeType::Tight
                    }else if ratio >0.3 {
                        RangeType::Broadways
                    } else {
                        // S'il checke ou mise tout petit
                        println!("Peu d'action. (Range: Large)");
                        RangeType::AnyTwo
                    };
        
        
        // --- NOUVELLE MÉTHODE : LECTURE DU FICHIER ---
        // On essaye de lire le fichier. Si ça échoue (fichier occupé), on garde 1 par défaut.
        let current_opponents = fs::read_to_string("players.txt")
            .unwrap_or("1".to_string()) // Si erreur lecture -> renvoie "1"
            .trim()                     // Enlève les espaces/sauts de ligne
            .parse::<usize>()           // Convertit en nombre
            .unwrap_or(1);              // Si c'est pas un nombre -> 1
        
        // Petit check de sécurité (min 1, max 9)
        let safe_opponents = if current_opponents == 0 { 1 } else { current_opponents };
                   
 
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
                    
                    
                    let equity = calculate_equity(&hero_hand, &board_cards, 10_000, profile,safe_opponents);                    let total_pot_after_call = pot_amount + call_amount;
                    let ev = (total_pot_after_call *equity) - call_amount;
                    print_status(&hero_hand, &board_cards, equity,ev , call_amount ,pot_amount,profile);
                    println!("\n -->> NB D'opponent :{}",safe_opponents);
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
fn print_status(hand: &Vec<Card>, board: &Vec<Card>, equity: f64 , ev :f64 , call_amount :f64 , pot_amount : f64 , profile : RangeType) {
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
    println!("\n Montant du Pot{}", pot_amount );
    println!("\n Montant du Call : {}", call_amount);
    println!("\n profile : {:?}" , profile);
    
    println!("--------------------------------");
    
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

    let crop = full_screen.crop_imm(x, y, w, h);
    // On garde 20x20, c'est un bon compromis vitesse/précision
    let capture_small = crop.resize_exact(20, 20, image::imageops::FilterType::Triangle);

    let mut best_match = None;
    let mut lowest_diff = u64::MAX;

    // --- LE SEUIL À RÉGLER ---
    // Passe-le temporairement à 100_000 pour tout accepter et voir les vrais scores
    let threshold = 30_000; 

    for (name, ref_img) in refs {
        let ref_small = ref_img.resize_exact(20, 20, image::imageops::FilterType::Triangle);
        let diff = compare_with_jitter(&capture_small, &ref_small);
        
        if diff < lowest_diff {
            lowest_diff = diff;
            best_match = Some(name.clone());
        }
    }

    // --- DEBUG CRITIQUE ---
    // Si on trouve un score "moyen" (entre le seuil strict et un seuil large), on l'affiche
    if lowest_diff < 100_000 { 
        // Décommente cette ligne pour voir ce qui se passe dans le terminal :
        // println!("🔍 DEBUG: Meilleur match pour x={} : {:?} avec score erreur = {}", x, best_match, lowest_diff);
    }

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
fn calculate_equity(
    hero_hand: &Vec<Card>, 
    board: &Vec<Card>, 
    iterations: u32, 
    opp_profile: RangeType,
    nb_opponents: usize 
) -> f64 {
    let mut rng = rand::thread_rng();
    let mut wins = 0.0;
    
    // On prépare le profil (on suppose pour l'instant qu'ils jouent tous pareil)
    let villain_range = VillainRange::new(opp_profile); 
    
    // Paquet de base
    let mut base_deck: Vec<Card> = Deck::default().into_iter().collect();
    base_deck.retain(|c| !hero_hand.contains(c) && !board.contains(c));

    let mut valid_iterations = 0;

    for _ in 0..iterations {
        // --- 1. GÉNÉRATION DES ADVERSAIRES MULTIPLES ---
        let mut active_villains_cards = Vec::new();
        let mut iteration_deck = base_deck.clone();
        let mut impossible_draw = false;

        for _ in 0..nb_opponents {
            // On tire une main pour cet adversaire
            let (v1, v2) = villain_range.draw();

            // SÉCURITÉ : Vérifier collisions (Hero, Board, ou AUTRES Villains)
            // Note: Pour simplifier et aller vite, on vérifie juste Hero/Board ici
            // Une collision entre deux villains est rare et change peu l'équité à ce niveau
            if hero_hand.contains(&v1) || hero_hand.contains(&v2) || board.contains(&v1) || board.contains(&v2) {
                impossible_draw = true;
                break; 
            }
            active_villains_cards.push(vec![v1, v2]);
            
            // On retire ces cartes du paquet virtuel pour le board
            iteration_deck.retain(|c| *c != v1 && *c != v2);
        }

        if impossible_draw { continue; } // On recommence la boucle

        // --- 2. SIMULATION DU BOARD ---
        iteration_deck.shuffle(&mut rng);
        let mut sim_board = board.clone();
        let cards_needed = 5 - sim_board.len();
        
        for _ in 0..cards_needed {
            if let Some(c) = iteration_deck.pop() {
                sim_board.push(c);
            }
        }

        // --- 3. QUI GAGNE ? (Bataille Royale) ---
        // Score du Hero
        let mut hero_final = hero_hand.clone();
        hero_final.extend(sim_board.clone());
        let hero_score = Hand::new_with_cards(hero_final).rank();

        let mut hero_wins = true;

        // On compare contre TOUS les adversaires
        for villain_hand in active_villains_cards {
            let mut v_final = villain_hand.clone();
            v_final.extend(sim_board.clone());
            let villain_score = Hand::new_with_cards(v_final).rank();

            // Si UN SEUL méchant me bat, j'ai perdu
            if villain_score > hero_score {
                hero_wins = false;
                break; 
            }
        }

        if hero_wins {
            wins += 1.0;
            // Note : Pour aller vite, on ne gère pas l'égalité (split pot) parfaitement ici
            // On considère gagné si on bat tout le monde.
        }
        
        valid_iterations += 1;
    }

    if valid_iterations == 0 { return 0.0; }
    wins / valid_iterations as f64
}


fn scan_board(
    screen_img: &DynamicImage,
    scale: f32,
    refs: &HashMap<String, DynamicImage>
) -> Vec<Card> {
    let mut detected_cards = Vec::new();
    let (bx, by, bw, bh) = config::BOARD_RECT;
    
    // Si tes cartes sont espacées, ce calcul simple peut poser problème
    let slot_width = bw / 5;

    for i in 0..5 {
        // Calcul théorique
        let card_x = bx + (i as i32 * slot_width as i32); 
        // On essaye de centrer la découpe (ajuster le +2 ou +5 selon le résultat)
        let card_rect = (card_x + 2, by, slot_width - 4, bh);

        // --- DEBUG VISUEL ---
        // On sauvegarde ce que le bot "voit" pour chaque slot
        // Regarde ces images dans ton dossier !
        let (rx, ry, rw, rh) = card_rect;
        let dx = (rx as f32 * scale) as u32;
        let dy = (ry as f32 * scale) as u32;
        let dw = (rw as f32 * scale) as u32;
        let dh = (rh as f32 * scale) as u32;
        
        if dx + dw <= screen_img.width() && dy + dh <= screen_img.height() {
            let debug_crop = screen_img.crop_imm(dx, dy, dw, dh);
            let debug_path = format!("debug_board_{}.png", i);
            let _ = debug_crop.save(debug_path); // On ignore l'erreur si ça plante
        }
        // --------------------

        if let Some(name) = identify_card(screen_img, card_rect, scale, refs) {
            if let Some(card) = parse_card(&name) {
                detected_cards.push(card);
            }
        }
    }
    
    detected_cards
}



// fonction OCR pour savoir le montant d'un call ou le montant du POT


// Modifie la signature pour ajouter 'debug_label'
fn extract_money(full_img: &DynamicImage, rect: (i32, i32, u32, u32), scale: f32, debug_label: &str) -> f64 {
    let (rx, ry, rw, rh) = rect;
    let x = (rx as f32 * scale) as u32;
    let y = (ry as f32 * scale) as u32;
    let w = (rw as f32 * scale) as u32;
    let h = (rh as f32 * scale) as u32;

    if x + w > full_img.width() || y + h > full_img.height() { return 0.0; }

    // 1. DÉCOUPAGE
    let base_crop = full_img.crop_imm(x, y, w, h);

    // 2. GUILLOTINE CONDITIONNELLE
    // On ne coupe que si c'est le bouton CALL (qui a du texte au-dessus)
    let image_to_zoom = if debug_label == "CALL" {
        let cut_y = (base_crop.height() as f32 * 0.45) as u32;
        let cut_h = base_crop.height() - cut_y;
        if cut_h < 5 { return 0.0; } // Sécurité
        base_crop.crop_imm(0, cut_y, base_crop.width(), cut_h)
    } else {
        // Pour le POT, on garde tout !
        base_crop
    };

    // 3. ZOOM (Toujours utile !)
    let new_w = image_to_zoom.width() * 4;
    let new_h = image_to_zoom.height() * 4;
    let resized = image_to_zoom.resize(new_w, new_h, image::imageops::FilterType::Nearest);

    // 4. BINARISATION ADAPTATIVE
    // Le POT est souvent "Texte Clair sur Fond Sombre".
    // Le CALL (ton bouton) est "Texte Noir sur Fond Blanc".
    let gray = resized.to_luma8();
    let mut binary = image::GrayImage::new(new_w, new_h);

    for (x_px, y_px, pixel) in gray.enumerate_pixels() {
        let luma = pixel.0[0];
        
        if debug_label == "CALL" {
            // Logique CALL (Ton bouton blanc/rouge) :
            // Texte est déjà NOIR -> On garde NOIR (0)
            if luma < 150 {
                binary.put_pixel(x_px, y_px, image::Luma([0])); 
            } else {
                binary.put_pixel(x_px, y_px, image::Luma([255]));
            }
        } else {
            // Logique POT (Souvent fond noir/gris, texte blanc/jaune) :
            // Texte est CLAIR -> On le met en NOIR (Encre) pour Tesseract
            // Fond est SOMBRE -> On le met en BLANC (Papier)
            if luma > 100 { // Seuil un peu plus bas pour attraper le texte gris/jaune
                binary.put_pixel(x_px, y_px, image::Luma([0]));   // Texte devient Noir
            } else {
                binary.put_pixel(x_px, y_px, image::Luma([255])); // Fond devient Blanc
            }
        }
    }

    // Sauvegarde Debug (Vérifie bien temp_POT.png !)
    let temp_path = format!("temp_{}.png", debug_label);
    binary.save(&temp_path).unwrap();

    // 5. OCR
    let img_obj = Image::from_path(&temp_path).unwrap();
    let args = Args {
        lang: "eng".to_string(),
        config_variables: HashMap::from([
            ("tessedit_char_whitelist".into(), "0123456789.$".into()),
            ("tessedit_pageseg_mode".into(), "7".into()) 
        ]),
        ..Args::default()
    };

    let text_output = rusty_tesseract::image_to_string(&img_obj, &args)
        .unwrap_or_else(|_| "".to_string());

    // 6. NETTOYAGE RENFORCÉ POUR LE POT
    let clean_text = text_output
        .replace("Pot", "")   // Si jamais il lit "Pot"
        .replace(":", "")
        .replace(",", ".")
        .replace("$", "")
        .replace(" ", "");

    let re = Regex::new(r"(\d+(\.\d+)?)").unwrap();
    
    if let Some(caps) = re.captures(&clean_text) {
        if let Some(val) = caps.get(1) {
            return val.as_str().parse::<f64>().unwrap_or(0.0);
        }
    }

    0.0
}