//! What an AI setting item says about its state and where it comes from.

use crate::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AiSettingItemStatus {
    #[default]
    Stopped,
    Starting,
    Running,
    Error,
    AuthRequired,
    ClientSecretRequired,
    Authenticating,
}

impl AiSettingItemStatus {
    pub(super) fn tooltip_text(&self) -> &'static str {
        match self {
            Self::Stopped => "Server is stopped.",
            Self::Starting => "Server is starting.",
            Self::Running => "Server is active.",
            Self::Error => "Server has an error.",
            Self::AuthRequired => "Authentication Required.",
            Self::ClientSecretRequired => "Client Secret Required.",
            Self::Authenticating => "Waiting for Authorization…",
        }
    }

    pub(super) fn indicator_color(&self) -> Option<Color> {
        match self {
            Self::Stopped => None,
            Self::Starting | Self::Authenticating => Some(Color::Muted),
            Self::Running => Some(Color::Success),
            Self::Error => Some(Color::Error),
            Self::AuthRequired | Self::ClientSecretRequired => Some(Color::Warning),
        }
    }

    pub(super) fn is_animated(&self) -> bool {
        matches!(self, Self::Starting | Self::Authenticating)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiSettingItemSource {
    Extension,
    Custom,
    Registry,
}

impl AiSettingItemSource {
    pub(super) fn icon_name(&self) -> IconName {
        match self {
            Self::Extension => IconName::ZedSrcExtension,
            Self::Custom => IconName::ZedSrcCustom,
            Self::Registry => IconName::AcpRegistry,
        }
    }

    pub(super) fn tooltip_text(&self, label: &str) -> String {
        match self {
            Self::Extension => format!("{label} was installed from an extension."),
            Self::Registry => format!("{label} was installed from the ACP registry."),
            Self::Custom => format!("{label} was configured manually."),
        }
    }
}
