import type { Ability } from "../../protocol/generated/Ability";
import type { BasicAction } from "../../protocol/generated/BasicAction";
import type { ConditionKind } from "../../protocol/generated/ConditionKind";
import type { CreatureSize } from "../../protocol/generated/CreatureSize";
import type { CreatureTrait } from "../../protocol/generated/CreatureTrait";
import type { CreatureType } from "../../protocol/generated/CreatureType";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { MovementKind } from "../../protocol/generated/MovementKind";

export type PlainTrait = Extract<CreatureTrait, string>;

export class MonsterChoices {
    public static readonly abilities: readonly Ability[] = [
        "strength",
        "dexterity",
        "constitution",
        "intelligence",
        "wisdom",
        "charisma",
    ];
    public static readonly sizes: readonly CreatureSize[] = [
        "tiny",
        "small",
        "medium",
        "large",
        "huge",
        "gargantuan",
    ];
    public static readonly creatureTypes: readonly CreatureType[] = [
        "aberration",
        "beast",
        "celestial",
        "construct",
        "dragon",
        "elemental",
        "fey",
        "fiend",
        "giant",
        "humanoid",
        "monstrosity",
        "ooze",
        "plant",
        "undead",
    ];
    public static readonly movementKinds: readonly MovementKind[] = ["burrowing", "climbing", "flying", "swimming"];
    public static readonly damageTypes: readonly DamageType[] = [
        "acid",
        "bludgeoning",
        "cold",
        "fire",
        "force",
        "lightning",
        "necrotic",
        "piercing",
        "poison",
        "psychic",
        "radiant",
        "slashing",
        "thunder",
    ];
    public static readonly conditions: readonly ConditionKind[] = [
        "blinded",
        "charmed",
        "deafened",
        "frightened",
        "grappled",
        "incapacitated",
        "invisible",
        "paralyzed",
        "petrified",
        "poisoned",
        "prone",
        "restrained",
        "stunned",
        "unconscious",
    ];
    public static readonly bonusActions: readonly BasicAction[] = ["dash", "disengage", "dodge", "help", "hide"];
    public static readonly plainTraits: readonly PlainTrait[] = [
        "aggressive",
        "blood_frenzy",
        "elusive",
        "evasion",
        "flyby",
        "initiative_advantage",
        "legendary_resistance",
        "lucky",
        "magic_resistance",
        "magic_weapons",
        "pack_tactics",
        "relentless_endurance",
        "undead_fortitude",
    ];
    public static readonly challengeRatings: readonly string[] = MonsterChoices.createChallengeRatings(30);

    private static createChallengeRatings(highestRating: number): string[] {
        const challengeRatings: string[] = ["0", "1/8", "1/4", "1/2"];
        for (let rating: number = 1; rating <= highestRating; rating += 1)
            challengeRatings.push(String(rating));
        return challengeRatings;
    }
}
