use iced::font::Weight;
use iced::widget::{button, container, progress_bar, slider, text_input};
use iced::{Border, Color, Font, Theme, color};

// Left panel: latte
pub const LATTE: Color = color!(0xE6D5BD);
pub const LATTE_LINE: Color = color!(0xB99F7E);
pub const INK: Color = color!(0x2E1B12);
pub const INK_SOFT: Color = color!(0x6A513E);
pub const CERAMIC: Color = color!(0xFCF9F4);
pub const BERRY: Color = color!(0x9C2F22);

// Right panel: espresso
pub const ESPRESSO: Color = color!(0x22140E);
pub const ESPRESSO_LINE: Color = color!(0x4A3327);
pub const FOAM: Color = color!(0xF5EADB);
pub const FOAM_SOFT: Color = color!(0xB9A08A);
pub const CREMA: Color = color!(0xDE9F52);
pub const CREMA_LIGHT: Color = color!(0xEBB46E);

pub const BODY: Font = Font::with_name("Malgun Gothic");
pub const BOLD: Font = Font {
    weight: Weight::Bold,
    ..BODY
};
pub const DIGITS: Font = Font::with_name("Bahnschrift");

pub fn theme() -> Theme {
    Theme::custom(
        "Dark Roast".to_string(),
        iced::theme::Palette {
            background: ESPRESSO,
            text: FOAM,
            primary: CREMA,
            success: CREMA_LIGHT,
            warning: CREMA,
            danger: BERRY,
        },
    )
}

pub fn latte(_: &Theme) -> container::Style {
    container::Style::default().background(LATTE).color(INK)
}

pub fn espresso(_: &Theme) -> container::Style {
    container::Style::default().background(ESPRESSO).color(FOAM)
}

pub fn request_input(_: &Theme, status: text_input::Status) -> text_input::Style {
    let (background, line) = match status {
        text_input::Status::Focused { .. } => (CERAMIC, INK),
        text_input::Status::Disabled => (LATTE, LATTE_LINE),
        _ => (CERAMIC, LATTE_LINE),
    };
    text_input::Style {
        background: background.into(),
        border: Border::default().rounded(10).width(1.5).color(line),
        icon: INK,
        placeholder: INK_SOFT,
        value: INK,
        selection: CREMA_LIGHT,
    }
}

pub fn ask(_: &Theme, status: button::Status) -> button::Style {
    let (background, text_color) = match status {
        button::Status::Active => (INK, FOAM),
        button::Status::Hovered | button::Status::Pressed => (ESPRESSO_LINE, FOAM),
        button::Status::Disabled => (LATTE_LINE, LATTE),
    };
    button::Style {
        background: Some(background.into()),
        text_color,
        border: Border::default().rounded(10),
        ..button::Style::default()
    }
}

pub fn recipe_slider(_: &Theme, status: slider::Status) -> slider::Style {
    let grabbed = !matches!(status, slider::Status::Active);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (INK.into(), LATTE_LINE.into()),
            width: 6.0,
            border: Border::default().rounded(3),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 11.0 },
            background: if grabbed {
                CREMA.into()
            } else {
                CERAMIC.into()
            },
            border_width: 3.0,
            border_color: INK,
        },
    }
}

pub fn step_bar(_: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: ESPRESSO_LINE.into(),
        bar: CREMA.into(),
        border: Border::default().rounded(2),
    }
}

pub fn primary(_: &Theme, status: button::Status) -> button::Style {
    let background = match status {
        button::Status::Hovered | button::Status::Pressed => CREMA_LIGHT,
        _ => CREMA,
    };
    button::Style {
        background: Some(background.into()),
        text_color: ESPRESSO,
        border: Border::default().rounded(26),
        ..button::Style::default()
    }
}

pub fn secondary(_: &Theme, status: button::Status) -> button::Style {
    let (text_color, line) = match status {
        button::Status::Hovered | button::Status::Pressed => (CREMA_LIGHT, CREMA),
        button::Status::Active => (FOAM, FOAM_SOFT),
        button::Status::Disabled => (color!(0x7D6656), ESPRESSO_LINE),
    };
    button::Style {
        background: None,
        text_color,
        border: Border::default().rounded(26).width(1.5).color(line),
        ..button::Style::default()
    }
}

pub fn outline(_: &Theme, status: button::Status) -> button::Style {
    let (text_color, line) = match status {
        button::Status::Active => (INK, INK_SOFT),
        button::Status::Hovered | button::Status::Pressed => (INK, INK),
        button::Status::Disabled => (LATTE_LINE, LATTE_LINE),
    };
    button::Style {
        background: None,
        text_color,
        border: Border::default().rounded(8).width(1.0).color(line),
        ..button::Style::default()
    }
}

pub fn quiet(_: &Theme, status: button::Status) -> button::Style {
    button::Style {
        background: None,
        text_color: match status {
            button::Status::Hovered | button::Status::Pressed => CREMA_LIGHT,
            _ => FOAM,
        },
        ..button::Style::default()
    }
}
