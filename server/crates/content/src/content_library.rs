use std::collections::BTreeMap;
use std::collections::btree_map::Values;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use rules::rulesets::Edition;

use crate::characters::{BackgroundDefinition, ClassDefinition, SpeciesDefinition};
use crate::equipment::{ArmorDefinition, WeaponDefinition};
use crate::monsters::MonsterDefinition;
use crate::spells::SpellDefinition;
use crate::{ContentEntry, ContentError, ContentProblem};

#[derive(Debug)]
pub struct ContentLibrary {
    edition: Edition,
    monsters_by_id: BTreeMap<String, MonsterDefinition>,
    spells_by_id: BTreeMap<String, SpellDefinition>,
    species_by_id: BTreeMap<String, SpeciesDefinition>,
    classes_by_id: BTreeMap<String, ClassDefinition>,
    backgrounds_by_id: BTreeMap<String, BackgroundDefinition>,
    weapons_by_id: BTreeMap<String, WeaponDefinition>,
    armors_by_id: BTreeMap<String, ArmorDefinition>,
}

impl ContentLibrary {
    const FILE_EXTENSION: &str = "json";

    pub fn load(edition: Edition, content_folder: &Path) -> Result<ContentLibrary, ContentError> {
        let edition_folder: PathBuf = content_folder.join(edition.id());
        let monsters_by_id: BTreeMap<String, MonsterDefinition> =
            ContentLibrary::load_entries::<MonsterDefinition>(&edition_folder)?;
        let spells_by_id: BTreeMap<String, SpellDefinition> =
            ContentLibrary::load_entries::<SpellDefinition>(&edition_folder)?;
        for spell in spells_by_id.values() {
            ContentLibrary::check_mentioned_spells(
                &edition_folder,
                spell,
                &spell.mentioned_spell_ids(),
                &spells_by_id,
            )?;
        }
        for monster in monsters_by_id.values() {
            if let Err(source) = monster.check_against_spells(&spells_by_id) {
                return Err(ContentError::InvalidEntry {
                    path: ContentLibrary::entry_path::<MonsterDefinition>(
                        &edition_folder,
                        monster.id(),
                    ),
                    source,
                });
            }
        }

        Ok(ContentLibrary {
            edition,
            monsters_by_id,
            spells_by_id,
            species_by_id: ContentLibrary::load_entries::<SpeciesDefinition>(&edition_folder)?,
            classes_by_id: ContentLibrary::load_entries::<ClassDefinition>(&edition_folder)?,
            backgrounds_by_id: ContentLibrary::load_entries::<BackgroundDefinition>(
                &edition_folder,
            )?,
            weapons_by_id: ContentLibrary::load_entries::<WeaponDefinition>(&edition_folder)?,
            armors_by_id: ContentLibrary::load_entries::<ArmorDefinition>(&edition_folder)?,
        })
    }

    pub fn check_monster(&self, monster: &MonsterDefinition) -> Result<(), ContentProblem> {
        monster.check()?;
        monster.check_against_spells(&self.spells_by_id)
    }

    pub fn edition(&self) -> Edition {
        self.edition
    }

    pub fn monsters(&self) -> Values<'_, String, MonsterDefinition> {
        self.monsters_by_id.values()
    }

    pub fn find_monster(&self, monster_id: &str) -> Option<&MonsterDefinition> {
        self.monsters_by_id.get(monster_id)
    }

    pub fn spells(&self) -> Values<'_, String, SpellDefinition> {
        self.spells_by_id.values()
    }

    pub fn find_spell(&self, spell_id: &str) -> Option<&SpellDefinition> {
        self.spells_by_id.get(spell_id)
    }

    pub fn species(&self) -> Values<'_, String, SpeciesDefinition> {
        self.species_by_id.values()
    }

    pub fn find_species(&self, species_id: &str) -> Option<&SpeciesDefinition> {
        self.species_by_id.get(species_id)
    }

    pub fn classes(&self) -> Values<'_, String, ClassDefinition> {
        self.classes_by_id.values()
    }

    pub fn find_class(&self, class_id: &str) -> Option<&ClassDefinition> {
        self.classes_by_id.get(class_id)
    }

    pub fn backgrounds(&self) -> Values<'_, String, BackgroundDefinition> {
        self.backgrounds_by_id.values()
    }

    pub fn find_background(&self, background_id: &str) -> Option<&BackgroundDefinition> {
        self.backgrounds_by_id.get(background_id)
    }

    pub fn weapons(&self) -> Values<'_, String, WeaponDefinition> {
        self.weapons_by_id.values()
    }

    pub fn find_weapon(&self, weapon_id: &str) -> Option<&WeaponDefinition> {
        self.weapons_by_id.get(weapon_id)
    }

    pub fn armors(&self) -> Values<'_, String, ArmorDefinition> {
        self.armors_by_id.values()
    }

    pub fn find_armor(&self, armor_id: &str) -> Option<&ArmorDefinition> {
        self.armors_by_id.get(armor_id)
    }

    fn check_mentioned_spells<TEntry: ContentEntry>(
        edition_folder: &Path,
        entry: &TEntry,
        mentioned_spell_ids: &[&str],
        spells_by_id: &BTreeMap<String, SpellDefinition>,
    ) -> Result<(), ContentError> {
        for spell_id in mentioned_spell_ids {
            if !spells_by_id.contains_key(*spell_id) {
                return Err(ContentError::InvalidEntry {
                    path: ContentLibrary::entry_path::<TEntry>(edition_folder, entry.id()),
                    source: ContentProblem::UnknownSpell {
                        spell_id: (*spell_id).to_string(),
                    },
                });
            }
        }
        Ok(())
    }

    fn entry_path<TEntry: ContentEntry>(edition_folder: &Path, entry_id: &str) -> PathBuf {
        edition_folder
            .join(TEntry::FOLDER_NAME)
            .join(entry_id)
            .with_extension(ContentLibrary::FILE_EXTENSION)
    }

    fn load_entries<TEntry: ContentEntry>(
        edition_folder: &Path,
    ) -> Result<BTreeMap<String, TEntry>, ContentError> {
        let entry_folder: PathBuf = edition_folder.join(TEntry::FOLDER_NAME);
        let mut entries_by_id: BTreeMap<String, TEntry> = BTreeMap::new();
        for path in ContentLibrary::content_files_in(&entry_folder)? {
            let entry: TEntry = ContentLibrary::load_entry::<TEntry>(&path)?;
            entries_by_id.insert(entry.id().to_string(), entry);
        }
        Ok(entries_by_id)
    }

    fn content_files_in(folder: &Path) -> Result<Vec<PathBuf>, ContentError> {
        let mut paths: Vec<PathBuf> = Vec::new();
        let directory: fs::ReadDir =
            fs::read_dir(folder).map_err(|source| ContentError::Unreadable {
                path: folder.to_path_buf(),
                source,
            })?;
        for directory_entry in directory {
            let path: PathBuf = directory_entry
                .map_err(|source| ContentError::Unreadable {
                    path: folder.to_path_buf(),
                    source,
                })?
                .path();
            if path.extension() == Some(OsStr::new(ContentLibrary::FILE_EXTENSION)) {
                paths.push(path);
            }
        }
        paths.sort();
        Ok(paths)
    }

    fn load_entry<TEntry: ContentEntry>(path: &Path) -> Result<TEntry, ContentError> {
        let text: String = fs::read_to_string(path).map_err(|source| ContentError::Unreadable {
            path: path.to_path_buf(),
            source,
        })?;
        let entry: TEntry =
            serde_json::from_str(&text).map_err(|source| ContentError::InvalidJson {
                path: path.to_path_buf(),
                source,
            })?;

        if path.file_stem() != Some(OsStr::new(entry.id())) {
            return Err(ContentError::InvalidEntry {
                path: path.to_path_buf(),
                source: ContentProblem::IdDoesNotMatchFileName {
                    id: entry.id().to_string(),
                },
            });
        }
        entry.check().map_err(|source| ContentError::InvalidEntry {
            path: path.to_path_buf(),
            source,
        })?;
        Ok(entry)
    }
}
