import type { ReactElement } from "react";

export interface ToggleButtonProperties {
    label: string;
    hint?: string;
    isPressed: boolean;
    onPress: () => void;
}

export function ToggleButton(properties: ToggleButtonProperties): ReactElement {
    return (
        <button
            type="button"
            className={properties.isPressed ? "small" : "quiet small"}
            aria-pressed={properties.isPressed}
            title={properties.hint}
            onClick={properties.onPress}
        >
            {properties.label}
        </button>
    );
}
