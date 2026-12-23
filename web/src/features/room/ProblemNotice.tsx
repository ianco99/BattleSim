import type { ReactElement } from "react";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";
import type { RefusedIntent } from "./TableToolStore";

export function ProblemNotice(): ReactElement | null {
    const { connection, toolStore, model }: OpenRoom = useRoom();
    const problem: string | null = useStore(connection).problem;
    const refusedIntent: RefusedIntent | null = useStore(toolStore).refusedIntent;
    if (problem === null)
        return null;

    const canInsist: boolean = model.isDungeonMaster && refusedIntent?.problem === problem;

    return (
        <div className="error-message problem-notice" role="alert">
            <span>{problem}</span>
            {canInsist && refusedIntent !== null && (
                <button
                    type="button"
                    className="small"
                    onClick={(): void => void toolStore.submitAnyway(refusedIntent)}
                >
                    Do it anyway
                </button>
            )}
            <button type="button" className="quiet small" onClick={(): void => connection.dismissProblem()}>
                Dismiss
            </button>
        </div>
    );
}
