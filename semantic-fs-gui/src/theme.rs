use iced::widget::{
    button, container, scrollable,
    scrollable::{Rail, Scroller},
    text_input,
};
use iced::{Background, Border, Color, Shadow, Theme, Vector, border::Radius};

pub struct TerminalPalette;

impl TerminalPalette {
    pub const BG: Color = Color::from_rgb(0.05, 0.05, 0.05);
    pub const BG_ALT: Color = Color::from_rgb(0.10, 0.10, 0.10);

    pub const FG: Color = Color::from_rgb(0.92, 0.92, 0.92);
    pub const FG_DIM: Color = Color::from_rgb(0.55, 0.55, 0.55);

    pub const BORDER: Color = Color::from_rgb(0.158, 0.158, 0.158);
    pub const BORDER_HL: Color = Color::from_rgb(0.30, 0.65, 0.30);

    pub const ACCENT: Color = Color::from_rgb(0.15, 0.80, 0.15);
    pub const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.2);
}

const STANDARD_RADIUS: Radius = Radius {
    top_left: 2.0,
    top_right: 2.0,
    bottom_right: 2.0,
    bottom_left: 2.0,
};

const TERMINAL_SHADOW: Shadow = Shadow {
    color: TerminalPalette::SHADOW,
    offset: Vector::new(0.0, 1.0),
    blur_radius: 2.0,
};

const TERMINAL_NO_BORDER: Border = Border {
    radius: STANDARD_RADIUS,
    width: 0.0,
    color: TerminalPalette::BORDER,
};

const TERMINAL_BORDER: Border = Border {
    radius: STANDARD_RADIUS,
    width: 1.0,
    color: TerminalPalette::BORDER,
};

const TERMINAL_SCROLL_RAIL: Rail = Rail {
    background: Some(Background::Color(TerminalPalette::BG_ALT)),
    border: Border {
        radius: STANDARD_RADIUS,
        width: 0.0,
        color: TerminalPalette::BORDER,
    },
    scroller: Scroller {
        color: TerminalPalette::FG_DIM,
        border: Border {
            radius: STANDARD_RADIUS,
            width: 0.0,
            color: TerminalPalette::BORDER,
        },
    },
};

pub fn app_container_style<'a>(_: &Theme) -> container::Style {
    container::Style {
        text_color: Some(TerminalPalette::FG),
        background: Some(Background::from(TerminalPalette::BG)),
        border: TERMINAL_NO_BORDER,
        shadow: TERMINAL_SHADOW,
    }
}

pub fn text_input_style<'a>(_: &Theme, _: text_input::Status) -> text_input::Style {
    text_input::Style {
        background: Background::from(TerminalPalette::BG),
        icon: TerminalPalette::FG,
        placeholder: TerminalPalette::FG_DIM,
        value: TerminalPalette::FG,
        selection: TerminalPalette::ACCENT,
        border: TERMINAL_BORDER,
    }
}

pub fn button_style<'a>(_: &'a Theme, _: button::Status) -> button::Style {
    button::Style {
        text_color: TerminalPalette::FG,
        background: Some(Background::from(TerminalPalette::BG)),
        border: TERMINAL_BORDER,
        shadow: TERMINAL_SHADOW,
    }
}

pub fn scrollable_style<'a>(_: &'a Theme, _: scrollable::Status) -> scrollable::Style {
    scrollable::Style {
        gap: Some(Background::Color(TerminalPalette::BG)),
        container: container::Style {
            text_color: Some(TerminalPalette::FG),
            background: Some(Background::from(TerminalPalette::BG)),
            border: TERMINAL_NO_BORDER,
            shadow: TERMINAL_SHADOW,
        },
        vertical_rail: TERMINAL_SCROLL_RAIL,
        horizontal_rail: TERMINAL_SCROLL_RAIL,
    }
}
