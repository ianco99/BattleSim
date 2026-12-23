import type { ReactElement } from "react";
import type { AbilitySheet } from "../../protocol/generated/AbilitySheet";
import type { AttackSheet } from "../../protocol/generated/AttackSheet";
import type { SkillSheet } from "../../protocol/generated/SkillSheet";
import type { SpecialActionSheet } from "../../protocol/generated/SpecialActionSheet";
import type { SpecialSpeed } from "../../protocol/generated/SpecialSpeed";
import type { SpellSheet } from "../../protocol/generated/SpellSheet";
import type { StatBlockSheet } from "../../protocol/generated/StatBlockSheet";
import { SheetLine } from "./SheetLine";
import { SignedNumber } from "./SignedNumber";
import "./sheets.css";

export interface StatBlockPanelProperties {
    sheet: StatBlockSheet;
}

export function StatBlockPanel(properties: StatBlockPanelProperties): ReactElement {
    const sheet: StatBlockSheet = properties.sheet;

    return (
        <section className="card stat-block">
            <div>
                <h2>{sheet.name}</h2>
                <p className="hint capitalized">
                    {sheet.size} {sheet.creature_type}
                </p>
            </div>
            <dl className="vital-numbers">
                <div>
                    <dt>Armor class</dt>
                    <dd>{sheet.armor_class}</dd>
                </div>
                <div>
                    <dt>Hit points</dt>
                    <dd>{sheet.maximum_hit_points}</dd>
                </div>
                <div>
                    <dt>Speed</dt>
                    <dd>
                        {sheet.speed_in_feet} ft
                        {sheet.special_speeds.map((speed: SpecialSpeed) => (
                            <span key={speed.movement_kind} className="hint">
                                , {speed.movement_kind} {speed.in_feet} ft
                            </span>
                        ))}
                    </dd>
                </div>
                <div>
                    <dt>Proficiency</dt>
                    <dd>
                        <SignedNumber value={sheet.proficiency_bonus} />
                    </dd>
                </div>
            </dl>
            <table className="ability-table">
                <thead>
                    <tr>
                        <th>Ability</th>
                        <th>Score</th>
                        <th>Modifier</th>
                        <th>Save</th>
                    </tr>
                </thead>
                <tbody>
                    {sheet.abilities.map((ability: AbilitySheet) => (
                        <tr key={ability.ability}>
                            <th scope="row" className="capitalized">
                                {ability.ability}
                            </th>
                            <td>{ability.score}</td>
                            <td>
                                <SignedNumber value={ability.modifier} />
                            </td>
                            <td className={ability.is_proficient ? "is-proficient" : undefined}>
                                <SignedNumber value={ability.saving_throw_bonus} />
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <SheetLine
                title="Skills"
                texts={sheet.skills.map(
                    (skill: SkillSheet): string =>
                        `${skill.skill.replaceAll("_", " ")} ${skill.bonus >= 0 ? "+" : ""}${skill.bonus}${skill.is_expert ? " (expert)" : ""}`,
                )}
            />
            <SheetLine title="Traits" texts={sheet.traits} />
            <SheetLine title="Resistances" texts={sheet.resistances} />
            <SheetLine title="Immunities" texts={sheet.immunities} />
            <SheetLine title="Vulnerabilities" texts={sheet.vulnerabilities} />
            <SheetLine title="Condition immunities" texts={sheet.condition_immunities} />
            <SheetLine title="Bonus actions" texts={sheet.bonus_action_options} />
            {sheet.multiattack !== "" && <SheetLine title="Multiattack" texts={[sheet.multiattack]} />}
            <h3>Attacks</h3>
            <ul className="action-list">
                {sheet.attacks.map((attack: AttackSheet) => (
                    <li key={attack.attack_index}>
                        <strong>{attack.name}.</strong> <SignedNumber value={attack.attack_bonus} /> to hit,{" "}
                        {attack.range}, {attack.effects}
                    </li>
                ))}
            </ul>
            {sheet.special_actions.length > 0 && (
                <>
                    <h3>Abilities</h3>
                    <ul className="action-list">
                        {sheet.special_actions.map((specialAction: SpecialActionSheet) => (
                            <li key={specialAction.special_action_index}>
                                <strong>{specialAction.name}</strong> ({specialAction.cost}
                                {specialAction.recharge !== null && `, ${specialAction.recharge}`}
                                {specialAction.resource !== null &&
                                    `, ${specialAction.resource_amount} ${specialAction.resource}`}
                                ). {specialAction.effects}
                                {specialAction.manual_effect !== null && ` By hand: ${specialAction.manual_effect}`}
                            </li>
                        ))}
                    </ul>
                </>
            )}
            <SheetLine
                title="Resources"
                texts={sheet.resources.map((resource): string => `${resource.name} ${resource.maximum}`)}
            />
            {sheet.spells.length > 0 && (
                <>
                    <h3>Spells</h3>
                    <p className="hint">
                        Save DC {sheet.spell_difficulty_class}.{" "}
                        {sheet.spell_slots
                            .map((count: number, levelIndex: number): string =>
                                count > 0 ? `Level ${levelIndex + 1}: ${count}` : "",
                            )
                            .filter((text: string): boolean => text !== "")
                            .join(", ")}
                    </p>
                    <ul className="action-list">
                        {sheet.spells.map((spell: SpellSheet) => (
                            <li key={spell.spell_index}>
                                <strong>{spell.name}</strong> ({spell.level === 0 ? "cantrip" : `level ${spell.level}`},{" "}
                                {spell.innate_uses !== null && `${spell.innate_uses}, `}
                                {spell.casting_time}, {spell.range}).{" "}
                                {[spell.resolution, spell.effects]
                                    .filter((text: string): boolean => text !== "")
                                    .join(", ")}
                                {spell.is_run_by_hand && " Run by hand."}
                            </li>
                        ))}
                    </ul>
                </>
            )}
        </section>
    );
}
