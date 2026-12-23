import type { ChangeEvent, ReactElement } from "react";
import type { CombatantController } from "../../protocol/generated/CombatantController";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { DungeonMasterCommand } from "../../protocol/generated/DungeonMasterCommand";
import type { MemberView } from "../../protocol/generated/MemberView";
import { useRoom, type OpenRoom } from "./RoomContext";

export interface PresenceToolsProperties {
    combatants: readonly CombatantView[];
}

export function PresenceTools(properties: PresenceToolsProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const combatants: readonly CombatantView[] = properties.combatants;
    const areAllConcealed: boolean = combatants.every((combatant: CombatantView) => combatant.is_concealed);

    function commandEach(createCommand: (combatantID: number) => DungeonMasterCommand): void {
        const commands: DungeonMasterCommand[] = [];
        for (const combatant of combatants)
            commands.push(createCommand(combatant.id));
        void connection.commandTogether(commands);
    }

    async function setConcealed(isConcealed: boolean): Promise<void> {
        for (const combatant of combatants) {
            if (combatant.is_concealed !== isConcealed)
                await connection.request({
                    set_concealed: { combatant_id: combatant.id, is_concealed: isConcealed },
                });
        }
    }

    async function duplicate(): Promise<void> {
        for (const combatant of combatants)
            await connection.request({ duplicate_combatant: { combatant_id: combatant.id, count: 1 } });
    }

    async function changeController(event: ChangeEvent<HTMLSelectElement>): Promise<void> {
        const choice: string = event.target.value;
        const controller: CombatantController =
            choice === "dungeon_master" || choice === "automatic"
                ? choice
                : { player: { user_id: Number(choice) } };
        for (const combatant of combatants)
            await connection.request({ set_controller: { combatant_id: combatant.id, controller } });
    }

    function sharedControllerChoice(): string {
        const choices: Set<string> = new Set<string>();
        for (const combatant of combatants)
            choices.add(
                typeof combatant.controller === "object"
                    ? String(combatant.controller.player.user_id)
                    : combatant.controller,
            );
        const [firstChoice]: string[] = [...choices];
        return choices.size === 1 && firstChoice !== undefined ? firstChoice : "";
    }

    return (
        <>
            <label className="field">
                <span>Controlled by</span>
                <select
                    value={sharedControllerChoice()}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void => void changeController(event)}
                >
                    {sharedControllerChoice() === "" && <option value="">different people</option>}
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
            <div className="button-row">
                <button
                    type="button"
                    className="small"
                    title="Full hit points, spell slots and abilities; ends every condition and effect"
                    onClick={(): void =>
                        commandEach((combatantID: number) => ({ restore_combatant: { combatant_id: combatantID } }))
                    }
                >
                    Restore everything
                </button>
                <button
                    type="button"
                    className="quiet small"
                    onClick={(): void => void setConcealed(!areAllConcealed)}
                >
                    {areAllConcealed ? "Show to players" : "Hide from players"}
                </button>
                <button type="button" className="quiet small" onClick={(): void => void duplicate()}>
                    Duplicate
                </button>
                <button
                    type="button"
                    className="quiet small"
                    title="Takes it off the battlefield. Bring it back from the Scenes tab."
                    onClick={(): void =>
                        commandEach((combatantID: number) => ({ send_away: { combatant_id: combatantID } }))
                    }
                >
                    Send away
                </button>
                <button
                    type="button"
                    className="danger small"
                    onClick={(): void =>
                        commandEach((combatantID: number) => ({ remove_combatant: { combatant_id: combatantID } }))
                    }
                >
                    Remove
                </button>
            </div>
        </>
    );
}
