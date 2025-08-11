use crate::game::GameState;
use std::iter::Peekable;
use std::str::FromStr;

pub fn parse_input<I: Iterator<Item = String>>(
    lines: &mut Peekable<I>,
    game_state: &mut GameState,
    first_line: String,
) {
    // Initialize the game state with default values
    if first_line.contains("Anfield") {
        // Step 1: Extract the columns aka hight
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() >= 3 {
            let width = usize::from_str(parts[1]).unwrap_or(0);
            let height = usize::from_str(parts[2].trim_end_matches(':')).unwrap_or(0);
            
            // Skip coordinate header line
            lines.next();

            // Step 2: Extract the actual map data and save it
            let mut map = vec![];
            for _ in 0..height {
                if let Some(line) = lines.next() {
                    let row: Vec<char> = line.chars().skip(4).collect(); // skip "000 "
                    map.push(row);
                }
            }
            game_state.map = map;
        }
    // If it was a piece then extract the piece dimensions and data
    } else if first_line.starts_with("Piece") {
        // Parse piece dimensions
        let parts: Vec<&str> = first_line.split_whitespace().collect();
        if parts.len() >= 3 {
            let width = usize::from_str(parts[1]).unwrap_or(0);
            let height = usize::from_str(parts[2].trim_end_matches(':')).unwrap_or(0);
            
            // Parse the piece data
            let mut piece = vec![];
            for _ in 0..height {
                if let Some(line) = lines.next() {
                    piece.push(line.chars().collect());
                }
            }
            game_state.piece = piece;
        }
    }
}
