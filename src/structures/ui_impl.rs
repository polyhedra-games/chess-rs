use crate::constants::*;
use crate::helpers::{draw_piece_sprite, draw_rounded_rect};
use crate::structures::{Game, State, UI};
use chess::{Color as ChessColor, Piece};
use macroquad::prelude::*;

impl UI {
    pub fn new() -> Self {
        Self { history_scroll: 0 }
    }

    pub fn show_game_ui(&mut self, game: &mut Game, ui_font: &Font, piece_texture: &Texture2D) {
        draw_text_with_font("CHESS-RS", 704.0, 67.0, 24, COLOR_WT, ui_font);
        draw_line(704.0, 88.0, 928.0, 88.0, 1.0, COLOR_FG);
        self.draw_status(game, ui_font, piece_texture);
        self.draw_move_history(game, ui_font);

        if self.button(
            Rect::new(704.0, 526.0, 224.0, 50.0),
            "NEW GAME",
            ui_font,
            true,
        ) {
            game.reset();
            self.history_scroll = 0;
        }
        if self.button(
            Rect::new(704.0, 590.0, 224.0, 50.0),
            "UNDO MOVE",
            ui_font,
            game.can_undo(),
        ) {
            game.undo();
        }
    }

    fn draw_status(&self, game: &Game, ui_font: &Font, piece_texture: &Texture2D) {
        let card = Rect::new(704.0, 108.0, 224.0, 144.0);
        draw_rounded_rect(card.x, card.y, card.w, card.h, 8.0, COLOR_FG);

        let (color, title, subtitle) = match game.state() {
            State::Playing => {
                let color = game.side_to_move();
                let title = if color == ChessColor::White {
                    "WHITE TO MOVE"
                } else {
                    "BLACK TO MOVE"
                };
                let subtitle = if game.in_check() {
                    "IN CHECK"
                } else {
                    "YOUR TURN"
                };
                (color, title, subtitle)
            }
            State::Checkmate(winner) => {
                let title = if winner == ChessColor::White {
                    "WHITE WINS"
                } else {
                    "BLACK WINS"
                };
                (winner, title, "CHECKMATE")
            }
            State::Stalemate => (ChessColor::White, "DRAW", "STALEMATE"),
        };

        draw_piece_sprite(piece_texture, Piece::King, color, 722.0, 145.0, 48.0);
        draw_text_with_font(title, 778.0, 160.0, 13, COLOR_WT, ui_font);
        draw_text_with_font(subtitle, 778.0, 184.0, 12, COLOR_BK, ui_font);
        draw_circle(719.0, 222.0, 3.0, COLOR_MV);
        draw_text_with_font(
            &format!("MOVE {:02}", game.move_count()),
            730.0,
            226.0,
            11,
            COLOR_WT,
            ui_font,
        );
    }

    fn draw_move_history(&mut self, game: &Game, font: &Font) {
        const FIRST_ROW_Y: f32 = 320.0;
        const ROW_HEIGHT: f32 = 22.0;
        const VISIBLE_ROWS: usize = 8;
        const TRACK_HEIGHT: f32 = ROW_HEIGHT * VISIBLE_ROWS as f32;
        let moves = game.move_history();
        let row_count = moves.len().div_ceil(2);
        let max_scroll = row_count.saturating_sub(VISIBLE_ROWS);
        let list_rect = Rect::new(704.0, FIRST_ROW_Y, 224.0, TRACK_HEIGHT);
        let (mx, my) = mouse_position();
        let (_, wheel_y) = mouse_wheel();
        if list_rect.contains(vec2(mx, my)) && wheel_y != 0.0 {
            let steps = wheel_y.abs().ceil() as usize;
            if wheel_y > 0.0 {
                self.history_scroll = self.history_scroll.saturating_add(steps).min(max_scroll);
            } else {
                self.history_scroll = self.history_scroll.saturating_sub(steps);
            }
        }
        self.history_scroll = self.history_scroll.min(max_scroll);

        draw_text_with_font("MOVE HISTORY", 704.0, 294.0, 12, COLOR_WT, font);
        draw_line(704.0, 309.0, 928.0, 309.0, 1.0, COLOR_FG);

        if moves.is_empty() {
            draw_text_with_font(
                "NO MOVES YET",
                704.0,
                FIRST_ROW_Y + 15.0,
                12,
                COLOR_HV,
                font,
            );
        } else {
            let first_row = row_count.saturating_sub(VISIBLE_ROWS + self.history_scroll);
            for visible_index in 0..VISIBLE_ROWS {
                let row = first_row + visible_index;
                if row >= row_count {
                    break;
                }
                let y = FIRST_ROW_Y + visible_index as f32 * ROW_HEIGHT + 15.0;
                draw_text_with_font(&format!("{}.", row + 1), 704.0, y, 11, COLOR_FG, font);
                draw_text_with_font(&moves[row * 2], 730.0, y, 12, COLOR_WT, font);
                if let Some(black_move) = moves.get(row * 2 + 1) {
                    draw_text_with_font(black_move, 830.0, y, 12, COLOR_WT, font);
                }
            }

            if max_scroll > 0 {
                let thumb_height =
                    (TRACK_HEIGHT * VISIBLE_ROWS as f32 / row_count as f32).max(16.0);
                let thumb_y = FIRST_ROW_Y
                    + (TRACK_HEIGHT - thumb_height)
                        * (1.0 - self.history_scroll as f32 / max_scroll as f32);
                draw_rounded_rect(924.0, FIRST_ROW_Y, 3.0, TRACK_HEIGHT, 1.5, COLOR_BK);
                draw_rounded_rect(924.0, thumb_y, 3.0, thumb_height, 1.5, COLOR_FG);
            }
        }
    }

    fn button(&self, rect: Rect, label: &str, font: &Font, enabled: bool) -> bool {
        let (mx, my) = mouse_position();
        let hovered = enabled && rect.contains(vec2(mx, my));
        let bg_color = if hovered { COLOR_HV } else { COLOR_BK };
        let text_color = if enabled { COLOR_WT } else { COLOR_FG };
        draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 6.0, bg_color);
        draw_centered_text(label, rect, 13, text_color, font);
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }
}

fn draw_text_with_font(text: &str, x: f32, y: f32, size: u16, color: Color, font: &Font) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

fn draw_centered_text(text: &str, rect: Rect, size: u16, color: Color, font: &Font) {
    let dimensions = measure_text(text, Some(font), size, 1.0);
    draw_text_with_font(
        text,
        rect.x + (rect.w - dimensions.width) / 2.0,
        rect.y + (rect.h + dimensions.height) / 2.0,
        size,
        color,
        font,
    );
}
