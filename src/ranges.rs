                
// CORRECTIF : On utilise "Value" au lieu de "Rank"
use rs_poker::core::{Card, Deck, Value}; 
use rand::seq::SliceRandom;
use rand::thread_rng;

// 1. Les Profils possibles
#[derive(Clone, Copy, Debug)]
pub enum RangeType {
    AnyTwo,      // 100% (Random)
    Broadways,   // ~40% (Figures + 10)
    Tight,       // ~15% (Serré)
    Nut,         // ~5% (Monstre)
}

// 2. La Structure Optimisée
pub struct VillainRange {
    pub hands: Vec<(Card, Card)>,
}

impl VillainRange {
    pub fn new(range_type: RangeType) -> Self {
        let mut hands = Vec::new();
        let deck = Deck::default();
        let all_cards: Vec<Card> = deck.into_iter().collect();
        
        for i in 0..all_cards.len() {
            for j in (i + 1)..all_cards.len() {
                let c1 = all_cards[i];
                let c2 = all_cards[j];
                
                if is_in_range(&c1, &c2, &range_type) {
                    hands.push((c1, c2));
                }
            }
        }
        Self { hands }
    }

    pub fn draw(&self) -> (Card, Card) {
        let mut rng = thread_rng();
        *self.hands.choose(&mut rng).expect("Erreur: Range vide !")
    }
}

// 3. Le Juge (Logique de tri corrigée)
fn is_in_range(c1: &Card, c2: &Card, range: &RangeType) -> bool {
    // CORRECTION ICI : .value au lieu de .rank
    let r1 = c1.value;
    let r2 = c2.value;
    
    // On trie pour avoir la carte la plus haute en premier
    let (high, low) = if r1 > r2 { (r1, r2) } else { (r2, r1) };
    let is_pair = r1 == r2;

    match range {
        RangeType::AnyTwo => true,
        
        RangeType::Broadways => {
            // CORRECTION : Value::Ten au lieu de Rank::Ten
            high >= Value::Ten && low >= Value::Ten
        },
        
        RangeType::Tight => {
            // Paires >= 7, OU As avec Valet+
            (is_pair && high >= Value::Seven) || (high == Value::Ace && low >= Value::Jack)
        },
        
        RangeType::Nut => {
            // Paires Valets+, OU As-Roi
            (is_pair && high >= Value::Jack) || (high == Value::Ace && low == Value::King)
        }
    }
}