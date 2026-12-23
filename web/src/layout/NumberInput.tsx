import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";

export interface NumberInputProperties {
    label: string | null;
    value: number;
    minimum: number;
    maximum: number;
    onChange: (value: number) => void;
}

export function NumberInput(properties: NumberInputProperties): ReactElement {
    const [writtenText, setWrittenText]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);

    function change(event: ChangeEvent<HTMLInputElement>): void {
        setWrittenText(event.target.value);
        const value: number = event.target.valueAsNumber;
        const isUsable: boolean =
            Number.isInteger(value) && value >= properties.minimum && value <= properties.maximum;
        if (isUsable)
            properties.onChange(value);
    }

    return (
        <input
            type="number"
            required={true}
            min={properties.minimum}
            max={properties.maximum}
            aria-label={properties.label ?? undefined}
            value={writtenText ?? String(properties.value)}
            onChange={change}
            onBlur={(): void => setWrittenText(null)}
        />
    );
}
