import type { ReactElement } from "react";
import { useStore } from "../../services/useStore";
import { AimPlanner } from "../battlefield/AimPlanner";
import { useRoom, type OpenRoom } from "./RoomContext";
import type { TableToolState } from "./TableToolStore";

export function ToolStatus(): ReactElement {
    const { toolStore, model }: OpenRoom = useRoom();
    const { tool, preview }: TableToolState = useStore(toolStore);
    if (tool.kind !== "move" && tool.kind !== "aim")
        return (
            <div className="tool-status" role="status">
                <span className="hint">Pick what to do, or drag the token to move it.</span>
            </div>
        );

    const targetNames: string[] = (preview?.target_ids ?? []).map((targetID: number) => model.nameOf(targetID));
    const problem: string | null = preview?.problem ?? null;

    return (
        <div className="tool-status" role="status">
            <span>{AimPlanner.describe(tool)}</span>
            {problem !== null && <span className="is-problem">{problem}</span>}
            {problem === null && targetNames.length > 0 && <span>Affects {targetNames.join(", ")}</span>}
            {tool.kind === "aim" && tool.chosenTargetIDs.length > 0 && (
                <button type="button" className="small" onClick={(): void => void toolStore.confirmTargets(tool)}>
                    Use on {tool.chosenTargetIDs.map((targetID: number) => model.nameOf(targetID)).join(", ")}
                </button>
            )}
            <button type="button" className="quiet small" onClick={(): void => toolStore.cancel()}>
                Cancel
            </button>
        </div>
    );
}
