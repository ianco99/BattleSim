use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TableProblem {
    #[error("Only the DM can do that")]
    OnlyDungeonMaster,
    #[error("Only a player can do that")]
    OnlyPlayer,
    #[error("You are not in this room")]
    NotAMember,
    #[error("You do not control {combatant_name}")]
    NotInControl { combatant_name: String },
    #[error("{message}")]
    RuleBroken { message: String },
    #[error("That combatant is not in the battle")]
    UnknownCombatant,
    #[error("There is no monster called {monster_id}")]
    UnknownMonster { monster_id: String },
    #[error("That creature could not be read")]
    UnknownCreature,
    #[error("{name} is made for {needed_edition}, and this room plays {room_edition}")]
    WrongEdition {
        name: String,
        needed_edition: String,
        room_edition: String,
    },
    #[error("Add between 1 and {maximum_count} at a time")]
    WrongCount { maximum_count: u32 },
    #[error("A battle holds at most {maximum_count} combatants")]
    TooManyCombatants { maximum_count: usize },
    #[error("There is no free space left on the battlefield")]
    NoFreeSpace,
    #[error("A battlefield measures {shortest_side_in_feet} to {longest_side_in_feet} ft per side")]
    BattlefieldSize {
        shortest_side_in_feet: u32,
        longest_side_in_feet: u32,
    },
    #[error("Answer the pending reaction first")]
    ReactionPending,
    #[error("This battle is over. Start a new one first")]
    BattleOver,
    #[error("There is nothing to undo")]
    NothingToUndo,
    #[error("There is nothing to redo")]
    NothingToRedo,
    #[error("The DM is preparing the scene")]
    CurtainDrawn,
    #[error("A scene needs a name of 1 to {longest_name} letters")]
    SceneName { longest_name: usize },
    #[error("A room holds at most {maximum_count} scenes")]
    TooManyScenes { maximum_count: usize },
    #[error("That scene no longer exists")]
    UnknownScene,
    #[error("The scene on the table cannot be removed")]
    SceneOnTheTable,
    #[error("Your token moves with your turn while the battle is on")]
    TokenBoundToTurn,
    #[error("That space is taken")]
    SpaceTaken,
    #[error("Do between 1 and {maximum_count} things at a time")]
    WrongCommandCount { maximum_count: usize },
    #[error("A roll is named with at most {longest_label} letters")]
    LabelTooLong { longest_label: usize },
    #[error("Claiming is turned off")]
    ClaimingDisabled,
    #[error("You already asked for {name}")]
    AlreadyClaimed { name: String },
    #[error("{name} already has a player")]
    AlreadyControlled { name: String },
    #[error("Wait until the DM answers your other requests")]
    TooManyClaims,
    #[error("That request no longer exists")]
    UnknownClaim,
    #[error("Only a player of this room can control a combatant")]
    ControllerNotAPlayer,
    #[error("The map does not fit there")]
    InvalidMapPlacement,
    #[error("That drawing cannot be read")]
    InvalidStroke,
    #[error("The drawing holds at most {maximum_count} strokes")]
    TooManyStrokes { maximum_count: usize },
}
