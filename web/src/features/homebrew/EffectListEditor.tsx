import type { ReactElement } from "react";
import type { Effect } from "../../protocol/generated/Effect";
import { EffectEditor } from "./EffectEditor";

export interface EffectListEditorProperties {
    effects: readonly Effect[];
    canRequireSavingThrow: boolean;
    onChange: (effects: Effect[]) => void;
}

export function EffectListEditor(properties: EffectListEditorProperties): ReactElement {
    function add(effect: Effect): void {
        properties.onChange([...properties.effects, effect]);
    }

    return (
        <div className="effect-list">
            {properties.effects.map((effect: Effect, effectIndex: number) => (
                <div key={effectIndex} className="effect-row">
                    <EffectEditor
                        effect={effect}
                        onChange={(changedEffect: Effect): void =>
                            properties.onChange(properties.effects.with(effectIndex, changedEffect))
                        }
                    />
                    <button
                        type="button"
                        className="quiet small"
                        aria-label="Remove this effect"
                        onClick={(): void => properties.onChange(properties.effects.toSpliced(effectIndex, 1))}
                    >
                        ✕
                    </button>
                </div>
            ))}
            <div className="button-row">
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => add({ damage: { dice: "1d6", damage_type: "fire" } })}
                >
                    + Damage
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void =>
                        add({ apply_condition: { condition: "poisoned", duration: "until_end_of_next_turn" } })
                    }
                >
                    + Condition
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => add({ push: { distance_in_feet: 10 } })}
                >
                    + Push
                </button>
                <button type="button" className="quiet small" onClick={(): void => add({ heal: { dice: "2d8" } })}>
                    + Healing
                </button>
                {properties.canRequireSavingThrow && (
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            add({
                                require_saving_throw: {
                                    saving_throw: { ability: "constitution", difficulty_class: 12 },
                                    failure_effects: [],
                                    is_damage_halved_on_success: false,
                                },
                            })
                        }
                    >
                        + Saving throw
                    </button>
                )}
            </div>
        </div>
    );
}
