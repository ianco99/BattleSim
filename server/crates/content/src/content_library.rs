use std::collections::BTreeMap;
use std::collections::btree_map::Values;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use rules::rulesets::Edition;

use crate::monsters::MonsterDefinition;
use crate::spells::SpellDefinition;
use crate::{ContentEntry, ContentError, ContentProblem};

#[derive(Debug)]
pub struct ContentLibrary {
    edition: Edition,
    monsters_by_id: BTreeMap<String, MonsterDefinition>,
    spells_by_id: BTreeMap<String, SpellDefinition>,
}

impl ContentLibrary {
    const FILE_EXTENSION: &str = "json";

    pub fn load(edition: Edition, content_folder: &Path) -> Result<ContentLibrary, ContentError> {
        let edition_folder: PathBuf = content_folder.join(edition.id());
        let monsters_by_id: BTreeMap<String, MonsterDefinition> =
            ContentLibrary::load_entries::<MonsterDefinition>(&edition_folder)?;
        let spells_by_id: BTreeMap<String, SpellDefinition> =
            ContentLibrary::load_entries::<SpellDefinition>(&edition_folder)?;
        ContentLibrary::check_mentioned_spells(&edition_folder, &spells_by_id)?;

        Ok(ContentLibrary {
            edition,
            monsters_by_id,
            spells_by_id,
        })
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

    fn check_mentioned_spells(
        edition_folder: &Path,
        spells_by_id: &BTreeMap<String, SpellDefinition>,
    ) -> Result<(), ContentError> {
        for spell in spells_by_id.values() {
            for spell_id in spell.mentioned_spell_ids() {
                if !spells_by_id.contains_key(spell_id) {
                    return Err(ContentError::InvalidEntry {
                        path: ContentLibrary::entry_path::<SpellDefinition>(
                            edition_folder,
                            spell.id(),
                        ),
                        source: ContentProblem::UnknownSpell {
                            spell_id: spell_id.to_string(),
                        },
                    });
                }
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
