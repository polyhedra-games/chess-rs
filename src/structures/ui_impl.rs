use crate::constants::*;
use crate::helpers::{draw_piece_sprite, draw_rounded_rect};
use crate::structures::{Game, State, UI};
use chess::{Color as ChessColor, Piece};
use macroquad::prelude::*;

impl UI {
    pub fn new() -> Self {
        Self
    }

    pub fn show_game_ui(&self, game: &mut Game, ui_font: &Font, piece_texture: &Texture2D) {
        draw_text_with_font("CHESS-RS", 704.0, 67.0, 24, COLOR_WT, ui_font);
        draw_line(704.0, 88.0, 928.0, 88.0, 1.0, COLOR_FG);
        self.draw_status(game, ui_font, piece_texture);
        self.draw_last_move(game, ui_font);

        if self.button(
            Rect::new(704.0, 526.0, 224.0, 50.0),
            "NEW GAME",
            ui_font,
            true,
        ) {
            game.reset();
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

    fn draw_last_move(&self, game: &Game, font: &Font) {
        draw_text_with_font("LAST MOVE", 704.0, 294.0, 12, COLOR_WT, font);
        draw_line(704.0, 309.0, 928.0, 309.0, 1.0, COLOR_FG);

        if let Some(last_move) = game.last_move() {
            let source = last_move.get_source().to_string().to_uppercase();
            let destination = last_move.get_dest().to_string().to_uppercase();
            let source_rect = Rect::new(704.0, 330.0, 74.0, 48.0);
            let destination_rect = Rect::new(842.0, 330.0, 86.0, 48.0);
            draw_rounded_rect(
                source_rect.x,
                source_rect.y,
                source_rect.w,
                source_rect.h,
                5.0,
                COLOR_BK,
            );
            draw_rounded_rect(
                destination_rect.x,
                destination_rect.y,
                destination_rect.w,
                destination_rect.h,
                5.0,
                COLOR_BK,
            );
            draw_centered_text(&source, source_rect, 18, COLOR_WT, font);
            draw_centered_text(&destination, destination_rect, 18, COLOR_WT, font);
            draw_centered_text("→", Rect::new(786.0, 330.0, 52.0, 48.0), 20, COLOR_MV, font);
        } else {
            draw_text_with_font("NO MOVES YET", 704.0, 358.0, 12, COLOR_HV, font);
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
