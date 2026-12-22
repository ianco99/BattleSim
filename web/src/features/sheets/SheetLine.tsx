import type { ReactElement } from "react";

export interface SheetLineProperties {
    title: string;
    texts: string[];
}

export function SheetLine(properties: SheetLineProperties): ReactElement | null {
    if (properties.texts.length === 0)
        return null;

    return (
        <p className="sheet-line">
            <strong>{properties.title}</strong> {properties.texts.join(", ")}
        </p>
    );
}
