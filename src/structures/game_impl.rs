use crate::constants::*;
use crate::helpers::draw_piece_sprite;
use crate::structures::{Game, State};
use chess::{Board, BoardStatus, ChessMove, Color, File, MoveGen, Piece, Rank, Square};
use macroquad::prelude::*;

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            board: Board::default(),
            legal_moves: Vec::new(),
            selected: None,
            hovering_over: None,
            last_move: None,
            history: Vec::new(),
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

    pub fn last_move(&self) -> Option<ChessMove> {
        self.last_move
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty()
    }

    pub fn move_count(&self) -> usize {
        self.history.len() / 2 + 1
    }

    pub fn reset(&mut self) {
        self.board = Board::default();
        self.selected = None;
        self.hovering_over = None;
        self.last_move = None;
        self.history.clear();
        self.refresh_moves();
    }

    pub fn undo(&mut self) {
        if let Some((board, last_move)) = self.history.pop() {
            self.board = board;
            self.last_move = last_move;
            self.selected = None;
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

        self.history.push((self.board, self.last_move));
        self.board = self.board.make_move_new(chess_move);
        self.last_move = Some(chess_move);
        self.selected = None;
        self.refresh_moves();
    }

    pub fn mouse_handling(&mut self) {
        self.hovering_over = square_at(mouse_position());

        if self.state() == State::Playing && is_mouse_button_pressed(MouseButton::Left) {
            if let Some(square) = self.hovering_over {
                self.play_to(square);
            } else {
                self.selected = None;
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

                if let Some(piece) = self.board.piece_on(square) {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
