const MAX_DIGITS: usize = 4;

/// The number being typed. The caret counts digits, which are always one byte each.
#[derive(Debug, Default, PartialEq)]
pub struct Draft {
    pub digits: String,
    pub caret: usize,
    pub all_selected: bool,
}

impl Draft {
    pub fn new(value: u64) -> Self {
        let digits = value.to_string();
        Self {
            caret: digits.len(),
            digits,
            all_selected: false,
        }
    }

    pub fn select_all(&mut self) {
        self.all_selected = !self.digits.is_empty();
        self.caret = self.digits.len();
    }

    pub fn insert(&mut self, text: &str) {
        self.clear_selection();
        for digit in text.chars().filter(char::is_ascii_digit) {
            if self.digits.len() < MAX_DIGITS {
                self.digits.insert(self.caret, digit);
                self.caret += 1;
            }
        }
    }

    pub fn backspace(&mut self) {
        if !self.clear_selection() && self.caret > 0 {
            self.caret -= 1;
            self.digits.remove(self.caret);
        }
    }

    pub fn delete(&mut self) {
        if !self.clear_selection() && self.caret < self.digits.len() {
            self.digits.remove(self.caret);
        }
    }

    pub fn move_to(&mut self, caret: usize) {
        self.all_selected = false;
        self.caret = caret.min(self.digits.len());
    }

    fn clear_selection(&mut self) -> bool {
        let selected = std::mem::take(&mut self.all_selected);
        if selected {
            self.digits.clear();
            self.caret = 0;
        }
        selected
    }
}
