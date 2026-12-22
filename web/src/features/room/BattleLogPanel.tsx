import { useEffect, useRef, type ReactElement, type RefObject } from "react";
import type { LogLine } from "../../protocol/generated/LogLine";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";

const newestLineCount: number = 400;
const nearBottomInPixels: number = 80;

export function BattleLogPanel(): ReactElement {
    const { connection }: OpenRoom = useRoom();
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

    return (
        <ol className="battle-log" ref={listReference} onScroll={rememberPosition} aria-label="Combat log">
            {lines.length === 0 && <li className="hint">What happens in the battle is written here.</li>}
            {lines.slice(-newestLineCount).map((line: LogLine) => (
                <li key={line.sequence} className={`log-${line.kind}`}>
                    {line.text}
                </li>
            ))}
        </ol>
    );
}
