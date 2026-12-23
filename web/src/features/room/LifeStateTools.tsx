import type { ReactElement } from "react";
import { SelectField } from "../../layout/SelectField";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { LifeState } from "../../protocol/generated/LifeState";
import { PipRow } from "./PipRow";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface LifeStateToolsProperties {
    combatant: CombatantView;
}

type LifeStateName = "alive" | "dying" | "stable" | "dead";

const lifeStateNames: readonly LifeStateName[] = ["alive", "dying", "stable", "dead"];
const mostUndecidedDeathSaves: number = 2;

export function LifeStateTools(properties: LifeStateToolsProperties): ReactElement {
    const { connection }: OpenRoom = useRoom();
    const combatant: CombatantView = properties.combatant;
    const lifeState: LifeState = combatant.life_state;

    function change(nextLifeState: LifeState): void {
        void connection.command({
            set_life_state: { combatant_id: combatant.id, life_state: nextLifeState },
        });
    }

    return (
        <>
            <SelectField
                label="State"
                value={typeof lifeState === "object" ? "dying" : lifeState}
                options={lifeStateNames}
                onChange={(name: LifeStateName): void =>
                    change(name === "dying" ? { dying: { successes: 0, failures: 0 } } : name)
                }
            />
            {typeof lifeState === "object" && (
                <div className="resource-tools">
                    <PipRow
                        label="Death saves passed"
                        count={lifeState.dying.successes}
                        maximum={mostUndecidedDeathSaves}
                        onChange={(successes: number): void =>
                            change({ dying: { ...lifeState.dying, successes } })
                        }
                    />
                    <PipRow
                        label="Death saves failed"
                        count={lifeState.dying.failures}
                        maximum={mostUndecidedDeathSaves}
                        onChange={(failures: number): void => change({ dying: { ...lifeState.dying, failures } })}
                    />
                </div>
            )}
        </>
    );
}
