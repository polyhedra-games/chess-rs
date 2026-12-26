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
        self.draw_status(game, ui_font, piece_texture);
        self.draw_move_history(game, ui_font);

        if self.button(
            Rect::new(880.0, 657.5, 280.0, 62.5),
            "NEW GAME",
            ui_font,
            true,
        ) {
            game.reset();
            self.history_scroll = 0;
        }
        if self.button(
            Rect::new(880.0, 737.5, 280.0, 62.5),
            "UNDO MOVE",
            ui_font,
            game.can_undo(),
        ) {
            game.undo();
        }
    }

    fn draw_status(&self, game: &Game, ui_font: &Font, piece_texture: &Texture2D) {
        let card = Rect::new(880.0, 60.0, 280.0, 180.0);
        draw_rounded_rect(card.x, card.y, card.w, card.h, 10.0, COLOR_FG);

        let (color, title, subtitle) = match game.state() {
            State::Playing => {
                let color = game.side_to_move();
                let title = if color == ChessColor::White {
                    "WHITE TO MOVE"
                } else {
                    "BLACK TO MOVE"
                };
                let subtitle = if color == ChessColor::Black && game.engine_error().is_some() {
                    "ENGINE ERROR"
                } else if color == ChessColor::Black && game.is_engine_thinking() {
                    "ENGINE THINKING"
                } else if game.in_check() {
                    "IN CHECK"
                } else {
                    if color == ChessColor::White {
                        "YOUR TURN"
                    } else {
                        "ENGINE TURN"
                    }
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

        draw_piece_sprite(piece_texture, Piece::King, color, 902.5, 106.25, 60.0);
        draw_text_with_font(title, 972.5, 125.0, 20, COLOR_WT, ui_font);
        draw_text_with_font(subtitle, 972.5, 155.0, 18, COLOR_BK, ui_font);
        if let Some(error) = game.engine_error() {
            let short_error: String = error.chars().take(34).collect();
            draw_text_with_font(&short_error, 902.5, 180.0, 12, COLOR_HV, ui_font);
        }
        draw_circle(898.75, 202.5, 3.75, COLOR_MV);
        draw_text_with_font(
            &format!("MOVE {:02}", game.move_count()),
            912.5,
            207.5,
            16,
            COLOR_WT,
            ui_font,
        );
    }

    fn draw_move_history(&mut self, game: &Game, font: &Font) {
        const FIRST_ROW_Y: f32 = 325.0;
        const ROW_HEIGHT: f32 = 31.25;
        const VISIBLE_ROWS: usize = 8;
        const TRACK_HEIGHT: f32 = ROW_HEIGHT * VISIBLE_ROWS as f32;
        let moves = game.move_history();
        let row_count = moves.len().div_ceil(2);
        let max_scroll = row_count.saturating_sub(VISIBLE_ROWS);
        let list_rect = Rect::new(880.0, FIRST_ROW_Y, 280.0, TRACK_HEIGHT);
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

        draw_text_with_font("MOVE HISTORY", 880.0, 292.5, 18, COLOR_WT, font);
        draw_line(880.0, 311.25, 1160.0, 311.25, 1.0, COLOR_FG);

        if moves.is_empty() {
            draw_text_with_font(
                "NO MOVES YET",
                880.0,
                FIRST_ROW_Y + 22.5,
                18,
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
                let y = FIRST_ROW_Y + visible_index as f32 * ROW_HEIGHT + 22.5;
                draw_text_with_font(&format!("{}.", row + 1), 880.0, y, 16, COLOR_FG, font);
                draw_text_with_font(&moves[row * 2], 912.5, y, 18, COLOR_WT, font);
                if let Some(black_move) = moves.get(row * 2 + 1) {
                    draw_text_with_font(black_move, 1037.5, y, 18, COLOR_WT, font);
                }
            }

            if max_scroll > 0 {
                let thumb_height =
                    (TRACK_HEIGHT * VISIBLE_ROWS as f32 / row_count as f32).max(20.0);
                let thumb_y = FIRST_ROW_Y
                    + (TRACK_HEIGHT - thumb_height)
                        * (1.0 - self.history_scroll as f32 / max_scroll as f32);
                draw_rounded_rect(1155.0, FIRST_ROW_Y, 3.75, TRACK_HEIGHT, 1.875, COLOR_BK);
                draw_rounded_rect(1155.0, thumb_y, 3.75, thumb_height, 1.875, COLOR_FG);
            }
        }
    }

    fn button(&self, rect: Rect, label: &str, font: &Font, enabled: bool) -> bool {
        let (mx, my) = mouse_position();
        let hovered = enabled && rect.contains(vec2(mx, my));
        let bg_color = if hovered { COLOR_HV } else { COLOR_BK };
        let text_color = if enabled { COLOR_WT } else { COLOR_FG };
        draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 8.0, bg_color);
        draw_centered_text(label, rect, 20, text_color, font);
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
