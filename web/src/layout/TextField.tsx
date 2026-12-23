import type { ChangeEvent, ReactElement } from "react";

export interface TextFieldProperties {
    label: string;
    value: string;
    placeholder?: string;
    onChange: (value: string) => void;
}

export function TextField(properties: TextFieldProperties): ReactElement {
    return (
        <label className="field">
            <span>{properties.label}</span>
            <input
                type="text"
                value={properties.value}
                placeholder={properties.placeholder}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => properties.onChange(event.target.value)}
            />
        </label>
    );
}
