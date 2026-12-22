import type { ReactElement } from "react";
import type { StrokeKind } from "../../protocol/generated/StrokeKind";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "../room/RoomContext";
import type { TableTool } from "../room/TableTool";

const labelByStrokeKind: Record<StrokeKind, string> = {
    freehand: "Pen",
    line: "Line",
    rectangle: "Box",
    ellipse: "Circle",
};
const strokeKinds: readonly StrokeKind[] = ["freehand", "line", "rectangle", "ellipse"];
const colors: readonly string[] = ["#ebe8e1", "#8c6b4a", "#6f7787", "#74bd8c", "#4f86c6", "#e0705c", "#dba84a"];
const widthsInFeet: readonly number[] = [0.3, 0.6, 1.5, 5];

export function DrawingToolbar(): ReactElement {
    const { connection, toolStore }: OpenRoom = useRoom();
    const tool: TableTool = useStore(toolStore).tool;

    return (
        <div className="drawing-toolbar">
            <div className="button-row" role="group" aria-label="Drawing tools">
                <ToolButton
                    label="Pointer"
                    isPressed={tool.kind !== "draw" && tool.kind !== "erase"}
                    onPress={(): void => toolStore.cancel()}
                />
                {strokeKinds.map((strokeKind: StrokeKind) => (
                    <ToolButton
                        key={strokeKind}
                        label={labelByStrokeKind[strokeKind]}
                        isPressed={tool.kind === "draw" && tool.strokeKind === strokeKind}
                        onPress={(): void => toolStore.draw({ strokeKind })}
                    />
                ))}
                <ToolButton
                    label="Eraser"
                    isPressed={tool.kind === "erase"}
                    onPress={(): void => toolStore.use({ kind: "erase" })}
                />
                <button
                    type="button"
                    className="danger small"
                    onClick={(): void => void connection.request("clear_strokes")}
                >
                    Clear drawing
                </button>
            </div>
            {tool.kind === "draw" && (
                <div className="button-row">
                    {colors.map((color: string) => (
                        <button
                            key={color}
                            type="button"
                            className="swatch"
                            style={{ background: color }}
                            aria-label={`Color ${color}`}
                            aria-pressed={tool.color === color}
                            onClick={(): void => toolStore.draw({ color })}
                        />
                    ))}
                    <label className="inline-field">
                        Width
                        <select
                            value={tool.widthInFeet}
                            onChange={(event: React.ChangeEvent<HTMLSelectElement>): void =>
                                toolStore.draw({ widthInFeet: Number(event.target.value) })
                            }
                        >
                            {widthsInFeet.map((widthInFeet: number) => (
                                <option key={widthInFeet} value={widthInFeet}>
                                    {widthInFeet} ft
                                </option>
                            ))}
                        </select>
                    </label>
                    <label className="inline-field">
                        <input
                            type="checkbox"
                            checked={tool.isFilled}
                            onChange={(event: React.ChangeEvent<HTMLInputElement>): void =>
                                toolStore.draw({ isFilled: event.target.checked })
                            }
                        />
                        Filled
                    </label>
                </div>
            )}
        </div>
    );
}

interface ToolButtonProperties {
    label: string;
    isPressed: boolean;
    onPress: () => void;
}

function ToolButton(properties: ToolButtonProperties): ReactElement {
    return (
        <button
            type="button"
            className={properties.isPressed ? "small" : "quiet small"}
            aria-pressed={properties.isPressed}
            onClick={properties.onPress}
        >
            {properties.label}
        </button>
    );
}
