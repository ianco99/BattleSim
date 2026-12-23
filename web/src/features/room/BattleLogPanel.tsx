import { useEffect, useRef, type ReactElement, type RefObject } from "react";
import type { LogLine } from "../../protocol/generated/LogLine";
import { useStore } from "../../services/useStore";
import { DiceRoller } from "./DiceRoller";
import { useRoom, type OpenRoom } from "./RoomContext";

const newestLineCount: number = 400;
const nearBottomInPixels: number = 80;

export function BattleLogPanel(): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const lines: readonly LogLine[] = useStore(connection).content?.logLines ?? [];
    const listReference: RefObject<HTMLOListElement | null> = useRef<HTMLOListElement | null>(null);
    const isFollowingReference: RefObject<boolean> = useRef<boolean>(true);

    useEffect((): void => {
        const list: HTMLOListElement | null = listReference.current;
        if (list !== null && isFollowingReference.current)
            list.scrollTop = list.scrollHeight;
    }, [lines]);

    function rememberPosition(): void {
        const list: HTMLOListElement | null = listReference.current;
        if (list !== null)
            isFollowingReference.current =
                list.scrollHeight - list.scrollTop - list.clientHeight < nearBottomInPixels;
    }

    const newestLines: readonly LogLine[] = lines.slice(-newestLineCount);

    function canGoBackTo(line: LogLine, lineIndex: number): boolean {
        const nextLine: LogLine | undefined = newestLines[lineIndex + 1];
        const isLastOfItsStep: boolean = nextLine !== undefined && nextLine.step_number !== line.step_number;
        return model.isDungeonMaster && isLastOfItsStep;
    }

    return (
        <div className="log-panel">
            <ol className="battle-log" ref={listReference} onScroll={rememberPosition} aria-label="Combat log">
                {lines.length === 0 && <li className="hint">What happens in the battle is written here.</li>}
                {newestLines.map((line: LogLine, lineIndex: number) => (
                    <li key={line.sequence} className={`log-${line.kind}`}>
                        {line.text}
                        {canGoBackTo(line, lineIndex) && (
                            <button
                                type="button"
                                className="go-back"
                                title="Undo everything after this"
                                aria-label={`Undo everything after: ${line.text}`}
                                onClick={(): void =>
                                    void connection.request({ go_back_to_step: { step_number: line.step_number } })
                                }
                            >
                                ↶
                            </button>
                        )}
                    </li>
                ))}
            </ol>
            {(model.isDungeonMaster || model.isPlayer) && <DiceRoller />}
        </div>
    );
}
