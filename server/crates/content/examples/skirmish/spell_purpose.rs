use rules::spells::Spell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellPurpose {
    Harm,
    Heal,
    Support,
}

impl SpellPurpose {
    pub fn of(spell: &Spell) -> SpellPurpose {
        if spell.is_harmful() {
            return SpellPurpose::Harm;
        }
        if spell.lasting_effects.is_empty() {
            return SpellPurpose::Heal;
        }
        SpellPurpose::Support
    }
}
