import type { FocusEvent, KeyboardEvent, ReactElement } from "react";

export interface EditableValueProperties {
    label: string;
    value: string;
    className?: string;
    onCommit: (text: string) => void;
}

export function EditableValue(properties: EditableValueProperties): ReactElement {
    function commit(event: FocusEvent<HTMLInputElement>): void {
        const text: string = event.target.value.trim();
        event.target.value = properties.value;
        if (text !== "" && text !== properties.value)
            properties.onCommit(text);
    }

    function handleKey(event: KeyboardEvent<HTMLInputElement>): void {
        if (event.key === "Escape")
            event.currentTarget.value = properties.value;
        if (event.key === "Escape" || event.key === "Enter")
            event.currentTarget.blur();
    }

    return (
        <input
            key={properties.value}
            type="text"
            className={`editable-value ${properties.className ?? ""}`}
            aria-label={properties.label}
            title={properties.label}
            defaultValue={properties.value}
            onFocus={(event: FocusEvent<HTMLInputElement>): void => event.target.select()}
            onBlur={commit}
            onKeyDown={handleKey}
        />
    );
}
