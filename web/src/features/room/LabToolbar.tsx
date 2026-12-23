import type { ReactElement } from "react";
import { ToggleButton } from "../../layout/ToggleButton";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";
import type { TableToolState } from "./TableToolStore";

export function LabToolbar(): ReactElement {
    const { connection, toolStore, model }: OpenRoom = useRoom();
    const { tool, isIgnoringLimits }: TableToolState = useStore(toolStore);
    const { undo_label: undoLabel, redo_label: redoLabel }: { undo_label: string | null; redo_label: string | null } =
        model.table;

    return (
        <div className="lab-toolbar" role="toolbar" aria-label="Table tools">
            <ToggleButton
                label="Select"
                hint="V. Shift-drag selects several."
                isPressed={tool.kind === "select"}
                onPress={(): void => toolStore.cancel()}
            />
            <ToggleButton
                label="Measure"
                hint="M"
                isPressed={tool.kind === "measure"}
                onPress={(): void => toolStore.measure([])}
            />
            <ToggleButton
                label="Template"
                hint="T"
                isPressed={tool.kind === "template"}
                onPress={(): void => toolStore.startTemplate()}
            />
            <ToggleButton
                label="Ping"
                hint="P, or Alt-click at any time"
                isPressed={tool.kind === "ping"}
                onPress={(): void => toolStore.use({ kind: "ping" })}
            />
            {model.isDungeonMaster && (
                <>
                    <ToggleButton
                        label="Draw"
                        hint="D"
                        isPressed={tool.kind === "draw" || tool.kind === "erase"}
                        onPress={(): void => toolStore.draw({})}
                    />
                    <span className="toolbar-gap" />
                    <button
                        type="button"
                        className="quiet small"
                        disabled={undoLabel === null}
                        title={undoLabel === null ? "Nothing to undo" : `Undo: ${undoLabel} (Ctrl+Z)`}
                        onClick={(): void => void connection.request("undo")}
                    >
                        ↶ Undo
                    </button>
                    <button
                        type="button"
                        className="quiet small"
                        disabled={redoLabel === null}
                        title={redoLabel === null ? "Nothing to redo" : `Redo: ${redoLabel} (Ctrl+Y)`}
                        onClick={(): void => void connection.request("redo")}
                    >
                        ↷ Redo
                    </button>
                    <span className="toolbar-gap" />
                    <ToggleButton
                        label={model.table.is_curtain_drawn ? "Curtain drawn" : "Curtain"}
                        hint="Players see only the party while you prepare the scene"
                        isPressed={model.table.is_curtain_drawn}
                        onPress={(): void =>
                            void connection.request({ set_curtain: { is_drawn: !model.table.is_curtain_drawn } })
                        }
                    />
                    <ToggleButton
                        label="Ignore limits"
                        hint="X. Any creature acts at any time, for free, at any range. Tokens go anywhere."
                        isPressed={isIgnoringLimits}
                        onPress={(): void => toolStore.ignoreLimits(!isIgnoringLimits)}
                    />
                </>
            )}
        </div>
    );
}
