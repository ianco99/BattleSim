import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { NumberInput } from "../../layout/NumberInput";
import type { BattlefieldSettings } from "../../protocol/generated/BattlefieldSettings";
import { useRoom, type OpenRoom } from "./RoomContext";

const feetPerSquare: number = 5;

export function BattlefieldForm(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const battlefield: BattlefieldSettings = model.table.battlefield;
    const [isGrid, setIsGrid]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>("grid" in battlefield);
    const [width, setWidth]: [number, Dispatch<SetStateAction<number>>] = useState<number>(
        "grid" in battlefield ? battlefield.grid.columns : battlefield.sketch.width_in_feet,
    );
    const [height, setHeight]: [number, Dispatch<SetStateAction<number>>] = useState<number>(
        "grid" in battlefield ? battlefield.grid.rows : battlefield.sketch.height_in_feet,
    );

    function changeMode(isGridChosen: boolean): void {
        if (isGridChosen === isGrid)
            return;
        setIsGrid(isGridChosen);
        setWidth(isGridChosen ? Math.max(4, Math.round(width / feetPerSquare)) : width * feetPerSquare);
        setHeight(isGridChosen ? Math.max(4, Math.round(height / feetPerSquare)) : height * feetPerSquare);
    }

    function apply(event: React.FormEvent): void {
        event.preventDefault();
        const nextBattlefield: BattlefieldSettings = isGrid
            ? { grid: { columns: width, rows: height } }
            : { sketch: { width_in_feet: width, height_in_feet: height } };
        void connection.request({ set_battlefield: { battlefield: nextBattlefield } });
    }

    const unit: string = isGrid ? "squares" : "ft";

    return (
        <form className="battlefield-form" onSubmit={apply}>
            <div className="button-row" role="radiogroup" aria-label="Battlefield mode">
                <label className="setting">
                    <input type="radio" checked={isGrid} onChange={(): void => changeMode(true)} />
                    Square grid
                </label>
                <label className="setting">
                    <input type="radio" checked={!isGrid} onChange={(): void => changeMode(false)} />
                    Free sketch
                </label>
            </div>
            <div className="tool-line">
                <label className="field">
                    <span>Width ({unit})</span>
                    <NumberInput
                        key={unit}
                        label={null}
                        value={width}
                        minimum={isGrid ? 4 : 20}
                        maximum={isGrid ? 120 : 600}
                        onChange={setWidth}
                    />
                </label>
                <label className="field">
                    <span>Height ({unit})</span>
                    <NumberInput
                        key={unit}
                        label={null}
                        value={height}
                        minimum={isGrid ? 4 : 20}
                        maximum={isGrid ? 120 : 600}
                        onChange={setHeight}
                    />
                </label>
                <button type="submit" className="quiet small">
                    Change
                </button>
            </div>
        </form>
    );
}
