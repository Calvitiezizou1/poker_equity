use std::iter;

use rs_poker::{core::{Card, Deck, Hand, Rankable, Suit, Value}, simulated_icm};

use itertools::Itertools;
use rand::seq::SliceRandom ;

use rand::thread_rng;

fn main(){

    let my_card1 : Card =Card::new(Value::Ace , Suit::Heart);
    let my_card2 : Card = Card::new(Value::Ace , Suit::Club) ; 
    let my_hand : Vec<Card> = vec![my_card1 , my_card2] ; 
    //let board_cards : Vec<Card> =vec![board1 , board2 , board3 , board4 , board5] ;
    let board1 : Card = Card::new(Value::Three , Suit::Club);
    let board2 : Card = Card::new(Value::Three , Suit::Spade);
    let board3 : Card = Card::new(Value::Three , Suit::Heart);


    let board_preflop :Vec<Card> = vec![];
    let board_flop :Vec<Card> = vec![board1,board2,board3];
    println!("Mes cartes sont : {} et {}" , my_hand[0] , my_hand[1]);
    let eq :f64 = calculate_equity(&my_hand, &board_preflop, 10_000);
    println!("equité préflop : {} %" , eq*100.0);
    let eq_post_flop : f64 = calculate_equity(&my_hand,&board_flop,10_000);
    println!("FLOP : |{}|{}|{}| : eq post_flop ; {}",board1,board2,board3 , eq_post_flop);
    

}

fn calculate_equity(my_hand : &Vec<Card> , board : &Vec<Card> , iterations : u32) ->f64 {
    let mut rng = thread_rng();
    let mut wins : f64 = 0.0 ;
    let mut ties = 0.0 ; 
    let base_deck : Vec<Card> = Deck::default().into_iter().filter(|c| !my_hand.contains(c) && !board.contains(c)).collect();
    let mut sim_board: Vec<Card> = Vec::with_capacity(5);

    for _ in 0..iterations{
        let mut deck: Vec<Card> = base_deck.clone();
        deck.shuffle(&mut rng);
        let villain_hand: Vec<Card> = deck.drain(0..2).collect();
        let cards_to_deal = 5-board.len();
        sim_board.clear();
        sim_board.extend_from_slice(board);
        sim_board.extend(deck.drain(0..cards_to_deal));

        let my_score = get_best_rank(my_hand,&sim_board);
        let villain_score = get_best_rank(&villain_hand,&sim_board);
        if my_score> villain_score {
            wins+=1.0 ;
        }
        else if my_score == villain_score{
            ties +=1.0 ; 
        }
    }

    (wins + (ties)/2.0)/iterations as f64 

}


fn get_best_rank(hand : &Vec<Card> , board : &Vec<Card>) ->rs_poker::core::Rank{
    hand.iter().chain(board.iter()).combinations(5).map(|cards| Hand::new_with_cards(cards.into_iter().cloned().collect()).rank()).max().unwrap()
}