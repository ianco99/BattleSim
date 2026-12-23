import type { ReactElement } from "react";
import { SelectInput } from "./SelectInput";

export interface SelectFieldProperties<TValue extends string> {
    label: string;
    value: TValue;
    options: readonly TValue[];
    onChange: (value: TValue) => void;
}

export function SelectField<TValue extends string>(properties: SelectFieldProperties<TValue>): ReactElement {
    return (
        <label className="field">
            <span>{properties.label}</span>
            <SelectInput
                label={null}
                value={properties.value}
                options={properties.options}
                onChange={properties.onChange}
            />
        </label>
    );
}
