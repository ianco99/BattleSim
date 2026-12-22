import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";

export interface NumberInputProperties {
    label: string | null;
    value: number;
    minimum: number;
    maximum: number;
    onChange: (value: number) => void;
}

export function NumberInput(properties: NumberInputProperties): ReactElement {
    const [text, setText]: [string, Dispatch<SetStateAction<string>>] = useState<string>(String(properties.value));

    function change(event: ChangeEvent<HTMLInputElement>): void {
        setText(event.target.value);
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
            value={text}
            onChange={change}
            onBlur={(): void => setText(String(properties.value))}
        />
    );
}
