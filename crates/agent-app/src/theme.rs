use iced::widget::{button, container};
use iced::{Background, Border, Color};

pub const BG_APP: Color = Color::from_rgb8(0x0B, 0x10, 0x1B);
pub const BG_CARD: Color = Color::from_rgb8(0x12, 0x19, 0x28);
pub const BG_CARD_ALT: Color = Color::from_rgb8(0x16, 0x1F, 0x32);
pub const INK: Color = Color::from_rgb8(0xF1, 0xF5, 0xF9);
pub const INK_DIM: Color = Color::from_rgb8(0x94, 0xA3, 0xB8);
pub const INK_FAINT: Color = Color::from_rgb8(0x64, 0x74, 0x8B);
pub const ACCENT: Color = Color::from_rgb8(0x38, 0xBD, 0xF8);
pub const WAIT_AMBER: Color = Color::from_rgb8(0xFB, 0xBF, 0x24);
pub const GREEN_OK: Color = Color::from_rgb8(0x4A, 0xDE, 0x80);

pub fn edge(alpha: f32) -> Color {
    Color {
        r: 1.0,
        g: 1.0,
        b: 1.0,
        a: alpha,
    }
}

pub fn app_shell_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_APP)),
        text_color: Some(INK),
        ..Default::default()
    }
}

pub fn tooltip_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CARD_ALT)),
        text_color: Some(INK),
        border: Border {
            color: edge(0.14),
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}

/// The frame around the studio, so it reads as its own panel above the list.
pub fn stage_frame_style(_theme: &iced::Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb8(0x07, 0x0B, 0x14))),
        border: Border {
            color: edge(0.10),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn card_style(
    highlight: Option<Color>,
    expanded: bool,
) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| {
        let border_col = match highlight {
            Some(c) => Color { a: 0.45, ..c },
            None if expanded => Color { a: 0.35, ..ACCENT },
            None => edge(0.07),
        };
        container::Style {
            background: Some(Background::Color(if expanded {
                BG_CARD_ALT
            } else {
                BG_CARD
            })),
            border: Border {
                color: border_col,
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn pill_style(bg: Color, border_col: Color) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn chip_btn_style(active: bool) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = if active {
            Color { a: 0.20, ..ACCENT }
        } else if hovered {
            edge(0.11)
        } else {
            edge(0.05)
        };
        let border = if active {
            Color { a: 0.45, ..ACCENT }
        } else {
            edge(0.09)
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active {
                ACCENT
            } else if hovered {
                INK
            } else {
                INK_DIM
            },
            border: Border {
                color: border,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn row_btn_style() -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if hovered {
                edge(0.03)
            } else {
                Color::TRANSPARENT
            })),
            text_color: INK,
            border: Border::default(),
            ..Default::default()
        }
    }
}
