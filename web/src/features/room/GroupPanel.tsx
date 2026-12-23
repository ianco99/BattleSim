import type { ReactElement } from "react";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import { CheckForm } from "./CheckForm";
import { ConditionTools } from "./ConditionTools";
import { DamageTools } from "./DamageTools";
import { ImproviseForm } from "./ImproviseForm";
import { PresenceTools } from "./PresenceTools";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";

export interface GroupPanelProperties {
    combatants: readonly CombatantView[];
}

export function GroupPanel(properties: GroupPanelProperties): ReactElement {
    const { toolStore }: OpenRoom = useRoom();
    const combatants: readonly CombatantView[] = properties.combatants;
    const combatantIDs: number[] = combatants.map((combatant: CombatantView) => combatant.id);

    return (
        <div className="panel-sections">
            <section>
                <div className="combatant-title">
                    <h3>{combatants.length} selected</h3>
                    <button type="button" className="quiet small" onClick={(): void => toolStore.select(null)}>
                        Select nothing
                    </button>
                </div>
                <div className="button-row">
                    {combatants.map((combatant: CombatantView) => (
                        <button
                            key={combatant.id}
                            type="button"
                            className="chip"
                            title="Take out of the selection"
                            onClick={(): void => toolStore.toggleSelected(combatant.id)}
                        >
                            {combatant.name}{" "}
                            <span className="hint">{TableModel.describeHealth(combatant.health)}</span> ×
                        </button>
                    ))}
                </div>
            </section>
            <section>
                <h3>All of them</h3>
                <DamageTools combatantIDs={combatantIDs} />
                <ConditionTools combatantIDs={combatantIDs} />
                <PresenceTools combatants={combatants} />
            </section>
            <section>
                <h3>Roll a check or save</h3>
                <CheckForm combatantIDs={combatantIDs} />
            </section>
            <section>
                <h3>Improvise something</h3>
                <ImproviseForm combatantIDs={combatantIDs} />
            </section>
        </div>
    );
}
