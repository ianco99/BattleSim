import type { ReactElement } from "react";
import { NumberInput } from "./NumberInput";

export interface NumberFieldProperties {
    label: string;
    value: number;
    minimum: number;
    maximum: number;
    onChange: (value: number) => void;
}

export function NumberField(properties: NumberFieldProperties): ReactElement {
    return (
        <label className="field">
            <span>{properties.label}</span>
            <NumberInput
                label={null}
                value={properties.value}
                minimum={properties.minimum}
                maximum={properties.maximum}
                onChange={properties.onChange}
            />
        </label>
    );
}
