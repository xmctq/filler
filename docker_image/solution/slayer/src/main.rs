mod game;
mod parser;
mod strategy;

use game::GameState;
use parser::parse_input;
use std::io::{self, BufRead, Write};
use strategy::find_best_move;

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines().map(|l| l.unwrap()).peekable();
    let mut game_state = GameState::new();

    while let Some(line) = lines.next() {
        if line.starts_with("$$$ exec p") {
            game_state.set_player(&line);
        } else if line.starts_with("Anfield") {
            // Parse the map but DON'T make a move yet
            parse_input(&mut lines, &mut game_state, line);
        } else if line.starts_with("Piece") {
            // Parse the piece AND make a move
            parse_input(&mut lines, &mut game_state, line);
            
            // Now we have both map and piece, make a move
            if let Some((x, y)) = find_best_move(&game_state) {
                println!("{} {}", x, y);
            } else {
                println!("0 0");
            }
            io::stdout().flush().unwrap();
        }
    }
}