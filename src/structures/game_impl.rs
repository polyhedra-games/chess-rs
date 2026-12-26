use crate::constants::*;
use crate::helpers::draw_piece_sprite;
use crate::structures::{Difficulty, Game, GameMode, State};
use chess::{Board, BoardStatus, ChessMove, Color, File, MoveGen, Piece, Rank, Square};
use macroquad::prelude::*;
use pleco::bots::IterativeSearcher;
use pleco::tools::Searcher;
use std::str::FromStr;
use std::sync::mpsc::{self, TryRecvError};

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            board: Board::default(),
            mode: GameMode::Pvp,
            player_color: Color::White,
            difficulty: Difficulty::Hard,
            legal_moves: Vec::new(),
            selected: None,
            hovering_over: None,
            drag_source: None,
            last_move: None,
            san_moves: Vec::new(),
            history: Vec::new(),
            engine_search: None,
            engine_error: None,
        };
        game.refresh_moves();
        game
    }

    pub fn state(&self) -> State {
        match self.board.status() {
            BoardStatus::Ongoing => State::Playing,
            BoardStatus::Checkmate => State::Checkmate(!self.board.side_to_move()),
            BoardStatus::Stalemate => State::Stalemate,
        }
    }

    pub fn side_to_move(&self) -> Color {
        self.board.side_to_move()
    }

    pub fn in_check(&self) -> bool {
        self.board.checkers().popcnt() > 0
    }

    pub fn move_history(&self) -> &[String] {
        &self.san_moves
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn move_count(&self) -> usize {
        self.history.len() / 2 + 1
    }

    pub fn is_engine_thinking(&self) -> bool {
        self.engine_search.is_some()
    }

    pub fn engine_error(&self) -> Option<&str> {
        self.engine_error.as_deref()
    }

    pub fn mode(&self) -> GameMode {
        self.mode
    }

    pub fn is_engine_turn(&self) -> bool {
        self.mode == GameMode::Pve && self.board.side_to_move() != self.player_color
    }

    pub fn start_new_game(&mut self, mode: GameMode, player_color: Color, difficulty: Difficulty) {
        self.mode = mode;
        self.player_color = player_color;
        self.difficulty = difficulty;
        self.reset();
    }

    pub fn reset(&mut self) {
        self.board = Board::default();
        self.selected = None;
        self.hovering_over = None;
        self.drag_source = None;
        self.last_move = None;
        self.san_moves.clear();
        self.history.clear();
        self.engine_search = None;
        self.engine_error = None;
        self.refresh_moves();
    }

    pub fn undo(&mut self) {
        self.engine_search = None;
        self.engine_error = None;
        let move_count = match self.mode {
            GameMode::Pvp => 1,
            GameMode::Pve
                if self.board.side_to_move() == self.player_color && self.history.len() >= 2 =>
            {
                2
            }
            GameMode::Pve => 1,
        };
        for _ in 0..move_count {
            self.undo_last_move();
        }
    }

    fn undo_last_move(&mut self) {
        if let Some((board, last_move)) = self.history.pop() {
            self.board = board;
            self.last_move = last_move;
            self.san_moves.pop();
            self.selected = None;
            self.drag_source = None;
            self.refresh_moves();
        }
    }

    fn refresh_moves(&mut self) {
        self.legal_moves = MoveGen::new_legal(&self.board).collect();
    }

    fn select(&mut self, square: Square) {
        if self.board.color_on(square) == Some(self.board.side_to_move()) {
            self.selected = Some(square);
        } else {
            self.selected = None;
        }
    }

    fn play_to(&mut self, target: Square) {
        let Some(source) = self.selected else {
            self.select(target);
            return;
        };

        let matching: Vec<ChessMove> = self
            .legal_moves
            .iter()
            .copied()
            .filter(|mv| mv.get_source() == source && mv.get_dest() == target)
            .collect();

        if matching.is_empty() {
            self.select(target);
            return;
        }

        let chess_move = matching
            .iter()
            .copied()
            .find(|mv| mv.get_promotion() == Some(Piece::Queen))
            .unwrap_or(matching[0]);

        self.apply_move(chess_move);
    }

    fn apply_move(&mut self, chess_move: ChessMove) {
        let notation = move_notation(&self.board, &self.legal_moves, chess_move);
        self.history.push((self.board, self.last_move));
        self.board = self.board.make_move_new(chess_move);
        self.last_move = Some(chess_move);
        self.san_moves.push(notation);
        self.selected = None;
        self.refresh_moves();
    }

    pub fn mouse_handling(&mut self) {
        self.hovering_over = square_at(mouse_position());

        self.poll_engine_search();

        if self.state() != State::Playing {
            self.drag_source = None;
            return;
        }

        if self.is_engine_turn() {
            self.selected = None;
            self.drag_source = None;
            if self.engine_search.is_none() && self.engine_error.is_none() {
                self.start_engine_search();
            }
            return;
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            match self.hovering_over {
                Some(square) if self.board.color_on(square) == Some(self.board.side_to_move()) => {
                    self.select(square);
                    self.drag_source = Some(square);
                }
                Some(square) if self.selected.is_some() => {
                    self.play_to(square);
                    self.drag_source = None;
                }
                Some(square) => self.select(square),
                None => {
                    self.selected = None;
                    self.drag_source = None;
                }
            }
        }

        if is_mouse_button_released(MouseButton::Left) {
            if let Some(source) = self.drag_source.take() {
                if self.hovering_over != Some(source) {
                    if let Some(destination) = self.hovering_over {
                        self.selected = Some(source);
                        self.play_to(destination);
                    } else {
                        self.selected = None;
                    }
                }
            }
        }
    }

    fn start_engine_search(&mut self) {
        let fen = self.board.to_string();
        let difficulty = self.difficulty;
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let result = find_engine_move(&fen, difficulty);
            let _ = sender.send(result);
        });
        self.engine_search = Some(receiver);
    }

    fn poll_engine_search(&mut self) {
        let Some(receiver) = self.engine_search.as_ref() else {
            return;
        };
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => {
                Err("Pleco search stopped without returning a move.".to_string())
            }
        };
        self.engine_search = None;

        if self.state() != State::Playing || !self.is_engine_turn() {
            return;
        }
        match result {
            Ok(chess_move) if self.legal_moves.contains(&chess_move) => {
                self.engine_error = None;
                self.apply_move(chess_move);
            }
            Ok(chess_move) => {
                self.engine_error = Some(format!("Pleco returned illegal move {chess_move}."));
            }
            Err(error) => {
                eprintln!("Pleco engine error: {error}");
                self.engine_error = Some(error);
            }
        }
    }

    pub fn show(&self, board_texture: &Texture2D, piece_texture: &Texture2D) {
        draw_texture_ex(
            board_texture,
            BOARD_X,
            BOARD_Y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(BOARD_IMAGE_WIDTH, BOARD_IMAGE_HEIGHT)),
                source: Some(Rect::new(0.0, 0.0, 248.0, 248.0)),
                ..Default::default()
            },
        );
        let checked_king = if self.board.checkers().popcnt() > 0 {
            Some(self.board.king_square(self.board.side_to_move()))
        } else {
            None
        };

        for rank_index in 0..8 {
            for file_index in 0..8 {
                let square = Square::make_square(
                    Rank::from_index(7 - rank_index),
                    File::from_index(file_index),
                );
                let x = BOARD_GRID_X + file_index as f32 * BOARD_CELL_SIZE;
                let y = BOARD_GRID_Y + rank_index as f32 * BOARD_CELL_SIZE;
                let mut highlight = None;
                if self
                    .last_move
                    .is_some_and(|mv| mv.get_source() == square || mv.get_dest() == square)
                {
                    highlight = Some(COLOR_HV);
                }
                if checked_king == Some(square) {
                    highlight = Some(COLOR_HV);
                }
                if self.selected == Some(square) {
                    highlight = Some(COLOR_MV);
                }
                if self.hovering_over == Some(square) && self.selected != Some(square) {
                    highlight = Some(COLOR_HV);
                }

                if let Some(color) = highlight {
                    draw_rectangle(
                        x,
                        y,
                        BOARD_CELL_SIZE,
                        BOARD_CELL_SIZE,
                        macroquad::prelude::Color::new(color.r, color.g, color.b, 0.38),
                    );
                }

                if let Some(piece) = self.board.piece_on(square)
                    && self.drag_source != Some(square)
                {
                    draw_piece_sprite(
                        piece_texture,
                        piece,
                        self.board.color_on(square).unwrap(),
                        x + (BOARD_CELL_SIZE - PIECE_DISPLAY_SIZE) / 2.0,
                        y + (BOARD_CELL_SIZE - PIECE_DISPLAY_SIZE) / 2.0,
                        PIECE_DISPLAY_SIZE,
                    );
                }
            }
        }

        if let Some(source) = self.drag_source {
            if is_mouse_button_down(MouseButton::Left) {
                if let Some(piece) = self.board.piece_on(source) {
                    let (mouse_x, mouse_y) = mouse_position();
                    draw_piece_sprite(
                        piece_texture,
                        piece,
                        self.board.color_on(source).unwrap(),
                        mouse_x - PIECE_DISPLAY_SIZE / 2.0,
                        mouse_y - PIECE_DISPLAY_SIZE / 2.0,
                        PIECE_DISPLAY_SIZE,
                    );
                }
            }
        }

        if let Some(selected) = self.selected {
            for chess_move in self
                .legal_moves
                .iter()
                .filter(|mv| mv.get_source() == selected)
            {
                let square = chess_move.get_dest();
                let file = square.get_file().to_index();
                let rank = 7 - square.get_rank().to_index();
                let x = BOARD_GRID_X + file as f32 * BOARD_CELL_SIZE + BOARD_CELL_SIZE / 2.0;
                let y = BOARD_GRID_Y + rank as f32 * BOARD_CELL_SIZE + BOARD_CELL_SIZE / 2.0;
                if self.board.piece_on(square).is_some() {
                    draw_circle_lines(x, y, BOARD_CELL_SIZE * 0.43, 4.0, COLOR_MV);
                } else {
                    draw_circle(x, y, BOARD_CELL_SIZE * 0.11, COLOR_MV);
                }
            }
        }
    }
}

fn find_engine_move(fen: &str, difficulty: Difficulty) -> Result<ChessMove, String> {
    let board = pleco::Board::from_fen(fen)
        .map_err(|error| format!("Could not convert position for Pleco: {error:?}"))?;
    let best_move = IterativeSearcher::best_move(board, difficulty.search_depth());
    ChessMove::from_str(&best_move.stringify())
        .map_err(|error| format!("Pleco returned an invalid move: {error}"))
}

fn square_at((mx, my): (f32, f32)) -> Option<Square> {
    let file = ((mx - BOARD_GRID_X) / BOARD_CELL_SIZE).floor() as i32;
    let row = ((my - BOARD_GRID_Y) / BOARD_CELL_SIZE).floor() as i32;
    if !(0..8).contains(&file) || !(0..8).contains(&row) {
        return None;
    }
    Some(Square::make_square(
        Rank::from_index((7 - row) as usize),
        File::from_index(file as usize),
    ))
}

fn move_notation(board: &Board, legal_moves: &[ChessMove], chess_move: ChessMove) -> String {
    let source = chess_move.get_source();
    let destination = chess_move.get_dest();
    let piece = board
        .piece_on(source)
        .expect("a legal chess move must start on a piece");

    if piece == Piece::King
        && source
            .get_file()
            .to_index()
            .abs_diff(destination.get_file().to_index())
            == 2
    {
        let mut notation = if destination.get_file().to_index() > source.get_file().to_index() {
            "O-O".to_string()
        } else {
            "O-O-O".to_string()
        };
        append_check_suffix(&mut notation, board.make_move_new(chess_move));
        return notation;
    }

    let mut notation = String::new();
    if piece != Piece::Pawn {
        notation.push(match piece {
            Piece::King => 'K',
            Piece::Queen => 'Q',
            Piece::Rook => 'R',
            Piece::Bishop => 'B',
            Piece::Knight => 'N',
            Piece::Pawn => unreachable!(),
        });

        let alternatives: Vec<Square> = legal_moves
            .iter()
            .filter(|candidate| {
                candidate.get_source() != source
                    && candidate.get_dest() == destination
                    && board.piece_on(candidate.get_source()) == Some(piece)
            })
            .map(|candidate| candidate.get_source())
            .collect();

        if !alternatives.is_empty() {
            let shares_file = alternatives
                .iter()
                .any(|square| square.get_file() == source.get_file());
            let shares_rank = alternatives
                .iter()
                .any(|square| square.get_rank() == source.get_rank());
            if !shares_file {
                notation.push(file_character(source));
            } else if !shares_rank {
                notation.push(rank_character(source));
            } else {
                notation.push(file_character(source));
                notation.push(rank_character(source));
            }
        }
    }

    let is_capture = board.piece_on(destination).is_some()
        || (piece == Piece::Pawn && source.get_file() != destination.get_file());
    if piece == Piece::Pawn && is_capture {
        notation.push(file_character(source));
    }
    if is_capture {
        notation.push('x');
    }
    notation.push_str(&destination.to_string());

    if let Some(promotion) = chess_move.get_promotion() {
        notation.push('=');
        notation.push(match promotion {
            Piece::Queen => 'Q',
            Piece::Rook => 'R',
            Piece::Bishop => 'B',
            Piece::Knight => 'N',
            Piece::King | Piece::Pawn => unreachable!(),
        });
    }

    append_check_suffix(&mut notation, board.make_move_new(chess_move));
    notation
}

fn file_character(square: Square) -> char {
    (b'a' + square.get_file().to_index() as u8) as char
}

fn rank_character(square: Square) -> char {
    (b'1' + square.get_rank().to_index() as u8) as char
}

fn append_check_suffix(notation: &mut String, resulting_board: Board) {
    if resulting_board.status() == BoardStatus::Checkmate {
        notation.push('#');
    } else if resulting_board.checkers().popcnt() > 0 {
        notation.push('+');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pleco_finds_a_legal_reply_and_undo_restores_the_human_turn() {
        let mut game = Game::new();
        game.start_new_game(GameMode::Pve, Color::White, Difficulty::Max);
        game.select(Square::E2);
        game.play_to(Square::E4);

        game.start_engine_search();
        while game.engine_search.is_some() {
            game.poll_engine_search();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        game.poll_engine_search();

        assert_eq!(game.engine_error, None);
        game.undo();

        assert_eq!(game.side_to_move(), Color::White);
        assert!(game.move_history().is_empty());
        assert_eq!(game.board.piece_on(Square::E2), Some(Piece::Pawn));
    }

    #[test]
    fn pve_settings_choose_the_engine_color_and_search_level() {
        let mut game = Game::new();
        game.start_new_game(GameMode::Pve, Color::Black, Difficulty::Hard);

        assert!(game.is_engine_turn());
        assert_eq!(game.difficulty, Difficulty::Hard);
        assert_eq!(Difficulty::VeryEasy.search_depth(), 2);
        assert_eq!(Difficulty::Hard.search_depth(), 4);
        assert_eq!(Difficulty::Max.search_depth(), 6);

        game.start_new_game(GameMode::Pve, Color::White, Difficulty::VeryEasy);
        assert!(!game.is_engine_turn());
        assert_eq!(game.difficulty, Difficulty::VeryEasy);
    }

    #[test]
    fn board_clicks_map_to_the_asset_grid() {
        let half_cell = BOARD_CELL_SIZE / 2.0;
        assert_eq!(
            square_at((BOARD_GRID_X + half_cell, BOARD_GRID_Y + half_cell)),
            Some(Square::A8)
        );
        assert_eq!(
            square_at((
                BOARD_GRID_X + BOARD_CELL_SIZE * 7.5,
                BOARD_GRID_Y + BOARD_CELL_SIZE * 7.5,
            )),
            Some(Square::H1)
        );
        assert_eq!(square_at((BOARD_X, BOARD_Y)), None);
        assert!((BOARD_Y + BOARD_IMAGE_HEIGHT / 2.0 - WINDOW_HEIGHT as f32 / 2.0).abs() < 0.01);
    }

    #[test]
    fn legal_move_and_undo_restore_the_position() {
        let mut game = Game::new();

        game.select(Square::E2);
        game.play_to(Square::E4);

        assert_eq!(game.board.piece_on(Square::E4), Some(Piece::Pawn));
        assert_eq!(game.side_to_move(), Color::Black);
        assert_eq!(game.move_count(), 1);
        assert!(game.can_undo());

        game.undo();

        assert_eq!(game.board.piece_on(Square::E2), Some(Piece::Pawn));
        assert_eq!(game.side_to_move(), Color::White);
        assert!(!game.can_undo());
    }

    #[test]
    fn move_history_uses_san_and_tracks_undo_and_reset() {
        let mut game = Game::new();
        for (from, to) in [
            (Square::E2, Square::E4),
            (Square::E7, Square::E5),
            (Square::G1, Square::F3),
            (Square::B8, Square::C6),
            (Square::F1, Square::B5),
        ] {
            game.select(from);
            game.play_to(to);
        }

        assert_eq!(game.move_history(), ["e4", "e5", "Nf3", "Nc6", "Bb5"]);
        game.undo();
        assert_eq!(game.move_history(), ["e4", "e5", "Nf3", "Nc6"]);
        game.reset();
        assert!(game.move_history().is_empty());
    }

    #[test]
    fn move_history_marks_captures_castling_and_mate() {
        let mut game = Game::new();
        for (from, to) in [
            (Square::E2, Square::E4),
            (Square::D7, Square::D5),
            (Square::E4, Square::D5),
            (Square::D8, Square::D5),
        ] {
            game.select(from);
            game.play_to(to);
        }
        assert_eq!(game.move_history(), ["e4", "d5", "exd5", "Qxd5"]);

        game.reset();
        for (from, to) in [
            (Square::F2, Square::F3),
            (Square::E7, Square::E5),
            (Square::G2, Square::G4),
            (Square::D8, Square::H4),
        ] {
            game.select(from);
            game.play_to(to);
        }
        assert_eq!(game.move_history(), ["f3", "e5", "g4", "Qh4#"]);

        game.reset();
        for (from, to) in [
            (Square::E2, Square::E4),
            (Square::E7, Square::E5),
            (Square::G1, Square::F3),
            (Square::B8, Square::C6),
            (Square::F1, Square::C4),
            (Square::G8, Square::F6),
            (Square::E1, Square::G1),
        ] {
            game.select(from);
            game.play_to(to);
        }
        assert_eq!(game.move_history().last().map(String::as_str), Some("O-O"));
    }
}
