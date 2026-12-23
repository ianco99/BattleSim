import type { ReactElement } from "react";
import type { AreaView } from "../../protocol/generated/AreaView";
import { DrawingToolbar } from "../battlefield/DrawingToolbar";
import { AddCombatantsForm } from "./AddCombatantsForm";
import { BattlefieldForm } from "./BattlefieldForm";
import { ClaimList } from "./ClaimList";
import { MapForm } from "./MapForm";
import { MemberPanel } from "./MemberPanel";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SimulationPanel } from "./SimulationPanel";
import { TurnOrderEditor } from "./TurnOrderEditor";

export function DungeonMasterPanel(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const isSetup: boolean = model.table.phase === "setup";

    return (
        <div className="panel-sections">
            <ClaimList />
            <section>
                <h3>Battle</h3>
                <div className="button-row">
                    {isSetup && (
                        <button type="button" onClick={(): void => void connection.request("start_battle")}>
                            Start the battle
                        </button>
                    )}
                    <button
                        type="button"
                        className="quiet small"
                        disabled={model.table.step_number === 0}
                        onClick={(): void => void connection.request({ rewind_steps: { step_count: 1 } })}
                    >
                        Undo last step
                    </button>
                    {model.isInProgress() && (
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                void connection.request({ command_battle: { command: "end_battle" } })
                            }
                        >
                            End the battle
                        </button>
                    )}
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void connection.request({ restart_battle: { are_combatants_kept: true } })
                        }
                    >
                        New battle, same combatants
                    </button>
                    <button
                        type="button"
                        className="danger small"
                        onClick={(): void =>
                            void connection.request({ restart_battle: { are_combatants_kept: false } })
                        }
                    >
                        New empty battle
                    </button>
                </div>
                <SettingCheckbox
                    label="Pause automatic combatants"
                    isChecked={model.table.is_automatic_play_paused}
                    onChange={(isChecked: boolean): void =>
                        void connection.request({ set_automatic_play_paused: { is_paused: isChecked } })
                    }
                />
                <SettingCheckbox
                    label="Players see the hit points of every enemy"
                    isChecked={model.table.are_hit_points_visible}
                    onChange={(isChecked: boolean): void =>
                        void connection.request({ set_hit_points_visible: { is_visible: isChecked } })
                    }
                />
                <SettingCheckbox
                    label="Creatures in plain view cannot hide"
                    isChecked={model.table.is_field_of_view_hiding_enabled}
                    onChange={(isChecked: boolean): void =>
                        void connection.request({
                            command_battle: { command: { set_field_of_view_hiding: { is_enabled: isChecked } } },
                        })
                    }
                />
            </section>
            {model.table.areas.length > 0 && (
                <section>
                    <h3>Lasting areas</h3>
                    <div className="button-row">
                        {model.table.areas.map((area: AreaView) => (
                            <button
                                key={area.id}
                                type="button"
                                className="quiet small"
                                onClick={(): void =>
                                    void connection.request({
                                        command_battle: { command: { end_area: { area_id: area.id } } },
                                    })
                                }
                            >
                                End {area.name}
                            </button>
                        ))}
                    </div>
                </section>
            )}
            <section>
                <h3>Add combatants</h3>
                <AddCombatantsForm />
            </section>
            {model.table.turn_order.length > 1 && (
                <details>
                    <summary>Turn order</summary>
                    <TurnOrderEditor />
                </details>
            )}
            {model.table.combatants.length > 1 && !model.isEnded() && (
                <details>
                    <summary>Simulate the odds</summary>
                    <SimulationPanel />
                </details>
            )}
            <details open={true}>
                <summary>Players</summary>
                <MemberPanel />
            </details>
            <details>
                <summary>Battlefield and map</summary>
                <BattlefieldForm key={JSON.stringify(model.table.battlefield)} />
                <MapForm />
            </details>
            <details open={!("grid" in model.table.battlefield)}>
                <summary>Draw on the battlefield</summary>
                <DrawingToolbar />
            </details>
        </div>
    );
}

interface SettingCheckboxProperties {
    label: string;
    isChecked: boolean;
    onChange: (isChecked: boolean) => void;
}

function SettingCheckbox(properties: SettingCheckboxProperties): ReactElement {
    return (
        <label className="setting">
            <input
                type="checkbox"
                checked={properties.isChecked}
                onChange={(event: React.ChangeEvent<HTMLInputElement>): void =>
                    properties.onChange(event.target.checked)
                }
            />
            {properties.label}
        </label>
    );
}
