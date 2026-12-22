import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { NumberInput } from "../../layout/NumberInput";
import type { MapPlacement } from "../../protocol/generated/MapPlacement";
import { useRoom, type OpenRoom } from "../room/RoomContext";
import type { CalibrationBox } from "./BattlefieldView";
import { MapCalibration } from "./MapCalibration";

export interface CalibrationPromptProperties {
    box: CalibrationBox;
    placement: MapPlacement;
    onFinished: () => void;
}

export function CalibrationPrompt(properties: CalibrationPromptProperties): ReactElement {
    const { connection }: OpenRoom = useRoom();
    const [squareCount, setSquareCount]: [number, Dispatch<SetStateAction<number>>] = useState<number>(1);

    async function apply(): Promise<void> {
        const mapPlacement: MapPlacement = new MapCalibration(properties.placement).fitBox(
            properties.box.firstCorner,
            properties.box.secondCorner,
            squareCount,
        );
        if (await connection.request({ place_map: { map_placement: mapPlacement } }))
            properties.onFinished();
    }

    return (
        <form
            className="card calibration-prompt"
            onSubmit={(event: React.FormEvent): void => {
                event.preventDefault();
                void apply();
            }}
        >
            <label className="field">
                <span>How many map squares wide is the box?</span>
                <NumberInput label={null} value={squareCount} minimum={1} maximum={100} onChange={setSquareCount} />
            </label>
            <div className="button-row">
                <button type="submit">Fit map to grid</button>
                <button type="button" className="quiet" onClick={properties.onFinished}>
                    Cancel
                </button>
            </div>
        </form>
    );
}
