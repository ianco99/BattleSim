use std::fmt;

use serde::{Deserialize, Serialize};

use crate::attacks::MultiattackPart;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(
    feature = "typescript",
    derive(ts_rs::TS),
    ts(export, as = "Vec<MultiattackPart>")
)]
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

    pub fn includes(&self, option_name: &str) -> bool {
        for part in &self.parts {
            if part.includes(option_name) {
                return true;
            }
        }
        false
    }

    pub fn with_additional_attacks(&self, attack_name: &str, count: u32) -> Multiattack {
        let mut parts: Vec<MultiattackPart> = self.parts.clone();
        parts.push(MultiattackPart {
            option_names: vec![attack_name.to_string()],
            count,
            is_tradable_for_maneuver: false,
        });
        Multiattack::new(parts)
    }

    pub fn attack_count(&self) -> u32 {
        let mut attack_count: u32 = 0;
        for part in &self.parts {
            attack_count = attack_count.saturating_add(part.count);
        }
        attack_count
    }

    pub fn is_tradable_for_maneuver(&self) -> bool {
        for part in &self.parts {
            if part.is_tradable_for_maneuver {
                return true;
            }
        }
        false
    }

    pub fn after_maneuver(&self) -> Multiattack {
        let mut remaining_parts: Vec<MultiattackPart> = Vec::new();
        let mut is_traded: bool = false;
        for part in &self.parts {
            let mut remaining_part: MultiattackPart = part.clone();
            if part.is_tradable_for_maneuver && !is_traded {
                remaining_part.count = part.count.saturating_sub(1);
                is_traded = true;
            }
            if remaining_part.count > 0 {
                remaining_parts.push(remaining_part);
            }
        }
        Multiattack::new(remaining_parts)
    }

    pub fn without_attacks(&self, attack_count: u32) -> Multiattack {
        let mut remaining_parts: Vec<MultiattackPart> = Vec::new();
        let mut count_to_remove: u32 = attack_count;
        for part in &self.parts {
            let mut remaining_part: MultiattackPart = part.clone();
            remaining_part.count = part.count.saturating_sub(count_to_remove);
            count_to_remove = count_to_remove.saturating_sub(part.count);
            if remaining_part.count > 0 {
                remaining_parts.push(remaining_part);
            }
        }
        Multiattack::new(remaining_parts)
    }

    pub fn after_use_of(&self, option_name: &str) -> Multiattack {
        let used_part_index: Option<usize> = self.index_of_most_specific_part_with(option_name);
        let mut remaining_parts: Vec<MultiattackPart> = Vec::new();
        for (part_index, part) in self.parts.iter().enumerate() {
            let mut remaining_part: MultiattackPart = part.clone();
            if Some(part_index) == used_part_index {
                remaining_part.count = part.count.saturating_sub(1);
            }
            if remaining_part.count > 0 {
                remaining_parts.push(remaining_part);
            }
        }
        Multiattack::new(remaining_parts)
    }

    fn index_of_most_specific_part_with(&self, option_name: &str) -> Option<usize> {
        let mut most_specific_part_index: Option<usize> = None;
        let mut fewest_options: usize = usize::MAX;
        for (part_index, part) in self.parts.iter().enumerate() {
            if part.includes(option_name) && part.option_names.len() < fewest_options {
                most_specific_part_index = Some(part_index);
                fewest_options = part.option_names.len();
            }
        }
        most_specific_part_index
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
