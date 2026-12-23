import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { SettingCheckbox } from "../../layout/SettingCheckbox";
import type { SceneView } from "../../protocol/generated/SceneView";
import { AwayList } from "./AwayList";
import { BattlefieldForm } from "./BattlefieldForm";
import { MapForm } from "./MapForm";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SceneCard } from "./SceneCard";

const longestNameLength: number = 60;

export function ScenePanel(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const [newName, setNewName]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");

    async function addScene(event: React.FormEvent): Promise<void> {
        event.preventDefault();
        const isAccepted: boolean = await connection.request({
            add_scene: { name: newName.trim(), battlefield: model.table.battlefield },
        });
        if (isAccepted)
            setNewName("");
    }

    return (
        <div className="panel-sections">
            <section>
                <h3>Scenes</h3>
                <p className="hint">
                    Each scene keeps its own map, drawing and creatures. Those who stay behind wait there until you
                    return.
                </p>
                <ul className="scene-list">
                    {model.table.scenes.map((scene: SceneView) => (
                        <SceneCard key={scene.scene_id} scene={scene} />
                    ))}
                </ul>
                <form className="tool-line" onSubmit={(event: React.FormEvent): void => void addScene(event)}>
                    <input
                        required={true}
                        maxLength={longestNameLength}
                        placeholder="New scene (the crypt)"
                        aria-label="Name of the new scene"
                        value={newName}
                        onChange={(event: ChangeEvent<HTMLInputElement>): void => setNewName(event.target.value)}
                    />
                    <button type="submit" className="quiet small">
                        Add
                    </button>
                </form>
                <SettingCheckbox
                    label="Curtain: players see only the party"
                    isChecked={model.table.is_curtain_drawn}
                    onChange={(isChecked: boolean): void =>
                        void connection.request({ set_curtain: { is_drawn: isChecked } })
                    }
                />
            </section>
            {model.table.away_combatants.length > 0 && <AwayList />}
            <section>
                <h3>This scene's battlefield</h3>
                <BattlefieldForm key={JSON.stringify(model.table.battlefield)} />
                <MapForm />
            </section>
        </div>
    );
}
