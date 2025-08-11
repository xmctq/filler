use crate::game::GameState;

pub fn find_best_move(game: &GameState) -> Option<(usize, usize)> {
    // Ensure the game state is valid
    if game.map.is_empty() || game.map[0].is_empty() || game.piece.is_empty() {
        return None;
    }
   
    let map_height = game.map.len();
    let map_width = game.map[0].len();
    let piece_height = game.piece.len();
    let piece_width = if game.piece.is_empty() { 0 } else { game.piece[0].len() };
    
    // Add bounds checking to prevent panics
    if piece_height > map_height || piece_width > map_width {
        return None;
    }
    
    let mut best_move = None;
    let mut best_score = i32::MIN;
    
    // Try all possible positions
    for y in 0..=(map_height - piece_height) {
        for x in 0..=(map_width - piece_width) {
            if is_valid_placement(game, x, y) {
                let score = evaluate_position_improved(game, x, y);
                if score > best_score {
                    best_score = score;
                    best_move = Some((x, y));
                }
            }
        }
    }
    best_move
}

fn is_valid_placement(game: &GameState, offset_x: usize, offset_y: usize) -> bool {
    let mut overlap_count = 0;
    
    // Check each cell of the piece
    for dy in 0..game.piece.len() {
        for dx in 0..game.piece[0].len() {
            // Skip empty cells in the piece
            if game.piece[dy][dx] == '.' {
                continue;
            }
            
            let map_y = offset_y + dy;
            let map_x = offset_x + dx;
            
            // Bounds check
            if map_y >= game.map.len() || map_x >= game.map[0].len() {
                return false;
            }
            
            let cell = game.map[map_y][map_x];
            
            // Check if overlapping with enemy territory (invalid)
            if cell == game.enemy_char || cell == game.enemy_last_char {
                return false;
            }
            // Check if overlapping with our territory
            else if cell == game.player_char || cell == game.player_last_char {
                overlap_count += 1;
            }
            // If trying to place on occupied space that's not ours
            else if cell != '.' {
                return false;
            }
        }
    }
    
    // Must overlap with exactly one of our pieces
    overlap_count == 1
}

fn evaluate_position_improved(game: &GameState, offset_x: usize, offset_y: usize) -> i32 {
    let mut score = 0;
    let map_height = game.map.len() as i32;
    let map_width = game.map[0].len() as i32;
    
    // Count piece cells and calculate center of mass
    let mut piece_cells = 0;
    let mut piece_positions = Vec::new();
    
    for dy in 0..game.piece.len() {
        for dx in 0..game.piece[0].len() {
            if game.piece[dy][dx] != '.' {
                piece_cells += 1;
                piece_positions.push((offset_x + dx, offset_y + dy));
            }
        }
    }
    
    if piece_cells == 0 {
        return i32::MIN;
    }
    
    // Calculate center of the piece placement
    let avg_x = piece_positions.iter().map(|(x, _)| *x as i32).sum::<i32>() / piece_cells;
    let avg_y = piece_positions.iter().map(|(_, y)| *y as i32).sum::<i32>() / piece_cells;
    
    // Strategy 1: Maximize territory (piece size matters)
    score += piece_cells * 100;
    
    // Strategy 2: Territory expansion and blocking
    let (our_territory, enemy_territory) = count_territories(game);
    let territory_ratio = if enemy_territory > 0 { 
        our_territory as f32 / enemy_territory as f32 
    } else { 
        10.0 
    };
    
    // Strategy 3: Adaptive positioning based on game state
    if our_territory < 20 {
        // Early game: expand quickly, prefer center-ish positions
        let center_distance = ((avg_x - map_width/2).abs() + (avg_y - map_height/2).abs()) as i32;
        score -= center_distance * 5; // Less penalty than before
    } else if territory_ratio < 0.7 {
        // We're behind: be more aggressive, block enemy
        let enemy_distance = min_distance_to_enemy(game, &piece_positions);
        score += (50 - enemy_distance) * 8; // Get closer to enemy
        
        // Bonus for blocking enemy expansion routes
        score += calculate_blocking_bonus(game, &piece_positions);
    } else {
        // We're ahead or even: focus on efficient expansion
        score += calculate_expansion_efficiency(game, &piece_positions);
    }
    
    // Strategy 4: Prefer moves that maximize future options
    score += calculate_future_options(game, &piece_positions) * 10;
    
    // Strategy 5: Edge expansion bonus (but not always)
    if should_expand_to_edges(game, our_territory, enemy_territory) {
        if is_near_edge(offset_x, offset_y, &game.piece, map_width as usize, map_height as usize) {
            score += 30;
        }
    }
    
    score
}

fn count_territories(game: &GameState) -> (i32, i32) {
    let mut our_count = 0;
    let mut enemy_count = 0;
    
    for row in &game.map {
        for &cell in row {
            if cell == game.player_char || cell == game.player_last_char {
                our_count += 1;
            } else if cell == game.enemy_char || cell == game.enemy_last_char {
                enemy_count += 1;
            }
        }
    }
    (our_count, enemy_count)
}

fn min_distance_to_enemy(game: &GameState, piece_positions: &[(usize, usize)]) -> i32 {
    let mut min_dist = i32::MAX;
    
    for &(px, py) in piece_positions {
        for (row_idx, row) in game.map.iter().enumerate() {
            for (col_idx, &cell) in row.iter().enumerate() {
                if cell == game.enemy_char || cell == game.enemy_last_char {
                    let dist = (px as i32 - col_idx as i32).abs() + (py as i32 - row_idx as i32).abs();
                    min_dist = min_dist.min(dist);
                }
            }
        }
    }
    min_dist
}

fn calculate_blocking_bonus(game: &GameState, piece_positions: &[(usize, usize)]) -> i32 {
    let mut bonus = 0;
    
    // Check if our placement blocks enemy expansion
    for &(px, py) in piece_positions {
        // Check adjacent cells for enemy presence
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 { continue; }
                
                let nx = px as i32 + dx;
                let ny = py as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    let cell = game.map[ny as usize][nx as usize];
                    if cell == game.enemy_char || cell == game.enemy_last_char {
                        bonus += 15; // Bonus for being adjacent to enemy
                    }
                }
            }
        }
    }
    bonus
}

fn calculate_expansion_efficiency(game: &GameState, piece_positions: &[(usize, usize)]) -> i32 {
    let mut efficiency = 0;
    
    // Prefer moves that create more perimeter for future expansion
    for &(px, py) in piece_positions {
        let mut adjacent_empty = 0;
        
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 { continue; }
                
                let nx = px as i32 + dx;
                let ny = py as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    let cell = game.map[ny as usize][nx as usize];
                    if cell == '.' {
                        adjacent_empty += 1;
                    }
                }
            }
        }
        efficiency += adjacent_empty * 3;
    }
    efficiency
}

fn calculate_future_options(game: &GameState, piece_positions: &[(usize, usize)]) -> i32 {
    // Simplified: count empty spaces near our new territory
    let mut options = 0;
    
    for &(px, py) in piece_positions {
        for dx in -2..=2 {
            for dy in -2..=2 {
                let nx = px as i32 + dx;
                let ny = py as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    let cell = game.map[ny as usize][nx as usize];
                    if cell == '.' {
                        options += 1;
                    }
                }
            }
        }
    }
    options / piece_positions.len() as i32 // Average options per piece cell
}

fn should_expand_to_edges(game: &GameState, our_territory: i32, enemy_territory: i32) -> bool {
    // Expand to edges when we're ahead or in late game
    our_territory >= enemy_territory || our_territory > 100
}

fn is_near_edge(x: usize, y: usize, piece: &Vec<Vec<char>>, map_width: usize, map_height: usize) -> bool {
    let piece_right = x + piece[0].len();
    let piece_bottom = y + piece.len();
    
    x == 0 || y == 0 || piece_right >= map_width || piece_bottom >= map_height
}