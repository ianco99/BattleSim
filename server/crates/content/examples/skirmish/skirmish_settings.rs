use rules::rulesets::Edition;

pub struct SkirmishSettings {
    pub seed: u64,
    pub edition: Edition,
    pub hero_ids: Vec<String>,
    pub monster_ids: Vec<String>,
}

impl SkirmishSettings {
    const SEED_ARGUMENT: &str = "--seed";
    const EDITION_ARGUMENT: &str = "--edition";
    const HEROES_ARGUMENT: &str = "--heroes";
    const MONSTERS_ARGUMENT: &str = "--monsters";
    const ID_SEPARATOR: char = ',';
    const DEFAULT_SEED: u64 = 16;
    const DEFAULT_HERO_IDS: &str = "ser-aldric,brannoc";
    const DEFAULT_MONSTER_IDS: &str = "ghoul,skeleton";

    pub fn from_arguments(arguments: &[String]) -> SkirmishSettings {
        let mut settings: SkirmishSettings = SkirmishSettings {
            seed: SkirmishSettings::DEFAULT_SEED,
            edition: Edition::Srd52,
            hero_ids: SkirmishSettings::split_ids(SkirmishSettings::DEFAULT_HERO_IDS),
            monster_ids: SkirmishSettings::split_ids(SkirmishSettings::DEFAULT_MONSTER_IDS),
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
                SkirmishSettings::HEROES_ARGUMENT => {
                    settings.hero_ids = SkirmishSettings::split_ids(value);
                }
                SkirmishSettings::MONSTERS_ARGUMENT => {
                    settings.monster_ids = SkirmishSettings::split_ids(value);
                }
                _ => {}
            }
        }

        settings
    }

    fn split_ids(ids: &str) -> Vec<String> {
        let mut split_ids: Vec<String> = Vec::new();
        for id in ids.split(SkirmishSettings::ID_SEPARATOR) {
            split_ids.push(String::from(id));
        }
        split_ids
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
