use rules::rulesets::Edition;

pub struct SkirmishSettings {
    pub seed: u64,
    pub edition: Edition,
    pub monster_ids: Vec<String>,
}

impl SkirmishSettings {
    const SEED_ARGUMENT: &str = "--seed";
    const EDITION_ARGUMENT: &str = "--edition";
    const MONSTERS_ARGUMENT: &str = "--monsters";
    const MONSTER_SEPARATOR: char = ',';
    const DEFAULT_SEED: u64 = 16;
    const DEFAULT_MONSTER_IDS: [&str; 2] = ["ghoul", "skeleton"];

    pub fn from_arguments(arguments: &[String]) -> SkirmishSettings {
        let mut settings: SkirmishSettings = SkirmishSettings {
            seed: SkirmishSettings::DEFAULT_SEED,
            edition: Edition::Srd52,
            monster_ids: Vec::new(),
        };

        for name_and_value in arguments.windows(2) {
            let value: &str = &name_and_value[1];
            match name_and_value[0].as_str() {
                SkirmishSettings::SEED_ARGUMENT => {
                    settings.seed = value.parse::<u64>().expect("--seed takes a whole number");
                }
                SkirmishSettings::EDITION_ARGUMENT => {
                    settings.edition = SkirmishSettings::find_edition(value);
                }
                SkirmishSettings::MONSTERS_ARGUMENT => {
                    for monster_id in value.split(SkirmishSettings::MONSTER_SEPARATOR) {
                        settings.monster_ids.push(String::from(monster_id));
                    }
                }
                _ => {}
            }
        }

        if settings.monster_ids.is_empty() {
            for monster_id in SkirmishSettings::DEFAULT_MONSTER_IDS {
                settings.monster_ids.push(String::from(monster_id));
            }
        }
        settings
    }

    fn find_edition(edition_id: &str) -> Edition {
        for edition in Edition::ALL {
            if edition.id() == edition_id {
                return edition;
            }
        }
        panic!("--edition takes srd-5.1 or srd-5.2");
    }
}
