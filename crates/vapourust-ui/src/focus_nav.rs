//! Controller-first focus navigation and gamepad input primitives for Deck Mode.

use crate::theme::ThemeColors;

/// High-contrast focus ring stroke width in pixels for Deck Mode.
pub const FOCUS_RING_WIDTH_PX: f32 = 2.0;

/// Directional navigation input for 2D grid and list focus movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavDirection {
    Up,
    Down,
    Left,
    Right,
}

/// Logical gamepad buttons mapped by Deck Mode navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadButton {
    A,
    B,
    X,
    Y,
    L1,
    R1,
    SteamMenu,
    QuickAccess,
}

impl GamepadButton {
    /// Returns the plain ASCII display label used in footer hints and pills.
    pub const fn label(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::X => "X",
            Self::Y => "Y",
            Self::L1 => "L1",
            Self::R1 => "R1",
            Self::SteamMenu => "STEAM MENU",
            Self::QuickAccess => "QUICK ACCESS",
        }
    }
}

/// Manages 2D grid/list focus indices and L1/R1 tab cycling for Deck Mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FocusGrid {
    pub rows: usize,
    pub cols: usize,
    pub total_items: usize,
    pub focused_index: usize,
    pub active_tab: usize,
    pub tab_count: usize,
}

impl FocusGrid {
    /// Creates a new [`FocusGrid`] computing `rows` from `cols` and `total_items`.
    pub fn new(cols: usize, total_items: usize, tab_count: usize) -> Self {
        let rows = if cols == 0 || total_items == 0 {
            0
        } else {
            total_items.div_ceil(cols)
        };
        Self {
            rows,
            cols,
            total_items,
            focused_index: 0,
            active_tab: 0,
            tab_count,
        }
    }

    /// Moves focus in `dir`, clamping at grid boundaries and partial last rows.
    pub fn move_focus(&mut self, dir: NavDirection) -> usize {
        if self.total_items == 0 || self.cols == 0 {
            self.focused_index = 0;
            return 0;
        }

        let current = self.focused_index.min(self.total_items - 1);
        let row = current / self.cols;
        let col = current % self.cols;
        let natural_max_row = (self.total_items - 1) / self.cols;
        let max_row = if self.rows > 0 {
            natural_max_row.min(self.rows - 1)
        } else {
            natural_max_row
        };

        self.focused_index = match dir {
            NavDirection::Up => {
                if row > 0 {
                    (row - 1) * self.cols + col
                } else {
                    current
                }
            }
            NavDirection::Down => {
                if row < max_row {
                    ((row + 1) * self.cols + col).min(self.total_items - 1)
                } else {
                    current
                }
            }
            NavDirection::Left => {
                if col > 0 {
                    current - 1
                } else {
                    current
                }
            }
            NavDirection::Right => {
                if col + 1 < self.cols && current + 1 < self.total_items {
                    current + 1
                } else {
                    current
                }
            }
        };

        self.focused_index
    }

    /// Cycles to the next tab (`R1`), wrapping from the last tab back to `0`.
    pub fn next_tab(&mut self) -> usize {
        if self.tab_count == 0 {
            self.active_tab = 0;
            return 0;
        }
        self.active_tab = (self.active_tab + 1) % self.tab_count;
        self.active_tab
    }

    /// Cycles to the previous tab (`L1`), wrapping from `0` to the last tab.
    pub fn prev_tab(&mut self) -> usize {
        if self.tab_count == 0 {
            self.active_tab = 0;
            return 0;
        }
        let current = self.active_tab % self.tab_count;
        self.active_tab = if current == 0 {
            self.tab_count - 1
        } else {
            current - 1
        };
        self.active_tab
    }

    /// Returns the high-contrast 24-bit RGB color for the 2px Deck Mode focus ring.
    ///
    /// Uses pure white (`#ffffff`) on dark window backgrounds and falls back to
    /// `colors.text_primary` when a light custom theme is active.
    pub const fn focus_ring_color(colors: &ThemeColors) -> u32 {
        let r = (colors.bg_window >> 16) & 0xff;
        let g = (colors.bg_window >> 8) & 0xff;
        let b = colors.bg_window & 0xff;
        let luma = 299 * r + 587 * g + 114 * b;
        if luma < 128_000 {
            0xff_ffff
        } else {
            colors.text_primary
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_movement_2d() {
        let mut grid = FocusGrid::new(3, 9, 4);
        assert_eq!(grid.rows, 3);
        assert_eq!(grid.focused_index, 0);

        assert_eq!(grid.move_focus(NavDirection::Right), 1);
        assert_eq!(grid.move_focus(NavDirection::Right), 2);
        assert_eq!(grid.move_focus(NavDirection::Down), 5);
        assert_eq!(grid.move_focus(NavDirection::Left), 4);
        assert_eq!(grid.move_focus(NavDirection::Down), 7);
        assert_eq!(grid.move_focus(NavDirection::Up), 4);
        assert_eq!(grid.move_focus(NavDirection::Left), 3);
        assert_eq!(grid.move_focus(NavDirection::Up), 0);
    }

    #[test]
    fn boundary_clamping() {
        let mut grid = FocusGrid::new(3, 9, 2);

        // Top-left corner clamps Up and Left.
        assert_eq!(grid.move_focus(NavDirection::Up), 0);
        assert_eq!(grid.move_focus(NavDirection::Left), 0);

        // Top-right corner clamps Up and Right.
        grid.focused_index = 2;
        assert_eq!(grid.move_focus(NavDirection::Up), 2);
        assert_eq!(grid.move_focus(NavDirection::Right), 2);

        // Bottom-left corner clamps Down and Left.
        grid.focused_index = 6;
        assert_eq!(grid.move_focus(NavDirection::Down), 6);
        assert_eq!(grid.move_focus(NavDirection::Left), 6);

        // Bottom-right corner clamps Down and Right.
        grid.focused_index = 8;
        assert_eq!(grid.move_focus(NavDirection::Down), 8);
        assert_eq!(grid.move_focus(NavDirection::Right), 8);

        // Empty and zero-column grids safely clamp to 0.
        let mut empty = FocusGrid::new(3, 0, 1);
        assert_eq!(empty.move_focus(NavDirection::Down), 0);
        assert_eq!(empty.move_focus(NavDirection::Right), 0);

        let mut zero_cols = FocusGrid::new(0, 5, 1);
        assert_eq!(zero_cols.move_focus(NavDirection::Left), 0);

        // Single-column list behaves as a vertical list.
        let mut list = FocusGrid::new(1, 3, 1);
        assert_eq!(list.move_focus(NavDirection::Right), 0);
        assert_eq!(list.move_focus(NavDirection::Down), 1);
        assert_eq!(list.move_focus(NavDirection::Down), 2);
        assert_eq!(list.move_focus(NavDirection::Down), 2);
        assert_eq!(list.move_focus(NavDirection::Up), 1);
    }

    #[test]
    fn partial_last_row_navigation() {
        // 10 items across 4 columns:
        // row 0: 0, 1, 2, 3
        // row 1: 4, 5, 6, 7
        // row 2: 8, 9
        let mut grid = FocusGrid::new(4, 10, 3);
        assert_eq!(grid.rows, 3);

        // Moving Down from col 2 or col 3 on row 1 clamps to item 9.
        grid.focused_index = 6;
        assert_eq!(grid.move_focus(NavDirection::Down), 9);

        grid.focused_index = 7;
        assert_eq!(grid.move_focus(NavDirection::Down), 9);

        // Moving Right at the end of the partial last row clamps at 9.
        assert_eq!(grid.move_focus(NavDirection::Right), 9);
        assert_eq!(grid.move_focus(NavDirection::Down), 9);

        // Moving Left on partial last row reaches 8 and clamps at col 0.
        assert_eq!(grid.move_focus(NavDirection::Left), 8);
        assert_eq!(grid.move_focus(NavDirection::Left), 8);
        assert_eq!(grid.move_focus(NavDirection::Up), 4);
    }

    #[test]
    fn tab_cycling_l1_r1() {
        let mut grid = FocusGrid::new(3, 6, 4);
        assert_eq!(grid.active_tab, 0);

        // R1 (next_tab) wraps forward.
        assert_eq!(grid.next_tab(), 1);
        assert_eq!(grid.next_tab(), 2);
        assert_eq!(grid.next_tab(), 3);
        assert_eq!(grid.next_tab(), 0);

        // L1 (prev_tab) wraps backward.
        assert_eq!(grid.prev_tab(), 3);
        assert_eq!(grid.prev_tab(), 2);
        assert_eq!(grid.prev_tab(), 1);
        assert_eq!(grid.prev_tab(), 0);

        // Zero and single-tab edge cases.
        let mut single = FocusGrid::new(2, 4, 1);
        assert_eq!(single.next_tab(), 0);
        assert_eq!(single.prev_tab(), 0);

        let mut no_tabs = FocusGrid::new(2, 4, 0);
        assert_eq!(no_tabs.next_tab(), 0);
        assert_eq!(no_tabs.prev_tab(), 0);
    }

    #[test]
    fn focus_ring_color_high_contrast() {
        assert_eq!(
            FocusGrid::focus_ring_color(&ThemeColors::cosmic_dark()),
            0xff_ffff
        );
        assert_eq!(
            FocusGrid::focus_ring_color(&ThemeColors::qt6_breeze()),
            0xff_ffff
        );
        assert_eq!(
            FocusGrid::focus_ring_color(&ThemeColors::steam_classic()),
            0xff_ffff
        );

        let light = ThemeColors {
            bg_window: 0xf4_f6f8,
            text_primary: 0x18_1a1f,
            ..ThemeColors::cosmic_dark()
        };
        assert_eq!(FocusGrid::focus_ring_color(&light), 0x18_1a1f);
    }

    #[test]
    fn gamepad_button_labels_are_ascii() {
        let buttons = [
            GamepadButton::A,
            GamepadButton::B,
            GamepadButton::X,
            GamepadButton::Y,
            GamepadButton::L1,
            GamepadButton::R1,
            GamepadButton::SteamMenu,
            GamepadButton::QuickAccess,
        ];
        for button in buttons {
            let label = button.label();
            assert!(!label.is_empty());
            assert!(label.is_ascii());
        }
    }
}
