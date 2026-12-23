use std::path::Path;

use api::homebrew::HomebrewLimits;
use content::ContentLibrary;
use rules::rulesets::Edition;

const CONTENT_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../content");

#[test]
fn every_srd_monster_stays_within_the_homebrew_limits() {
    for edition in [Edition::Srd51, Edition::Srd52] {
        let library: ContentLibrary =
            ContentLibrary::load(edition, Path::new(CONTENT_FOLDER)).unwrap();
        for monster in library.monsters() {
            assert_eq!(HomebrewLimits::check(monster), Ok(()), "{}", monster.id);
        }
    }
}
