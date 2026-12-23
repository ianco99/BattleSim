use regex::Regex;

pub struct PhrasePatterns {
    pub entry_start: Regex,
    pub header_field: Regex,
    pub creature_line: Regex,
    pub initiative: Regex,
    pub first_number: Regex,
    pub dice_in_brackets: Regex,
    pub walking_speed: Regex,
    pub special_speed: Regex,
    pub score_with_modifier: Regex,
    pub score_with_save: Regex,
    pub named_bonus: Regex,
    pub challenge_rating: Regex,
    pub recharge: Regex,
    pub daily_uses: Regex,
    pub legendary_action_cost: Regex,
    pub legendary_action_uses: Regex,
    pub attack_line: Regex,
    pub reach: Regex,
    pub range: Regex,
    pub attack_result: Regex,
    pub damage: Regex,
    pub flat_damage: Regex,
    pub two_handed_damage: Regex,
    pub damage_with_advantage: Regex,
    pub required_saving_throw: Regex,
    pub named_saving_throw: Regex,
    pub damage_on_failure: Regex,
    pub half_on_success: Regex,
    pub size_limit: Regex,
    pub grapple: Regex,
    pub until_grapple_ends: Regex,
    pub held_by_grapple: Regex,
    pub conditions: Regex,
    pub charge: Regex,
    pub second_failure: Regex,
    pub success_part: Regex,
    pub unknown_requirement: Regex,
    pub sentence_end: Regex,
    pub push: Regex,
    pub pull: Regex,
    pub healing: Regex,
    pub condition_resistance: Regex,
    pub chosen_targets: Regex,
    pub replaced_attacks: Regex,
    pub used_special_action: Regex,
    pub innately_cast_spell: Regex,
    pub condition: Regex,
    pub repeated_saving_throw: Regex,
    pub until_target_turn: Regex,
    pub until_source_turn: Regex,
    pub one_minute: Regex,
    pub creature_requirement: Regex,
    pub cone: Regex,
    pub line: Regex,
    pub long_line: Regex,
    pub cube: Regex,
    pub emanation: Regex,
    pub everyone_near: Regex,
    pub sphere: Regex,
    pub distance: Regex,
    pub single_attack: Regex,
    pub teleport: Regex,
    pub counted_attacks: Regex,
    pub regeneration: Regex,
    pub regeneration_stop: Regex,
    pub parry: Regex,
    pub spell_ability: Regex,
    pub caster_level: Regex,
    pub spell_group: Regex,
    pub spell_level_remark: Regex,
    pub filler: Regex,
}

impl PhrasePatterns {
    pub fn create() -> Result<PhrasePatterns, regex::Error> {
        let damage: &str = r"(?:\d+ )?\(?(\d*d\d+(?: ?[+-] ?\d+)?)\)? (\w+) damage";
        let conditions: &str = "blinded|charmed|deafened|frightened|incapacitated|invisible|paralyzed|petrified|poisoned|prone|restrained|stunned|unconscious";
        let condition_list: String =
            format!(r"((?:{conditions})(?:(?:, |,? and )(?:{conditions}))*)(?: conditions?)?");
        let sizes: &str = "tiny|small|medium|large|huge|gargantuan";
        Ok(PhrasePatterns {
            entry_start: Regex::new(
                r"^([A-Z][A-Za-z'/, -]{0,60}?)(?: ?\(([^)]*)\))?\.(?:\s+(.*))?$",
            )?,
            header_field: Regex::new(
                r"(?i)^(armor class|ac|initiative|hit points|hp|speed|saving throws|skills|(?:damage )?vulnerabilities|(?:damage )?resistances|(?:damage )?immunities|condition immunities|gear|senses|languages|challenge(?: rating)?|cr|proficiency bonus)\b:?\s*(.*)$",
            )?,
            creature_line: Regex::new(&format!(r"(?i)^({sizes})(?: or (?:{sizes}))?,? (.+)$"))?,
            initiative: Regex::new(r"(?i)initiative:? ([+-]\d+)")?,
            first_number: Regex::new(r"(\d+)")?,
            dice_in_brackets: Regex::new(r"\((\d+d\d+(?: ?[+-] ?\d+)?)\)")?,
            walking_speed: Regex::new(r"(?i)^(?:walk )?(\d+)")?,
            special_speed: Regex::new(r"(?i)(burrow|climb|fly|swim) (\d+)")?,
            score_with_modifier: Regex::new(r"(\d+) ?\(([+-]\d+)\)")?,
            score_with_save: Regex::new(
                r"(?i)\b(str|dex|con|int|wis|cha)\w*\s+(\d+)\s+([+-]\d+)\s+([+-]\d+)",
            )?,
            named_bonus: Regex::new(r"([A-Za-z][A-Za-z ]*?) ([+-]\d+)")?,
            challenge_rating: Regex::new(r"^(\d+(?:/\d)?)")?,
            recharge: Regex::new(r"(?i)recharge (\d)")?,
            daily_uses: Regex::new(r"(?i)(\d+)/day")?,
            legendary_action_cost: Regex::new(r"(?i)costs (\d) actions")?,
            legendary_action_uses: Regex::new(
                r"(?i)(?:can take (\d+) legendary actions|legendary action uses: (\d+))",
            )?,
            attack_line: Regex::new(
                r"(?i)(?:melee|ranged)(?: or ranged)? (?:weapon |spell )?attack(?: roll)?: ?([+-]\d+)(?: to hit)?",
            )?,
            reach: Regex::new(r"(?i)reach (\d+)")?,
            range: Regex::new(r"(?i)range (\d+)(?:/(\d+))?")?,
            attack_result: Regex::new(r"(?i)\bhit: ")?,
            damage: Regex::new(&format!(r"(?i)^(?:,? ?(?:plus|and) )?{damage}"))?,
            flat_damage: Regex::new(r"(?i)^(?:,? ?(?:plus|and) )?(\d+) (\w+) damage")?,
            two_handed_damage: Regex::new(&format!(
                r"(?i),? or {damage} if (?:used|wielded) with two hands[^.,]*"
            ))?,
            damage_with_advantage: Regex::new(r"(?i)^,? ?if the attack roll had advantage")?,
            required_saving_throw: Regex::new(
                r"(?i)[^.]*?must (?:succeed on|make) an? dc (\d+) (\w+) saving throw(?: against this magic)?",
            )?,
            named_saving_throw: Regex::new(
                r"(?i)(\w+) saving throw: dc (\d+)[^.]*\.? ?(?:first )?failure: ",
            )?,
            damage_on_failure: Regex::new(&format!(
                r"(?i)(?:taking |or take |(?:the target |it )?takes (?:an extra )?)?{damage}"
            ))?,
            half_on_success: Regex::new(
                r"(?i)(?:,? or |success: )half (?:as much )?(?:the )?damage(?: only)?(?: on a successful (?:one|save|saving throw))?",
            )?,
            size_limit: Regex::new(&format!(
                r"(?i)(?:,? and )?if (?:the target|it) is an? ({sizes}) or smaller(?: creature)?(?:,| and)?"
            ))?,
            grapple: Regex::new(
                r"(?i)(?:,? and )?(?:the target |it )?(?:is|has the) grappled(?: condition)? \(escape dc (\d+)\)(?: from [^.,]*)?",
            )?,
            until_grapple_ends: Regex::new(&format!(
                r"(?i)(?:until (?:the|this) grapple ends|while grappled),? (?:the target|it) (?:is|has the) {condition_list}"
            ))?,
            held_by_grapple: Regex::new(&format!(
                r"(?i)(?:,? and )?(?:the target |it )?(?:is|has the) {condition_list} until (?:the|this) grapple ends"
            ))?,
            conditions: Regex::new(&format!(
                r"(?i)(?:,? ?(?:and|or) )?(?:the (?:target|creature) |it )?(?:(?:is|are|be|becomes?|falls?|has the|have the)(?: also)?(?: knocked)? |knocked ){condition_list}"
            ))?,
            charge: Regex::new(
                r"(?i)(?:if )?the [\w' -]+? (?:moved|moves) (?:at least )?(\d+)\+? feet straight toward (?:it|the target|a creature)(?: immediately before the hit| and then hits it[^,]*)?,?",
            )?,
            second_failure: Regex::new(
                r"(?i)^([^.]*)\. second failure: ([^.]*?)(?: instead of [^.]*)?(?:\.|$)",
            )?,
            success_part: Regex::new(r"(?i)(?:failure or )?success: ")?,
            unknown_requirement: Regex::new(
                r"(?i)\b(?:if|unless|while|when|whenever|instead|each time|each turn|at the start of|at the end of each|can't be|immune)\b",
            )?,
            sentence_end: Regex::new(r"\.(?:\s|$)")?,
            push: Regex::new(
                r"(?i)(?:,? ?(?:and|or) )?(?:the target |it )?(?:is |be )?pushed (?:up to )?(\d+) feet(?: (?:straight )?away(?: from [^.,]*?)?)?(?: and|[.,]|$)",
            )?,
            pull: Regex::new(
                r"(?i)(?:,? ?(?:and|or) )?(?:the target |it )?(?:is |be )?pulled (?:up to )?(\d+) feet(?: (?:straight )?toward [^.,]*?)?(?: and|[.,]|$)",
            )?,
            healing: Regex::new(
                r"(?i)(?:the target|it|another creature|a creature)[^.]*? (?:magically )?regains (?:\d+ )?\((\d+d\d+(?: ?[+-] ?\d+)?)\) hit points",
            )?,
            condition_resistance: Regex::new(&format!(
                r"(?i)advantage on saving throws (?:against being|(?:it makes )?to avoid or end(?: the)?) ((?:{conditions})(?:(?:, |,? (?:and|or) )(?:{conditions}))*)"
            ))?,
            chosen_targets: Regex::new(r"(?i)of (?:its|the [\w -]+?'s) choice")?,
            replaced_attacks: Regex::new(
                r"(?i)replace (one|two|three|any) (?:of (?:the|these) )?attacks? with ([^.]*)",
            )?,
            used_special_action: Regex::new(r"(?i)(?:can use|uses?) (?:its )?([a-z' -]+)")?,
            innately_cast_spell: Regex::new(
                r"(?i)innately cast ([a-z' -]+?)(?: \([^)]*\))?, requiring",
            )?,
            condition: Regex::new(&format!(r"(?i)\b(?:{conditions})\b"))?,
            repeated_saving_throw: Regex::new(
                r"(?i)(?:(?:the|a) (?:target|creature) |it )?(?:can )?repeats? the (?:saving throw|save) at the end of each of (?:its|their) turns",
            )?,
            until_target_turn: Regex::new(r"(?i)until the end of (?:its|the target's) next turn")?,
            until_source_turn: Regex::new(
                r"(?i)until the (start|end) of the [\w -]+?'s next turn",
            )?,
            one_minute: Regex::new(r"(?i)for 1 minute")?,
            creature_requirement: Regex::new(r"(?i)if the target is a creature(?:,| and)?")?,
            cone: Regex::new(r"(?i)(\d+)[- ]foot cone")?,
            line: Regex::new(
                r"(?i)(?:(\d+)[- ]foot line that is|line that is (\d+) feet long and) (\d+) feet wide",
            )?,
            long_line: Regex::new(r"(?i)(\d+)-foot-long, (\d+)-foot[ -]?wide line")?,
            cube: Regex::new(r"(?i)(\d+)[- ]foot cube")?,
            emanation: Regex::new(r"(?i)(\d+)[- ]foot emanation")?,
            everyone_near: Regex::new(r"(?i)each [^.]*?within (\d+) feet of (?:the|it)\b")?,
            sphere: Regex::new(r"(?i)(\d+)[- ]foot[- ]radius")?,
            distance: Regex::new(r"(?i)within (\d+) feet")?,
            single_attack: Regex::new(
                r"(?i)makes? (?:a|one) (?:attack with its )?([a-z' -]+?)(?: attack)?\.",
            )?,
            teleport: Regex::new(
                r"(?i)^the [a-z' -]+? (?:magically )?teleports,?(?: along with any equipment it is wearing or carrying,)? up to (\d+) feet to an unoccupied space it can see\.$",
            )?,
            counted_attacks: Regex::new(
                r"(?i)\b(one|two|three|four|five|six|seven)\b(?: attacks?)?(?: with (?:its|the|their))? ?([a-z' -]*)",
            )?,
            regeneration: Regex::new(r"(?i)regains (\d+) hit points at the start")?,
            regeneration_stop: Regex::new(r"(?i)takes ([^.]*?) damage")?,
            parry: Regex::new(r"(?i)adds (\d+) to its (?:ac|armor class)")?,
            spell_ability: Regex::new(
                r"(?i)(?:using (\w+) as the spellcasting ability|spell ?casting ability is (\w+))",
            )?,
            caster_level: Regex::new(r"(?i)(\d+)(?:st|nd|rd|th)-level spellcaster")?,
            spell_group: Regex::new(
                r"(?i)(?:(at will)|(\d+)/day(?: each)?|(cantrips?) \(at will\)|\d(?:st|nd|rd|th)[ -]level \((\d+) slots?\)): ",
            )?,
            spell_level_remark: Regex::new(r"(?i)\(level (\d) version\)")?,
            filler: Regex::new(
                r"(?i)on a failed save|on a successful (?:one|save)|if the target is a creature|on a success|ending the effect on itself|success:|failure:|on a failure|after 1 minute, it succeeds automatically|[^.]*? exhales [^.]*? in an?|[^.]*? beats its wings|one creature [^.]*? can see|\b(?:the|target|creature|it|and|or|an?|one|each|in|that|area|must|feet|of)\b",
            )?,
        })
    }
}
