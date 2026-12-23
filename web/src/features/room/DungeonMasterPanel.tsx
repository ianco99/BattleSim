import type { ReactElement } from "react";
import { SettingCheckbox } from "../../layout/SettingCheckbox";
import type { AreaView } from "../../protocol/generated/AreaView";
import { AddCombatantsForm } from "./AddCombatantsForm";
import { ClaimList } from "./ClaimList";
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
                    {model.isInProgress() && (
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void => void connection.command("end_battle")}
                        >
                            End the battle
                        </button>
                    )}
                    {model.isEnded() && (
                        <button type="button" onClick={(): void => void connection.command("resume_battle")}>
                            Continue the battle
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
                        void connection.command({ set_field_of_view_hiding: { is_enabled: isChecked } })
                    }
                />
                <SettingCheckbox
                    label="The battle ends by itself when one side is left"
                    isChecked={model.table.is_ending_automatic}
                    onChange={(isChecked: boolean): void =>
                        void connection.command({ set_automatic_ending: { is_enabled: isChecked } })
                    }
                />
                <SettingCheckbox
                    label="Players move their own tokens outside a battle"
                    isChecked={model.table.can_players_move_freely}
                    onChange={(isChecked: boolean): void =>
                        void connection.request({ set_players_move_freely: { is_enabled: isChecked } })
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
                                    void connection.command({ end_area: { area_id: area.id } })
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
        </div>
    );
}
