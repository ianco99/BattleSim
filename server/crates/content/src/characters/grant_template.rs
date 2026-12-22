use serde::Deserialize;
use serde_json::{Map, Value};

use crate::ContentProblem;
use crate::characters::{CharacterNumbers, Formula, Grant};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(transparent)]
pub struct GrantTemplate {
    template: Value,
}

impl GrantTemplate {
    const FORMULA_PREFIX: char = '=';
    const SPLICE_START: char = '{';
    const SPLICE_END: char = '}';

    pub fn resolve(&self, numbers: &CharacterNumbers) -> Result<Grant, ContentProblem> {
        let resolved_value: Value = GrantTemplate::resolve_value(&self.template, numbers)?;
        serde_json::from_value(resolved_value).map_err(|source| ContentProblem::InvalidGrant {
            grant: self.template.to_string(),
            reason: source.to_string(),
        })
    }

    fn resolve_value(value: &Value, numbers: &CharacterNumbers) -> Result<Value, ContentProblem> {
        match value {
            Value::String(text) => GrantTemplate::resolve_text(text, numbers),
            Value::Array(items) => {
                let mut resolved_items: Vec<Value> = Vec::new();
                for item in items {
                    resolved_items.push(GrantTemplate::resolve_value(item, numbers)?);
                }
                Ok(Value::Array(resolved_items))
            }
            Value::Object(fields) => {
                let mut resolved_fields: Map<String, Value> = Map::new();
                for (name, field) in fields {
                    resolved_fields
                        .insert(name.clone(), GrantTemplate::resolve_value(field, numbers)?);
                }
                Ok(Value::Object(resolved_fields))
            }
            _ => Ok(value.clone()),
        }
    }

    fn resolve_text(text: &str, numbers: &CharacterNumbers) -> Result<Value, ContentProblem> {
        if let Some(formula) = text.strip_prefix(GrantTemplate::FORMULA_PREFIX) {
            return Ok(Value::from(Formula::evaluate(formula, numbers)?));
        }

        let mut resolved_text: String = String::new();
        let mut unread_text: &str = text;
        while let Some((before, after)) = unread_text.split_once(GrantTemplate::SPLICE_START) {
            let (formula, rest): (&str, &str) = after
                .split_once(GrantTemplate::SPLICE_END)
                .ok_or_else(|| ContentProblem::InvalidFormula {
                    formula: text.to_string(),
                })?;
            resolved_text.push_str(before);
            resolved_text.push_str(&Formula::evaluate(formula, numbers)?.to_string());
            unread_text = rest;
        }
        resolved_text.push_str(unread_text);
        Ok(Value::String(resolved_text.replace("+-", "-")))
    }
}
