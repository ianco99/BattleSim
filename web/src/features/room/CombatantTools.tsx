import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { NumberInput } from "../../layout/NumberInput";
import type { ActiveEffectView } from "../../protocol/generated/ActiveEffectView";
import type { CombatantController } from "../../protocol/generated/CombatantController";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { Condition } from "../../protocol/generated/Condition";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import type { DamageType } from "../../protocol/generated/DamageType";
import type { DungeonMasterCommand } from "../../protocol/generated/DungeonMasterCommand";
import type { MemberView } from "../../protocol/generated/MemberView";
import { ConditionChoices } from "./ConditionChoices";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface CombatantToolsProperties {
    combatant: CombatantView;
}

const damageTypes: readonly DamageType[] = [
    "acid", "bludgeoning", "cold", "fire", "force", "lightning", "necrotic",
    "piercing", "poison", "psychic", "radiant", "slashing", "thunder",
];
const highestExhaustionLevel: number = 6;

export function CombatantTools(properties: CombatantToolsProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const [amount, setAmount]: [number, Dispatch<SetStateAction<number>>] = useState<number>(5);
    const [damageType, setDamageType]: [DamageType, Dispatch<SetStateAction<DamageType>>] =
        useState<DamageType>("bludgeoning");
    const [conditionName, setConditionName]: [string, Dispatch<SetStateAction<string>>] = useState<string>("prone");
    const [sourceID, setSourceID]: [number | null, Dispatch<SetStateAction<number | null>>] = useState<number | null>(
        null,
    );

    function command(dungeonMasterCommand: DungeonMasterCommand): void {
        void connection.request({ command_battle: { command: dungeonMasterCommand } });
    }

    function changeController(event: ChangeEvent<HTMLSelectElement>): void {
        const choice: string = event.target.value;
        const controller: CombatantController =
            choice === "dungeon_master" || choice === "automatic"
                ? choice
                : { player: { user_id: Number(choice) } };
        void connection.request({ set_controller: { combatant_id: combatant.id, controller } });
    }

    const controllerChoice: string =
        typeof combatant.controller === "object" ? String(combatant.controller.player.user_id) : combatant.controller;
    const condition: Condition | null = ConditionChoices.create(conditionName, sourceID);

    return (
        <div className="combatant-tools">
            <label className="field">
                <span>Controlled by</span>
                <select value={controllerChoice} onChange={changeController}>
                    <option value="dungeon_master">The DM</option>
                    <option value="automatic">Automatic</option>
                    {model.table.members
                        .filter((member: MemberView) => member.role === "player")
                        .map((member: MemberView) => (
                            <option key={member.user_id} value={member.user_id}>
                                {member.username}
                            </option>
                        ))}
                </select>
            </label>
            <div className="tool-line">
                <NumberInput
                    label="Amount of hit points"
                    value={amount}
                    minimum={1}
                    maximum={999}
                    onChange={setAmount}
                />
                <select
                    aria-label="Damage type"
                    value={damageType}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        setDamageType(
                            damageTypes.find((candidate: DamageType) => candidate === event.target.value) ??
                                "bludgeoning",
                        )
                    }
                >
                    {damageTypes.map((candidate: DamageType) => (
                        <option key={candidate}>{candidate}</option>
                    ))}
                </select>
                <button
                    type="button"
                    className="danger small"
                    onClick={(): void =>
                        command({ deal_damage: { combatant_id: combatant.id, amount, damage_type: damageType } })
                    }
                >
                    Damage
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => command({ restore_hit_points: { combatant_id: combatant.id, amount } })}
                >
                    Heal
                </button>
            </div>
            <div className="tool-line">
                <select
                    aria-label="Condition"
                    value={conditionName}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void => setConditionName(event.target.value)}
                >
                    {ConditionChoices.names.map((name: string) => (
                        <option key={name}>{name}</option>
                    ))}
                </select>
                {ConditionChoices.needsSource(conditionName) && (
                    <select
                        aria-label="Caused by"
                        value={sourceID ?? ""}
                        onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                            setSourceID(event.target.value === "" ? null : Number(event.target.value))
                        }
                    >
                        <option value="">caused by…</option>
                        {model.table.combatants
                            .filter((candidate: CombatantView) => candidate.id !== combatant.id)
                            .map((candidate: CombatantView) => (
                                <option key={candidate.id} value={candidate.id}>
                                    {candidate.name}
                                </option>
                            ))}
                    </select>
                )}
                <button
                    type="button"
                    className="quiet small"
                    disabled={condition === null}
                    onClick={(): void => {
                        if (condition !== null)
                            command({ apply_condition: { combatant_id: combatant.id, condition } });
                    }}
                >
                    Apply
                </button>
            </div>
            {combatant.conditions.length > 0 && (
                <div className="button-row">
                    {combatant.conditions.map((activeCondition: ConditionView) => (
                        <button
                            key={activeCondition.description}
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                command({
                                    remove_condition: {
                                        combatant_id: combatant.id,
                                        condition: activeCondition.condition,
                                    },
                                })
                            }
                        >
                            End {activeCondition.description}
                        </button>
                    ))}
                </div>
            )}
            {combatant.active_effects.length > 0 && (
                <div className="button-row">
                    {combatant.active_effects.map((activeEffect: ActiveEffectView, effectIndex: number) => (
                        <button
                            key={effectIndex}
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                command({ end_effect: { combatant_id: combatant.id, source: activeEffect.source } })
                            }
                        >
                            End {activeEffect.name}
                        </button>
                    ))}
                </div>
            )}
            <label className="field">
                <span>Exhaustion</span>
                <select
                    value={combatant.private?.exhaustion_level ?? 0}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        command({
                            set_exhaustion_level: {
                                combatant_id: combatant.id,
                                exhaustion_level: Number(event.target.value),
                            },
                        })
                    }
                >
                    {Array.from({ length: highestExhaustionLevel + 1 }, (_: unknown, level: number) => (
                        <option key={level}>{level}</option>
                    ))}
                </select>
            </label>
            <div className="button-row">
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void =>
                        void connection.request({
                            set_concealed: { combatant_id: combatant.id, is_concealed: !combatant.is_concealed },
                        })
                    }
                >
                    {combatant.is_concealed ? "Show to players" : "Hide from players"}
                </button>
                {combatant.is_hiding && (
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void => command({ reveal_combatant: { combatant_id: combatant.id } })}
                    >
                        Found by its enemies
                    </button>
                )}
                {combatant.private?.readied_action != null && (
                    <button
                        type="button"
                        className="small"
                        onClick={(): void => command({ trigger_readied_action: { combatant_id: combatant.id } })}
                    >
                        Trigger: “{combatant.private.readied_action.trigger}”
                    </button>
                )}
                <button
                    type="button"
                    className="danger small"
                    onClick={(): void => command({ remove_combatant: { combatant_id: combatant.id } })}
                >
                    Remove
                </button>
            </div>
        </div>
    );
}
