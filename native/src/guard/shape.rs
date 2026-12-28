// spec: guard-kit/SPEC.md §The reader and its views — a word as far as it is read, so each of its bytes is read once:
// what it may still be, and its text while a reserved word may hold it
#[derive(Clone, Copy, Default)]
pub struct Shape {
    pub form: Form,
    text: [u8; Shape::HELD],
    len: usize,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Form {
    #[default]
    Empty,
    Digits,
    Name,
    NamePlus,
    Subscript,
    Element,
    Assignment,
    Brace,
    BraceName,
    Braced,
    Other,
}

impl Shape {
    const HELD: usize = 8;

    pub fn push(&mut self, c: Option<u8>) {
        match c {
            Some(c) if self.len < Shape::HELD => self.text[self.len] = c,
            _ => self.len = Shape::HELD,
        }
        self.len += 1;
        self.form = match (self.form, c) {
            (Form::Assignment, _) => Form::Assignment,
            (Form::Subscript, Some(b']')) | (Form::Element, Some(b']')) => Form::Element,
            (Form::Subscript, _) => Form::Subscript,
            (Form::Empty | Form::Digits, Some(b'0'..=b'9')) => Form::Digits,
            (Form::Empty | Form::Name, Some(c)) if c.is_ascii_alphanumeric() || c == b'_' => Form::Name,
            (Form::Name, Some(b'[')) => Form::Subscript,
            (Form::Name | Form::Element, Some(b'+')) => Form::NamePlus,
            (Form::Name | Form::NamePlus | Form::Element, Some(b'=')) => Form::Assignment,
            (Form::Empty, Some(b'{')) => Form::Brace,
            (Form::Brace, Some(c)) if c.is_ascii_alphabetic() || c == b'_' => Form::BraceName,
            (Form::BraceName, Some(c)) if c.is_ascii_alphanumeric() || c == b'_' => Form::BraceName,
            (Form::BraceName, Some(b'}')) => Form::Braced,
            _ => Form::Other,
        };
    }

    // spec: guard-kit/SPEC.md §The reader and its views — the text a reserved word is told by, empty for a word that is
    // quoted anywhere or longer than any of them
    pub fn text(&self) -> &[u8] {
        self.text.get(..self.len).unwrap_or_default()
    }

    pub fn descriptor(self) -> bool {
        matches!(self.form, Form::Digits | Form::Braced)
    }
}

// spec: guard-kit/SPEC.md §The reader and its views — a word the shell reads as an assignment, by its text: a name, or
// a name and its subscript, then `=` or `+=`
pub fn assigns(word: &str) -> bool {
    let mut shape = Shape::default();
    word.bytes().take_while(|&c| {
        shape.push(Some(c));
        !matches!(shape.form, Form::Assignment | Form::Other)
    }).for_each(drop);
    shape.form == Form::Assignment
}
