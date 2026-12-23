import type { ChangeEvent, ReactElement } from "react";

export interface SelectFieldProperties<TValue extends string> {
    label: string;
    value: TValue;
    options: readonly TValue[];
    onChange: (value: TValue) => void;
}

export function SelectField<TValue extends string>(properties: SelectFieldProperties<TValue>): ReactElement {
    function change(event: ChangeEvent<HTMLSelectElement>): void {
        const chosenOption: TValue | undefined = properties.options.find(
            (option: TValue) => option === event.target.value,
        );
        if (chosenOption !== undefined)
            properties.onChange(chosenOption);
    }

    return (
        <label className="field">
            <span>{properties.label}</span>
            <select value={properties.value} onChange={change}>
                {properties.options.map((option: TValue) => (
                    <option key={option} value={option}>
                        {option.replaceAll("_", " ")}
                    </option>
                ))}
            </select>
        </label>
    );
}
