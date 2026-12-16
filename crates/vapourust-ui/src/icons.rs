//! SVG UI icons and runtime Steam controller glyph resolution.

use gpui::Styled as _;
use std::path::{Path, PathBuf};

/// Identifiers for core Lucide-style UI icons and the default Steam avatar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    Home,
    Library,
    Store,
    Users,
    Bell,
    BellFilled,
    Megaphone,
    MegaphoneFilled,
    Settings,
    Download,
    Search,
    PlayFilled,
    Plus,
    Minus,
    ChevronDown,
    ChevronRight,
    Check,
    X,
    ShieldCheck,
    Gamepad,
    HardDrive,
    Monitor,
    SendFilled,
    Paperclip,
    MoreHorizontal,
    Power,
    Tag,
    Image,
    Zap,
    HelpCircle,
    SlidersHorizontal,
    ArrowUpDown,
    Cloud,
    Star,
    StarFilled,
    Folder,
    Globe,
    Volume2,
    Mic,
    CreditCard,
    EyeOff,
    Pencil,
    ArrowLeft,
    Info,
    AlertTriangle,
    SteamAvatarDefault,
}

impl IconId {
    /// All supported [`IconId`] variants in declaration order.
    pub const ALL: [Self; 46] = [
        Self::Home,
        Self::Library,
        Self::Store,
        Self::Users,
        Self::Bell,
        Self::BellFilled,
        Self::Megaphone,
        Self::MegaphoneFilled,
        Self::Settings,
        Self::Download,
        Self::Search,
        Self::PlayFilled,
        Self::Plus,
        Self::Minus,
        Self::ChevronDown,
        Self::ChevronRight,
        Self::Check,
        Self::X,
        Self::ShieldCheck,
        Self::Gamepad,
        Self::HardDrive,
        Self::Monitor,
        Self::SendFilled,
        Self::Paperclip,
        Self::MoreHorizontal,
        Self::Power,
        Self::Tag,
        Self::Image,
        Self::Zap,
        Self::HelpCircle,
        Self::SlidersHorizontal,
        Self::ArrowUpDown,
        Self::Cloud,
        Self::Star,
        Self::StarFilled,
        Self::Folder,
        Self::Globe,
        Self::Volume2,
        Self::Mic,
        Self::CreditCard,
        Self::EyeOff,
        Self::Pencil,
        Self::ArrowLeft,
        Self::Info,
        Self::AlertTriangle,
        Self::SteamAvatarDefault,
    ];

    /// Returns the static SVG markup for this icon in a `24x24` viewBox.
    pub const fn svg(&self) -> &'static str {
        match self {
            Self::Home => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#
            }
            Self::Library => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m16 6 4 14"/><path d="M12 6v14"/><path d="M8 8v12"/><path d="M4 4v16"/></svg>"#
            }
            Self::Store => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"/><path d="M3 6h18"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>"#
            }
            Self::Users => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>"#
            }
            Self::Bell => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M10.268 21a2 2 0 0 0 3.464 0"/><path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/></svg>"#
            }
            Self::BellFilled => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="currentColor"><path d="M18 8a6 6 0 0 0-12 0c0 4.5-1.4 6-2.7 7.3A1 1 0 0 0 4 17h16a1 1 0 0 0 .7-1.7C19.4 14 18 12.5 18 8z"/><path d="M10 19a2 2 0 0 0 4 0z"/></svg>"#
            }
            Self::Megaphone => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m3 11 18-5v12L3 14v-3z"/><path d="M11.6 16.8a3 3 0 1 1-5.8-1.6"/></svg>"#
            }
            Self::MegaphoneFilled => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="currentColor"><path d="M3 11v3l18 4V6L3 11z"/><path d="M6.2 15.1a3 3 0 0 0 5.5 1.8l-5.5-1.8z"/></svg>"#
            }
            Self::Settings => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/><circle cx="12" cy="12" r="3"/></svg>"#
            }
            Self::Download => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" x2="12" y1="15" y2="3"/></svg>"#
            }
            Self::Search => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>"#
            }
            Self::PlayFilled => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="currentColor"><polygon points="6 3 20 12 6 21 6 3"/></svg>"#
            }
            Self::Plus => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="M12 5v14"/></svg>"#
            }
            Self::Minus => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/></svg>"#
            }
            Self::ChevronDown => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#
            }
            Self::ChevronRight => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#
            }
            Self::Check => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#
            }
            Self::X => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#
            }
            Self::ShieldCheck => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/></svg>"#
            }
            Self::Gamepad => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><line x1="6" x2="10" y1="11" y2="11"/><line x1="8" x2="8" y1="9" y2="13"/><line x1="15" x2="15.01" y1="12" y2="12"/><line x1="18" x2="18.01" y1="10" y2="10"/><path d="M17.32 5H6.68a4 4 0 0 0-3.978 3.59c-.006.052-.01.101-.017.152C2.604 9.416 2 14.456 2 16a3 3 0 0 0 3 3c1 0 1.5-.5 2-1l1.414-1.414A2 2 0 0 1 9.828 16h4.344a2 2 0 0 1 1.414.586L17 18c.5.5 1 1 2 1a3 3 0 0 0 3-3c0-1.545-.604-6.584-.685-7.258-.007-.05-.011-.1-.017-.151A4 4 0 0 0 17.32 5z"/></svg>"#
            }
            Self::HardDrive => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><line x1="22" x2="2" y1="12" y2="12"/><path d="M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/><line x1="6" x2="6.01" y1="16" y2="16"/><line x1="10" x2="10.01" y1="16" y2="16"/></svg>"#
            }
            Self::Monitor => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="3" rx="2"/><line x1="8" x2="16" y1="21" y2="21"/><line x1="12" x2="12" y1="17" y2="21"/></svg>"#
            }
            Self::SendFilled => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="currentColor"><polygon points="22 2 15 22 11 13 2 9 22 2"/></svg>"#
            }
            Self::Paperclip => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m21.44 11.05-9.19 9.19a6 6 0 0 1-8.49-8.49l8.57-8.57A4 4 0 1 1 18 8.84l-8.59 8.57a2 2 0 0 1-2.83-2.83l8.49-8.48"/></svg>"#
            }
            Self::MoreHorizontal => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/><circle cx="5" cy="12" r="1"/></svg>"#
            }
            Self::Power => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/></svg>"#
            }
            Self::Tag => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"/><circle cx="7.5" cy="7.5" r=".5" fill="currentColor"/></svg>"#
            }
            Self::Image => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/></svg>"#
            }
            Self::Zap => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z"/></svg>"#
            }
            Self::HelpCircle => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/><path d="M12 17h.01"/></svg>"#
            }
            Self::SlidersHorizontal => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><line x1="21" x2="14" y1="4" y2="4"/><line x1="10" x2="3" y1="4" y2="4"/><line x1="21" x2="12" y1="12" y2="12"/><line x1="8" x2="3" y1="12" y2="12"/><line x1="21" x2="16" y1="20" y2="20"/><line x1="12" x2="3" y1="20" y2="20"/><line x1="14" x2="14" y1="2" y2="6"/><line x1="8" x2="8" y1="10" y2="14"/><line x1="16" x2="16" y1="18" y2="22"/></svg>"#
            }
            Self::ArrowUpDown => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m21 16-4 4-4-4"/><path d="M17 20V4"/><path d="m3 8 4-4 4 4"/><path d="M7 4v16"/></svg>"#
            }
            Self::Cloud => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/></svg>"#
            }
            Self::Star => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"/></svg>"#
            }
            Self::StarFilled => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="currentColor"><path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"/></svg>"#
            }
            Self::Folder => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#
            }
            Self::Globe => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>"#
            }
            Self::Volume2 => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/><path d="M16 9a5 5 0 0 1 0 6"/><path d="M19.364 18.364a9 9 0 0 0 0-12.728"/></svg>"#
            }
            Self::Mic => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><line x1="12" x2="12" y1="19" y2="22"/></svg>"#
            }
            Self::CreditCard => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="14" x="2" y="5" rx="2"/><line x1="2" x2="22" y1="10" y2="10"/></svg>"#
            }
            Self::EyeOff => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/><path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/><path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/><path d="m2 2 20 20"/></svg>"#
            }
            Self::Pencil => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"/><path d="m15 5 4 4"/></svg>"#
            }
            Self::ArrowLeft => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m12 19-7-7 7-7"/><path d="M19 12H5"/></svg>"#
            }
            Self::Info => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4"/><path d="M12 8h.01"/></svg>"#
            }
            Self::AlertTriangle => {
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4"/><path d="M12 17h.01"/></svg>"#
            }
            Self::SteamAvatarDefault => {
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24" fill="none"><rect width="24" height="24" rx="2" fill="#2d333d"/><path d="M9.1 9.2a3 3 0 0 1 5.8 1c0 2-3 2.5-3 4.3" stroke="#9aa4b2" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="12" cy="17.8" r="1.15" fill="#9aa4b2"/></svg>"##
            }
        }
    }
}

/// Renders an [`IconId`] as a sized, colored `gpui::Svg` element.
pub fn icon_svg(icon: IconId, size_px: f32, color: u32) -> gpui::Svg {
    gpui::svg()
        .data(icon.svg().as_bytes())
        .w(gpui::px(size_px))
        .h(gpui::px(size_px))
        .flex_shrink_0()
        .text_color(gpui::rgb(color))
}

/// Resolves controller glyph assets from a local Steam installation at runtime
/// without bundling proprietary assets in the repository.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SteamAssetResolver {
    steam_root: Option<PathBuf>,
}

impl SteamAssetResolver {
    /// Creates a resolver for the given optional Steam root path.
    pub fn new(steam_root: Option<PathBuf>) -> Self {
        Self { steam_root }
    }

    /// Returns the configured Steam root path, if present.
    pub fn steam_root(&self) -> Option<&Path> {
        self.steam_root.as_deref()
    }

    /// Resolves `<steam_root>/steamui/images/controller/<name>.svg` or `.png`.
    ///
    /// Prefers `.svg` over `.png` if both exist. Returns `None` when no Steam root
    /// is configured, `name` is invalid, or neither file exists on disk.
    pub fn resolve_controller_glyph(&self, name: &str) -> Option<PathBuf> {
        if name.is_empty() || name.contains(['/', '\\']) || name.contains("..") || name == "." {
            return None;
        }

        let root = self.steam_root.as_ref()?;
        let controller_dir = root.join("steamui").join("images").join("controller");

        for ext in ["svg", "png"] {
            let candidate = controller_dir.join(format!("{name}.{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }

        None
    }
}

/// Embedded compact Vapourust brand logo PNG loaded once and shared across renders.
pub fn vapourust_logo_image() -> std::sync::Arc<gpui::Image> {
    static LOGO: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();
    LOGO.get_or_init(|| {
        std::sync::Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Png,
            include_bytes!("../assets/vapourust-logo-sm.png").to_vec(),
        ))
    })
    .clone()
}

/// Embedded SteamOS 3 Holo diagonal dithered gradient background.
pub fn holo_bg_image() -> std::sync::Arc<gpui::Image> {
    static HOLO_BG: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();
    HOLO_BG
        .get_or_init(|| {
            std::sync::Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../assets/gradients/holo_bg.png").to_vec(),
            ))
        })
        .clone()
}

/// Embedded SteamOS 3 Holo vertical dithered gradient for sidebars, drawers, and modals.
pub fn holo_sidebar_image() -> std::sync::Arc<gpui::Image> {
    static HOLO_SIDEBAR: std::sync::OnceLock<std::sync::Arc<gpui::Image>> =
        std::sync::OnceLock::new();
    HOLO_SIDEBAR
        .get_or_init(|| {
            std::sync::Arc::new(gpui::Image::from_bytes(
                gpui::ImageFormat::Png,
                include_bytes!("../assets/gradients/holo_sidebar.png").to_vec(),
            ))
        })
        .clone()
}

/// Embedded Vapourust SVG mark (steering wheel + flame) for compact icon slots.
pub fn vapourust_mark_image() -> std::sync::Arc<gpui::Image> {
    static MARK: std::sync::OnceLock<std::sync::Arc<gpui::Image>> = std::sync::OnceLock::new();
    MARK.get_or_init(|| {
        std::sync::Arc::new(gpui::Image::from_bytes(
            gpui::ImageFormat::Svg,
            include_bytes!("../assets/vapourust-mark.svg").to_vec(),
        ))
    })
    .clone()
}

/// Short build version string for the bottom bar and navigation menu.
pub fn vapourust_build_version() -> String {
    format!("v{} nightly", env!("CARGO_PKG_VERSION"))
}

/// Build date formatted as dd/mm/yy injected at compile time.
pub const fn vapourust_build_date() -> &'static str {
    env!("VAPOURUST_BUILD_DATE")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(tag: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("vapourust-ui-icons-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("failed to create temp dir");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn all_icons_return_valid_svg_markup() {
        for icon in IconId::ALL {
            let svg = icon.svg();
            assert!(svg.starts_with("<svg"), "{icon:?} should start with <svg");
            assert!(svg.contains("</svg>"), "{icon:?} should contain </svg>");
            assert!(
                svg.contains(r#"viewBox="0 0 24 24""#),
                "{icon:?} should declare 24x24 viewBox"
            );
            assert!(
                !svg.contains("linearGradient") && !svg.contains("radialGradient"),
                "{icon:?} should not contain gradients"
            );
        }
    }

    #[test]
    fn outline_and_filled_variants_match_design_system() {
        let filled = [
            IconId::BellFilled,
            IconId::MegaphoneFilled,
            IconId::PlayFilled,
            IconId::SendFilled,
            IconId::StarFilled,
        ];

        for icon in IconId::ALL {
            let svg = icon.svg();
            if filled.contains(&icon) {
                assert!(
                    svg.contains(r#"fill="currentColor""#),
                    "{icon:?} should use fill=currentColor"
                );
            } else if icon != IconId::SteamAvatarDefault {
                assert!(
                    svg.contains(r#"stroke="currentColor""#),
                    "{icon:?} should use stroke=currentColor"
                );
                assert!(
                    svg.contains(r#"stroke-width="1.75""#),
                    "{icon:?} should use stroke-width=1.75"
                );
            }
        }
    }

    #[test]
    fn asset_resolver_handles_missing_root_and_directories() {
        let none_resolver = SteamAssetResolver::new(None);
        assert_eq!(none_resolver.steam_root(), None);
        assert_eq!(none_resolver.resolve_controller_glyph("xbox_a"), None);

        let missing_dir =
            std::env::temp_dir().join(format!("vapourust-ui-icons-missing-{}", std::process::id()));
        let missing_resolver = SteamAssetResolver::new(Some(missing_dir));
        assert_eq!(missing_resolver.resolve_controller_glyph("xbox_a"), None);
    }

    #[test]
    fn asset_resolver_rejects_empty_and_traversal_names() {
        let temp = TempDirGuard::new("traversal");
        let resolver = SteamAssetResolver::new(Some(temp.path().to_path_buf()));

        assert_eq!(resolver.resolve_controller_glyph(""), None);
        assert_eq!(resolver.resolve_controller_glyph("."), None);
        assert_eq!(resolver.resolve_controller_glyph(".."), None);
        assert_eq!(resolver.resolve_controller_glyph("../secret"), None);
        assert_eq!(resolver.resolve_controller_glyph("a/b"), None);
        assert_eq!(resolver.resolve_controller_glyph("a\\b"), None);
    }

    #[test]
    fn asset_resolver_prefers_svg_and_falls_back_to_png() {
        let temp = TempDirGuard::new("resolve");
        let controller_dir = temp
            .path()
            .join("steamui")
            .join("images")
            .join("controller");
        fs::create_dir_all(&controller_dir).expect("failed to create controller dir");

        let svg_path = controller_dir.join("xbox_a.svg");
        let png_path = controller_dir.join("xbox_a.png");
        let png_only_path = controller_dir.join("ps_cross.png");

        fs::write(&svg_path, "<svg/>").expect("failed to write svg fixture");
        fs::write(&png_path, b"png").expect("failed to write png fixture");
        fs::write(&png_only_path, b"png").expect("failed to write png-only fixture");

        let resolver = SteamAssetResolver::new(Some(temp.path().to_path_buf()));

        assert_eq!(resolver.resolve_controller_glyph("xbox_a"), Some(svg_path));
        assert_eq!(
            resolver.resolve_controller_glyph("ps_cross"),
            Some(png_only_path)
        );
        assert_eq!(resolver.resolve_controller_glyph("nonexistent"), None);
    }
}
