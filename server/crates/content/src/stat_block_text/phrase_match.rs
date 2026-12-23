use regex::Captures;

pub struct PhraseMatch {
    pub start: usize,
    groups: Vec<Option<String>>,
}

impl PhraseMatch {
    pub fn create(captures: &Captures<'_>) -> PhraseMatch {
        let mut groups: Vec<Option<String>> = Vec::new();
        for group in captures.iter() {
            groups.push(group.map(|matched| matched.as_str().to_string()));
        }
        PhraseMatch {
            start: captures.get(0).map_or(0, |matched| matched.start()),
            groups,
        }
    }

    pub fn text(&self, group: usize) -> &str {
        match self.groups.get(group) {
            Some(Some(text)) => text,
            _ => "",
        }
    }

    pub fn number(&self, group: usize) -> Option<u32> {
        self.text(group).parse::<u32>().ok()
    }

    pub fn bonus(&self, group: usize) -> Option<i64> {
        self.text(group).parse::<i64>().ok()
    }
}
