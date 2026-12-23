import type { ReactElement } from "react";
import type { CombatantFeature } from "../../protocol/generated/CombatantFeature";
import type { CombatantSheet } from "../../protocol/generated/CombatantSheet";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { ConditionView } from "../../protocol/generated/ConditionView";
import type { PrivateView } from "../../protocol/generated/PrivateView";
import { useStore } from "../../services/useStore";
import { StatBlockPanel } from "../sheets/StatBlockPanel";
import { CombatantTools } from "./CombatantTools";
import { GroupPanel } from "./GroupPanel";
import { HitPointTools } from "./HitPointTools";
import { ResourceTools } from "./ResourceTools";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SelectionShortcuts } from "./SelectionShortcuts";
import { TableModel } from "./TableModel";
import type { TableToolState } from "./TableToolStore";

export function CombatantPanel(): ReactElement {
    const { connection, toolStore, model }: OpenRoom = useRoom();
    const { selectedCombatantIDs }: TableToolState = useStore(toolStore);
    const selectedCombatants: CombatantView[] = model.combatantsAmong(selectedCombatantIDs);
    const combatant: CombatantView | null = selectedCombatants[0] ?? null;
    if (selectedCombatants.length > 1 && model.isDungeonMaster)
        return <GroupPanel combatants={selectedCombatants} />;
    if (combatant === null)
        return (
            <div className="combatant-panel">
                <p className="hint">Select a combatant on the map or in the turn order.</p>
                {model.isDungeonMaster && (
                    <>
                        <p className="hint">Shift-click or shift-drag on the map to select several at once.</p>
                        <SelectionShortcuts />
                    </>
                )}
            </div>
        );

    const sheet: CombatantSheet | null = model.sheet(combatant.id);
    const isOwnPlayerCombatant: boolean = !model.isDungeonMaster && model.isOwnCombatant(combatant);

    return (
        <div className="combatant-panel">
            <div className="combatant-title">
                <h3>{combatant.name}</h3>
                <span>{TableModel.describeHealth(combatant.health)}</span>
            </div>
            <LifeStateLine combatant={combatant} />
            {model.isDungeonMaster && <HitPointTools combatant={combatant} />}
            {combatant.private !== null && <PrivateLine details={combatant.private} />}
            <ResourceTools combatant={combatant} />
            {combatant.conditions.length > 0 && (
                <ul className="condition-list">
                    {combatant.conditions.map((condition: ConditionView) => (
                        <li key={condition.description}>
                            <strong>{condition.description}</strong> <span className="hint">{condition.ending}</span>
                        </li>
                    ))}
                </ul>
            )}
            {combatant.active_effects.length > 0 && (
                <p>
                    <span className="hint">Under</span> {TableModel.describeEffects(combatant.active_effects)}
                </p>
            )}
            {isOwnPlayerCombatant && (
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void =>
                        void connection.request({ release_combatant: { combatant_id: combatant.id } })
                    }
                >
                    Give this combatant back to the DM
                </button>
            )}
            {model.isDungeonMaster && <CombatantTools key={combatant.id} combatant={combatant} />}
            {sheet !== null && sheet.features.length > 0 && (
                <details open={true}>
                    <summary>Run by hand</summary>
                    <ul className="condition-list">
                        {sheet.features.map((feature: CombatantFeature) => (
                            <li key={feature.name}>
                                <strong>{feature.name}</strong> <span className="hint">{feature.text}</span>
                            </li>
                        ))}
                    </ul>
                </details>
            )}
            {sheet !== null && (
                <details>
                    <summary>Stat block</summary>
                    <StatBlockPanel sheet={sheet.stat_block} />
                </details>
            )}
        </div>
    );
}

function LifeStateLine(properties: { combatant: CombatantView }): ReactElement | null {
    const lifeState = properties.combatant.life_state;
    if (lifeState === "alive")
        return null;
    if (typeof lifeState === "object")
        return (
            <p>
                Dying: {lifeState.dying.successes} successes, {lifeState.dying.failures} failures
            </p>
        );
    return <p>{lifeState === "stable" ? "Stable at 0 hit points" : "Dead"}</p>;
}

function PrivateLine(properties: { details: PrivateView }): ReactElement {
    const details: PrivateView = properties.details;
    return (
        <div className="private-lines">
            <p>
                AC {details.armor_class} · speed {details.speed_in_feet} ft
                {details.has_used_reaction && " · reaction used"}
                {details.exhaustion_level > 0 && ` · exhaustion ${details.exhaustion_level}`}
            </p>
            {details.concentration !== null && <p>Concentrating on {details.concentration}</p>}
            {details.readied_action !== null && <p>Readied: “{details.readied_action.trigger}”</p>}
        </div>
    );
}
