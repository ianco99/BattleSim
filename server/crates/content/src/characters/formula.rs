use crate::ContentProblem;
use crate::characters::CharacterNumbers;

pub struct Formula<'a> {
    text: &'a str,
    unread_text: &'a str,
    numbers: &'a CharacterNumbers,
}

impl<'a> Formula<'a> {
    pub fn evaluate(text: &'a str, numbers: &'a CharacterNumbers) -> Result<i64, ContentProblem> {
        let mut formula: Formula<'a> = Formula {
            text,
            unread_text: text,
            numbers,
        };
        let value: i64 = formula.read_sum()?;
        if !formula.unread_text.trim().is_empty() {
            return Err(formula.problem());
        }
        Ok(value)
    }

    fn read_sum(&mut self) -> Result<i64, ContentProblem> {
        let mut total: i64 = self.read_product()?;
        loop {
            if self.take('+') {
                total += self.read_product()?;
            } else if self.take('-') {
                total -= self.read_product()?;
            } else {
                return Ok(total);
            }
        }
    }

    fn read_product(&mut self) -> Result<i64, ContentProblem> {
        let mut product: i64 = self.read_value()?;
        loop {
            if self.take('*') {
                product *= self.read_value()?;
            } else if self.take('/') {
                let divisor: i64 = self.read_value()?;
                if divisor <= 0 {
                    return Err(self.problem());
                }
                product = product.div_euclid(divisor);
            } else {
                return Ok(product);
            }
        }
    }

    fn read_value(&mut self) -> Result<i64, ContentProblem> {
        if self.take('(') {
            let value: i64 = self.read_sum()?;
            self.expect(')')?;
            return Ok(value);
        }

        let word: &str = self.take_word();
        if word.is_empty() {
            return Err(self.problem());
        }
        if let Ok(number) = word.parse::<i64>() {
            return Ok(number);
        }
        if self.take('(') {
            let arguments: Vec<i64> = self.read_arguments()?;
            return self.call(word, &arguments);
        }
        match self.numbers.find(word) {
            Some(number) => Ok(number),
            None => Err(self.problem()),
        }
    }

    fn read_arguments(&mut self) -> Result<Vec<i64>, ContentProblem> {
        let mut arguments: Vec<i64> = vec![self.read_sum()?];
        while self.take(',') {
            arguments.push(self.read_sum()?);
        }
        self.expect(')')?;
        Ok(arguments)
    }

    fn call(&self, function_name: &str, arguments: &[i64]) -> Result<i64, ContentProblem> {
        match (function_name, arguments) {
            ("max", [first, second]) => Ok(*first.max(second)),
            ("min", [first, second]) => Ok(*first.min(second)),
            ("by_level", _) if arguments.len().is_multiple_of(2) => {
                Ok(self.value_by_level(arguments))
            }
            _ => Err(self.problem()),
        }
    }

    fn value_by_level(&self, levels_and_values: &[i64]) -> i64 {
        let mut value_at_level: i64 = 0;
        for level_and_value in levels_and_values.chunks(2) {
            if i64::from(self.numbers.level) >= level_and_value[0] {
                value_at_level = level_and_value[1];
            }
        }
        value_at_level
    }

    fn take(&mut self, wanted: char) -> bool {
        match self.unread_text.trim_start().strip_prefix(wanted) {
            Some(unread_text) => {
                self.unread_text = unread_text;
                true
            }
            None => false,
        }
    }

    fn expect(&mut self, wanted: char) -> Result<(), ContentProblem> {
        if self.take(wanted) {
            return Ok(());
        }
        Err(self.problem())
    }

    fn take_word(&mut self) -> &'a str {
        let text: &'a str = self.unread_text.trim_start();
        let word_length: usize = text
            .find(|character: char| !character.is_ascii_alphanumeric() && character != '_')
            .unwrap_or(text.len());
        let (word, unread_text): (&'a str, &'a str) = text.split_at(word_length);
        self.unread_text = unread_text;
        word
    }

    fn problem(&self) -> ContentProblem {
        ContentProblem::InvalidFormula {
            formula: self.text.to_string(),
        }
    }
}
