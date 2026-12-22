import type { ReactElement } from "react";

export interface ErrorMessageProperties {
    message: string | null;
}

export function ErrorMessage(properties: ErrorMessageProperties): ReactElement | null {
    if (properties.message === null)
        return null;

    return (
        <p className="error-message" role="alert">
            {properties.message}
        </p>
    );
}
