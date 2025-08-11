pub struct GameState {
    pub player_num: u8,
    pub player_char: char,
    pub player_last_char: char,
    pub enemy_char: char,
    pub enemy_last_char: char,
    pub map: Vec<Vec<char>>,
    pub piece: Vec<Vec<char>>,
}

impl GameState {
    pub fn new() -> Self {
        GameState {
            player_num: 0,
            player_char: ' ',
            player_last_char: ' ',
            enemy_char: ' ',
            enemy_last_char: ' ',
            map: vec![],
            piece: vec![],
        }
    }

    pub fn set_player(&mut self, line: &str) {
        if line.contains("p1") {
            // Player 1: '@' for placed pieces, 'a' for last piece
            self.player_num = 1;
            self.player_char = '@';
            self.player_last_char = 'a';
            self.enemy_char = '$';
            self.enemy_last_char = 's';
        } else {
            // Player 2: '$' for placed pieces, 's' for last piece  
            self.player_num = 2;
            self.player_char = '$';
            self.player_last_char = 's';
            self.enemy_char = '@';
            self.enemy_last_char = 'a';
        }
    }
}
