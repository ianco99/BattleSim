import type { ReactElement } from "react";
import { EditableValue } from "../../layout/EditableValue";
import { WrittenNumber } from "./WrittenNumber";

export interface PipRowProperties {
    label: string;
    count: number;
    maximum: number;
    onChange: ((count: number) => void) | null;
}

const mostPips: number = 10;

export function PipRow(properties: PipRowProperties): ReactElement {
    const { label, count, maximum, onChange }: PipRowProperties = properties;
    const pipCount: number = Math.max(count, maximum);

    function commit(text: string): void {
        const writtenNumber: WrittenNumber | null = WrittenNumber.read(text);
        if (writtenNumber !== null)
            onChange?.(writtenNumber.appliedTo(count));
    }

    if (onChange === null || pipCount > mostPips)
        return (
            <div className="pip-row">
                <span>{label}</span>
                {onChange === null ? (
                    <span>
                        {count} of {maximum}
                    </span>
                ) : (
                    <span>
                        <EditableValue label={`${label} left`} value={String(count)} onCommit={commit} /> of {maximum}
                    </span>
                )}
            </div>
        );

    return (
        <div className="pip-row">
            <span>{label}</span>
            <span className="pips">
                {Array.from({ length: pipCount }, (_: unknown, pipIndex: number) => {
                    const isAvailable: boolean = pipIndex < count;
                    return (
                        <button
                            key={pipIndex}
                            type="button"
                            className={isAvailable ? "pip is-available" : "pip"}
                            aria-pressed={isAvailable}
                            aria-label={`${label}: ${isAvailable ? pipIndex : pipIndex + 1} left`}
                            title={isAvailable ? "Spend" : "Restore"}
                            onClick={(): void => onChange(isAvailable ? pipIndex : pipIndex + 1)}
                        />
                    );
                })}
            </span>
        </div>
    );
}
