import type { ChangeEvent, ReactElement } from "react";

export interface SettingCheckboxProperties {
    label: string;
    isChecked: boolean;
    onChange: (isChecked: boolean) => void;
}

export function SettingCheckbox(properties: SettingCheckboxProperties): ReactElement {
    return (
        <label className="setting">
            <input
                type="checkbox"
                checked={properties.isChecked}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => properties.onChange(event.target.checked)}
            />
            {properties.label}
        </label>
    );
}
