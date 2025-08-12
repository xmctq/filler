use crate::game::GameState;

pub fn find_best_move(game: &GameState) -> Option<(usize, usize)> {
    // Ensure the game state is valid
    if game.map.is_empty() || game.map[0].is_empty() || game.piece.is_empty() {
        return None;
    }

    let map_height = game.map.len();
    let map_width = game.map[0].len();
    let piece_height = game.piece.len();
    let piece_width = if game.piece.is_empty() {
        0
    } else {
        game.piece[0].len()
    };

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

// The brain of the bot
fn evaluate_position_improved(game: &GameState, offset_x: usize, offset_y: usize) -> i32 {
    let mut score = 0;
    let map_height = game.map.len() as i32;
    let map_width = game.map[0].len() as i32;

    // Get piece information
    let piece_positions = get_piece_positions(game, offset_x, offset_y);
    let piece_cells = piece_positions.len() as i32;

    if piece_cells == 0 {
        return i32::MIN;
    }

    // Territory analysis
    let (our_territory, enemy_territory) = count_territories(game);
    let total_empty = count_empty_cells(game);
    let game_progress = (our_territory + enemy_territory) as f32 / (map_width * map_height) as f32;
    
    // Small map bonus - be more aggressive on smaller maps
    let map_size = map_width * map_height;
    let small_map_multiplier = if map_size < 500 { 1.5 } else if map_size < 1500 { 1.2 } else { 1.0 };

    // Base score: territory gained
    score += (piece_cells as f32 * 100.0 * small_map_multiplier) as i32;
    
    // Adaptive strategy based on game state
    if game_progress < 0.25 {
        // Early game: rapid expansion with some center bias
        score += evaluate_early_game(game, &piece_positions, map_width, map_height);
    } else if (our_territory as f32) < (enemy_territory as f32 * 1.05) {
        // We're behind: aggressive play
        score += evaluate_aggressive_play(game, &piece_positions, our_territory, enemy_territory);
    } else if (our_territory as f32) > (enemy_territory as f32 * 1.2) {
        // We're significantly ahead: defensive/efficient play
        score += evaluate_defensive_play(game, &piece_positions, total_empty);
    } else {
        // Close game: balanced strategy
        score += evaluate_balanced_play(game, &piece_positions, our_territory, enemy_territory);
    }
    
    // Universal bonuses
    score += calculate_expansion_potential(&piece_positions, game) * 8;
    score += calculate_blocking_value(game, &piece_positions) * 12;
    score += calculate_connectivity_bonus(game, &piece_positions) * 12;
    
    // Penalty for risky edge positions in early game
    if game_progress < 0.4 && is_too_close_to_edge(&piece_positions, map_width as usize, map_height as usize) {
        score -= 25;
    }
    score
}

fn evaluate_early_game(game: &GameState, positions: &[(usize, usize)], map_width: i32, map_height: i32) -> i32 {
    let mut score = 0;
    let center_x = map_width / 2;
    let center_y = map_height / 2;
    
    // More aggressive early expansion, less center bias (multiplyed by 1 at the moment - which is nothing)
    for &(x, y) in positions {
        let distance_from_center = (x as i32 - center_x).abs() + (y as i32 - center_y).abs();
        score -= distance_from_center * 1; // The closer to the center, the better  
    }
    
    // Bonus for creating large connected regions - staying close to each other and blocking enemy
    score += calculate_region_size_bonus(game, positions) * 5;
    
    score
}

fn evaluate_aggressive_play(game: &GameState, positions: &[(usize, usize)], our_territory: i32, enemy_territory: i32) -> i32 {
    let mut score = 0;
    
    // Strong blocking bonus when behind
    let deficit = enemy_territory - our_territory;
    score += calculate_blocking_value(game, positions) * (35 + deficit / 5);
    
    // Bonus for getting close to enemy
    let min_enemy_distance = min_distance_to_enemy_territory(game, positions);
    score += (30 - min_enemy_distance) * 8;
    
    // Penalty for passive expansion
    score -= calculate_safe_expansion_bonus(game, positions) * 3;
    
    score
}

fn evaluate_defensive_play(game: &GameState, positions: &[(usize, usize)], total_empty: i32) -> i32 {
    let mut score = 0;
    
    // Focus on efficient territory usage
    score += calculate_expansion_efficiency(game, positions) * 15;
    
    // Moderate blocking (don't overcommit)
    score += calculate_blocking_value(game, positions) * 8;
    
    // If little territory left, prioritize any expansion
    if total_empty < 100 {
        score += positions.len() as i32 * 150; // High value for any territory
    }
    
    score
}

fn evaluate_balanced_play(game: &GameState, positions: &[(usize, usize)], our_territory: i32, enemy_territory: i32) -> i32 {
    let mut score = 0;
    
    // Balanced approach
    score += calculate_expansion_efficiency(game, positions) * 10;
    score += calculate_blocking_value(game, positions) * 15;
    
    // Slight preference based on who's ahead
    if our_territory > enemy_territory {
        score += calculate_safe_expansion_bonus(game, positions) * 5;
    } else {
        let min_enemy_distance = min_distance_to_enemy_territory(game, positions);
        score += (20 - min_enemy_distance) * 4;
    }
    score
}

// ---------------------------------HELPER FUNCTIONS---------------------------------

fn get_piece_positions(game: &GameState, offset_x: usize, offset_y: usize) -> Vec<(usize, usize)> {
    let mut positions = Vec::new();
    for dy in 0..game.piece.len() {
        for dx in 0..game.piece[0].len() {
            if game.piece[dy][dx] != '.' {
                positions.push((offset_x + dx, offset_y + dy));
            }
        }
    }
    positions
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

fn count_empty_cells(game: &GameState) -> i32 {
    let mut count = 0;
    for row in &game.map {
        for &cell in row {
            if cell == '.' {
                count += 1;
            }
        }
    }
    count
}


fn calculate_expansion_potential(positions: &[(usize, usize)], game: &GameState) -> i32 {
    let mut potential = 0;
    
    for &(x, y) in positions {
        // Count empty adjacent cells
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 { continue; }
                
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    if game.map[ny as usize][nx as usize] == '.' {
                        potential += 1;
                    }
                }
            }
        }
    }
    
    potential
}

fn calculate_blocking_value(game: &GameState, positions: &[(usize, usize)]) -> i32 {
    let mut blocking_value = 0;
    
    for &(x, y) in positions {
        // Check if this position blocks enemy expansion
        let mut enemy_adjacent = 0;
        let mut empty_behind_enemy = 0;
        
        // 7*7 grid around the piece
        for dx in -3..=3 {  
            for dy in -3..=3 {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {

                    let cell = game.map[ny as usize][nx as usize];
                    
                    if cell == game.enemy_char || cell == game.enemy_last_char {
                        enemy_adjacent += 1;
                        
                        // Check for empty space behind enemy (what we're blocking) - 3*3 around each enemy cell
                        for dx2 in -1..=1 {
                            for dy2 in -1..=1 {
                                let nx2 = nx + dx2;
                                let ny2 = ny + dy2;
                                
                                if nx2 >= 0 && ny2 >= 0 && 
                                   (nx2 as usize) < game.map[0].len() && 
                                   (ny2 as usize) < game.map.len() {
                                    if game.map[ny2 as usize][nx2 as usize] == '.' {
                                        empty_behind_enemy += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        blocking_value += enemy_adjacent * (1 + empty_behind_enemy);
    }
    blocking_value
}

fn calculate_connectivity_bonus(game: &GameState, positions: &[(usize, usize)]) -> i32 {
    let mut connectivity = 0;
    
    for &(x, y) in positions {
        // Count adjacent friendly territory
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 { continue; }
                
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    let cell = game.map[ny as usize][nx as usize];
                    if cell == game.player_char || cell == game.player_last_char {
                        connectivity += 1;
                    }
                }
            }
        }
    }
    
    connectivity
}

fn min_distance_to_enemy_territory(game: &GameState, positions: &[(usize, usize)]) -> i32 {
    let mut min_dist = i32::MAX;
    
    for &(px, py) in positions {
        for (row_idx, row) in game.map.iter().enumerate() {
            for (col_idx, &cell) in row.iter().enumerate() {
                if cell == game.enemy_char || cell == game.enemy_last_char {
                    let dist = (px as i32 - col_idx as i32).abs() + (py as i32 - row_idx as i32).abs();
                    min_dist = min_dist.min(dist);
                }
            }
        }
    }
    
    if min_dist == i32::MAX { 20 } else { min_dist }
}

fn calculate_expansion_efficiency(game: &GameState, positions: &[(usize, usize)]) -> i32 {
    let mut efficiency = 0;
    
    // Prefer moves that create more perimeter for future expansion
    for &(x, y) in positions {
        let mut adjacent_empty = 0;
        
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 { continue; }
                
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    if game.map[ny as usize][nx as usize] == '.' {
                        adjacent_empty += 1;
                    }
                }
            }
        }
        efficiency += adjacent_empty;
    }
    
    efficiency
}

fn calculate_safe_expansion_bonus(game: &GameState, positions: &[(usize, usize)]) -> i32 {
    let mut safety = 0;
    
    for &(x, y) in positions {
        let mut enemy_nearby = false;
        
        // Check if enemy is within 3 cells
        for dx in -3..=3 {
            for dy in -3..=3 {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {
                    let cell = game.map[ny as usize][nx as usize];
                    if cell == game.enemy_char || cell == game.enemy_last_char {
                        enemy_nearby = true;
                        break;
                    }
                }
            }
            if enemy_nearby { break; }
        }
        
        if !enemy_nearby {
            safety += 1;
        }
    }
    
    safety
}

fn calculate_region_size_bonus(game: &GameState, positions: &[(usize, usize)]) -> i32 {
    
    let mut bonus = 0;
    
    // Loop through all positions of the piece
    for &(x, y) in positions {
        let mut connected_size = 0;
        
        // Count connected friendly territory (simplified BFS) - It creates like a grid around the piece 
        for dx in -2..=2 {
            for dy in -2..=2 {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                
                // Check bounds (Valdation)
                if nx >= 0 && ny >= 0 && 
                   (nx as usize) < game.map[0].len() && 
                   (ny as usize) < game.map.len() {

                    // Check if it's a friendly cell and count it
                    let cell = game.map[ny as usize][nx as usize];
                    if cell == game.player_char || cell == game.player_last_char {
                        connected_size += 1;
                    }
                }
            }
        }
        bonus += connected_size / 3; // Bonus for connecting to large regions
    }
    bonus
}

fn is_too_close_to_edge(positions: &[(usize, usize)], map_width: usize, map_height: usize) -> bool {
    for &(x, y) in positions {
        if x < 2 || y < 2 || x >= map_width - 2 || y >= map_height - 2 {
            return true;
        }
    }
    false
}