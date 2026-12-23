import type { ReactElement } from "react";
import type { CombatantChances } from "../../protocol/generated/CombatantChances";
import type { SideChances } from "../../protocol/generated/SideChances";
import type { SimulationView } from "../../protocol/generated/SimulationView";
import { Proportion } from "./Proportion";
import { TableModel } from "./TableModel";

export interface SimulationResultProperties {
    simulation: SimulationView;
    requestedCount: number;
    isOutdated: boolean;
}

export function SimulationResult(properties: SimulationResultProperties): ReactElement {
    const simulation: SimulationView = properties.simulation;
    const battleCount: number = simulation.battle_count;

    return (
        <>
            {properties.isOutdated && (
                <p className="hint">The battle has moved on since this simulation. Simulate again for new odds.</p>
            )}
            <h4>Chance to win</h4>
            <ul className="win-chances">
                {simulation.sides.map((side: SideChances) => (
                    <WinChance
                        key={side.side_id}
                        sideID={side.side_id}
                        proportion={new Proportion(side.win_count, battleCount)}
                    />
                ))}
            </ul>
            <p className="hint">{describeBattles(simulation, properties.requestedCount)}</p>
            <table className="chances-table">
                <thead>
                    <tr>
                        <th>Combatant</th>
                        <th>Standing</th>
                        <th>Dies</th>
                        <th>HP left</th>
                    </tr>
                </thead>
                <tbody>
                    {simulation.combatants.map((combatant: CombatantChances) => (
                        <tr key={combatant.combatant_id}>
                            <th scope="row">{combatant.name}</th>
                            <td>{new Proportion(combatant.standing_count, battleCount).describe()}</td>
                            <td>{new Proportion(combatant.death_count, battleCount).describe()}</td>
                            <td>
                                {Math.round(combatant.average_hit_points)}/{combatant.maximum_hit_points}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </>
    );
}

interface WinChanceProperties {
    sideID: number;
    proportion: Proportion;
}

function WinChance(properties: WinChanceProperties): ReactElement {
    const proportion: Proportion = properties.proportion;

    return (
        <li title={`${proportion.count} of ${proportion.total} battles`}>
            <span className="win-chance-label">
                <span>{TableModel.sideName(properties.sideID)}</span>
                <span>
                    <strong>{proportion.describe()}</strong>{" "}
                    <span className="hint">likely {proportion.describeLikelyRange()}</span>
                </span>
            </span>
            <span className="win-chance-track">
                <span
                    className={`win-chance-bar ${TableModel.sideClassName(properties.sideID)}`}
                    style={{ width: `${proportion.percentage()}%` }}
                />
            </span>
        </li>
    );
}

function describeBattles(simulation: SimulationView, requestedCount: number): string {
    const sentences: string[] = [
        `${simulation.battle_count} battles, ${simulation.average_round_count.toFixed(1)} rounds on average.`,
    ];
    if (simulation.battle_count < requestedCount)
        sentences.push(`The time ran out before all ${requestedCount} were played.`);
    if (simulation.nobody_left_count > 0)
        sentences.push(`Nobody was left standing in ${simulation.nobody_left_count}.`);
    if (simulation.undecided_count > 0)
        sentences.push(`${simulation.undecided_count} were undecided after 50 rounds.`);
    if (simulation.interrupted_count > 0)
        sentences.push(`${simulation.interrupted_count} stopped early because of a problem.`);
    return sentences.join(" ");
}
