import type { DamageAffinities } from "../../protocol/generated/DamageAffinities";
import type { DamageType } from "../../protocol/generated/DamageType";

export type AffinityName =
    | "normal"
    | "vulnerable"
    | "resistant"
    | "immune"
    | "resistant to nonmagical attacks"
    | "immune to nonmagical attacks";

type AffinityListName = keyof DamageAffinities;

export class DamageAffinityChoices {
    private static readonly normal: AffinityName = "normal";
    private static readonly listNameByAffinity: ReadonlyMap<AffinityName, AffinityListName> = new Map<
        AffinityName,
        AffinityListName
    >([
        ["vulnerable", "vulnerabilities"],
        ["resistant", "resistances"],
        ["immune", "immunities"],
        ["resistant to nonmagical attacks", "resistances_to_nonmagical_attacks"],
        ["immune to nonmagical attacks", "immunities_to_nonmagical_attacks"],
    ]);

    public static readonly names: readonly AffinityName[] = [
        DamageAffinityChoices.normal,
        ...DamageAffinityChoices.listNameByAffinity.keys(),
    ];

    public static nameOf(affinities: DamageAffinities, damageType: DamageType): AffinityName {
        for (const [affinityName, listName] of DamageAffinityChoices.listNameByAffinity) {
            if (affinities[listName].includes(damageType))
                return affinityName;
        }
        return DamageAffinityChoices.normal;
    }

    public static change(
        affinities: DamageAffinities,
        damageType: DamageType,
        chosenAffinity: AffinityName,
    ): DamageAffinities {
        const changedAffinities: DamageAffinities = { ...affinities };
        for (const [affinityName, listName] of DamageAffinityChoices.listNameByAffinity) {
            const damageTypes: DamageType[] = [];
            for (const listedType of affinities[listName]) {
                if (listedType !== damageType)
                    damageTypes.push(listedType);
            }
            if (affinityName === chosenAffinity)
                damageTypes.push(damageType);
            changedAffinities[listName] = damageTypes;
        }
        return changedAffinities;
    }
}
