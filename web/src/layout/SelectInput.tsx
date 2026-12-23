import type { ChangeEvent, ReactElement } from "react";

export interface SelectInputProperties<TValue extends string> {
    label: string | null;
    value: TValue;
    options: readonly TValue[];
    onChange: (value: TValue) => void;
}

export function SelectInput<TValue extends string>(properties: SelectInputProperties<TValue>): ReactElement {
    function change(event: ChangeEvent<HTMLSelectElement>): void {
        const chosenOption: TValue | undefined = properties.options.find(
            (option: TValue) => option === event.target.value,
        );
        if (chosenOption !== undefined)
            properties.onChange(chosenOption);
    }

    return (
        <select
            aria-label={properties.label ?? undefined}
            title={properties.label ?? undefined}
            value={properties.value}
            onChange={change}
        >
            {properties.options.map((option: TValue) => (
                <option key={option} value={option}>
                    {option.replaceAll("_", " ")}
                </option>
            ))}
        </select>
    );
}
