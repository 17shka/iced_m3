//! Loading indicators show the progress of a process for a short wait time

mod circular;
#[cfg(feature = "shapes")]
mod morph;

pub use circular::CircularLoadingIndicator;
#[cfg(feature = "shapes")]
pub use morph::LoadingIndicator;

use iced::Color;

use crate::theme::ColorScheme;

pub(crate) mod constants {
    use iced::Pixels;

    pub const DEFAULT_CONTAINER_SIZE: Pixels = Pixels(48.0);
    pub const DEFAULT_INDICATOR_SIZE: Pixels = Pixels(38.0);
}

#[cfg(feature = "pub-internal-const")]
pub use constants::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Contained {
        indicator_color: Color,
        container_color: Color,
    },
    Uncontained {
        indicator_color: Color,
    },
}

impl Style {
    pub fn contained(theme: &(impl ColorScheme + ?Sized)) -> Self {
        Self::Contained {
            indicator_color: theme.on_primary_container(),
            container_color: theme.primary_container(),
        }
    }

    pub fn uncontained(theme: &(impl ColorScheme + ?Sized)) -> Self {
        Self::Uncontained {
            indicator_color: theme.primary(),
        }
    }
}
