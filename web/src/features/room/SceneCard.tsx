import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { EditableValue } from "../../layout/EditableValue";
import { SettingCheckbox } from "../../layout/SettingCheckbox";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { SceneView } from "../../protocol/generated/SceneView";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";

export interface SceneCardProperties {
    scene: SceneView;
}

export function SceneCard(properties: SceneCardProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const scene: SceneView = properties.scene;
    const [isLeaving, setIsLeaving]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);

    return (
        <li className={scene.is_current ? "scene-card is-current" : "scene-card"}>
            <div className="combatant-title">
                <EditableValue
                    label="Name of the scene"
                    value={scene.name}
                    className="is-wide"
                    onCommit={(name: string): void =>
                        void connection.request({ rename_scene: { scene_id: scene.scene_id, name } })
                    }
                />
                {scene.is_current ? (
                    <span className="badge">here now</span>
                ) : (
                    <button
                        type="button"
                        className="small"
                        aria-expanded={isLeaving}
                        onClick={(): void => setIsLeaving(!isLeaving)}
                    >
                        Go there…
                    </button>
                )}
            </div>
            {scene.waiting_combatant_count > 0 && (
                <span className="hint">
                    {scene.waiting_combatant_count === 1
                        ? "1 creature waits there"
                        : `${scene.waiting_combatant_count} creatures wait there`}
                </span>
            )}
            {isLeaving && !scene.is_current && (
                <JourneyForm scene={scene} onFinished={(): void => setIsLeaving(false)} />
            )}
            {!scene.is_current && !isLeaving && model.table.scenes.length > 1 && (
                <button
                    type="button"
                    className="danger small"
                    onClick={(): void => void connection.request({ remove_scene: { scene_id: scene.scene_id } })}
                >
                    Remove
                </button>
            )}
        </li>
    );
}

interface JourneyFormProperties {
    scene: SceneView;
    onFinished: () => void;
}

function JourneyForm(properties: JourneyFormProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const [companionIDs, setCompanionIDs]: [readonly number[], Dispatch<SetStateAction<readonly number[]>>] = useState<
        readonly number[]
    >(() => model.combatantIDsOfSide(TableModel.partySideID));
    const [isCurtainDrawn, setIsCurtainDrawn]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(
        model.table.is_curtain_drawn,
    );

    function setComing(combatantID: number, isComing: boolean): void {
        setCompanionIDs(
            isComing
                ? [...companionIDs, combatantID]
                : companionIDs.filter((companionID: number) => companionID !== combatantID),
        );
    }

    async function go(event: React.FormEvent): Promise<void> {
        event.preventDefault();
        const isAccepted: boolean = await connection.request({
            switch_scene: {
                scene_id: properties.scene.scene_id,
                companion_ids: [...companionIDs],
                is_curtain_drawn: isCurtainDrawn,
            },
        });
        if (isAccepted)
            properties.onFinished();
    }

    return (
        <form className="journey" onSubmit={(event: React.FormEvent): void => void go(event)}>
            {model.table.combatants.length > 0 && <span className="hint">Who comes along?</span>}
            {model.table.combatants.map((combatant: CombatantView) => (
                <SettingCheckbox
                    key={combatant.id}
                    label={combatant.name}
                    isChecked={companionIDs.includes(combatant.id)}
                    onChange={(isChecked: boolean): void => setComing(combatant.id, isChecked)}
                />
            ))}
            <SettingCheckbox
                label="Draw the curtain so I can prepare it first"
                isChecked={isCurtainDrawn}
                onChange={setIsCurtainDrawn}
            />
            <button type="submit" className="small">
                Go to {properties.scene.name}
            </button>
        </form>
    );
}
