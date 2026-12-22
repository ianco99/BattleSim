use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attacks::MultiattackPart;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Multiattack {
    parts: Vec<MultiattackPart>,
}

impl Multiattack {
    const PART_SEPARATOR: &str = ", ";

    pub fn new(parts: Vec<MultiattackPart>) -> Multiattack {
        Multiattack { parts }
    }

    pub fn parts(&self) -> &[MultiattackPart] {
        &self.parts
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    pub fn includes(&self, attack_name: &str) -> bool {
        for part in &self.parts {
            if part.includes(attack_name) {
                return true;
            }
        }
        false
    }

    pub fn with_additional_attacks(&self, attack_name: &str, count: u32) -> Multiattack {
        let mut parts: Vec<MultiattackPart> = self.parts.clone();
        parts.push(MultiattackPart {
            attack_names: vec![attack_name.to_string()],
            count,
        });
        Multiattack::new(parts)
    }

    pub fn after_attack_with(&self, attack_name: &str) -> Multiattack {
        let mut remaining_parts: Vec<MultiattackPart> = Vec::new();
        for part in &self.parts {
            let mut remaining_part: MultiattackPart = part.clone();
            if part.includes(attack_name) {
                remaining_part.count = part.count.saturating_sub(1);
            }
            if remaining_part.count > 0 {
                remaining_parts.push(remaining_part);
            }
        }
        Multiattack::new(remaining_parts)
    }
}

impl fmt::Display for Multiattack {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (part_index, part) in self.parts.iter().enumerate() {
            if part_index > 0 {
                write!(formatter, "{}", Multiattack::PART_SEPARATOR)?;
            }
            write!(formatter, "{part}")?;
        }
        Ok(())
    }
}
