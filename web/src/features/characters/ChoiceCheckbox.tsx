import type { ReactElement, ReactNode } from "react";

export interface ChoiceCheckboxProperties {
    isChosen: boolean;
    isDisabled?: boolean;
    title?: string;
    onToggle: () => void;
    children: ReactNode;
}

export function ChoiceCheckbox(properties: ChoiceCheckboxProperties): ReactElement {
    return (
        <label className="choice" title={properties.title}>
            <input
                type="checkbox"
                checked={properties.isChosen}
                disabled={properties.isDisabled ?? false}
                onChange={properties.onToggle}
            />
            <span>{properties.children}</span>
        </label>
    );
}
