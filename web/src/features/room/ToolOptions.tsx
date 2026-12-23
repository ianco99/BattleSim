import type { ReactElement } from "react";
import { useStore } from "../../services/useStore";
import { DrawingToolbar } from "../battlefield/DrawingToolbar";
import { useRoom, type OpenRoom } from "./RoomContext";
import type { TableToolState } from "./TableToolStore";
import { TemplateOptions } from "./TemplateOptions";

export function ToolOptions(): ReactElement | null {
    const { toolStore }: OpenRoom = useRoom();
    const { tool }: TableToolState = useStore(toolStore);

    switch (tool.kind) {
        case "draw":
        case "erase":
            return (
                <div className="tool-options">
                    <DrawingToolbar />
                </div>
            );
        case "template":
            return (
                <div className="tool-options">
                    <TemplateOptions tool={tool} />
                </div>
            );
        case "measure":
            return (
                <p className="tool-options hint">
                    Drag from one place to another, or click both. Shift-click adds a corner. Everyone sees the result
                    for a moment.
                </p>
            );
        case "ping":
            return <p className="tool-options hint">Click where everyone should look.</p>;
        case "select":
        case "move":
        case "aim":
        case "calibrate":
            return null;
    }
}
