//! Commands that key bindings and menus can trigger.

use gpui::actions;

actions!(step_away, [Quit, FocusNext, FocusPrevious]);
