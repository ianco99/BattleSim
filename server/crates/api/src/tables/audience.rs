use crate::rooms::RoomMember;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Audience {
    DungeonMaster,
    Players,
}

impl Audience {
    pub const ALL: [Audience; 2] = [Audience::DungeonMaster, Audience::Players];

    pub fn of(member: &RoomMember) -> Audience {
        if member.is_dungeon_master() {
            Audience::DungeonMaster
        } else {
            Audience::Players
        }
    }
}
