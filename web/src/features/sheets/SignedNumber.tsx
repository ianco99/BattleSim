import type { ReactElement } from "react";

export interface SignedNumberProperties {
    value: number;
}

export function SignedNumber(properties: SignedNumberProperties): ReactElement {
    return <>{properties.value < 0 ? `−${Math.abs(properties.value)}` : `+${properties.value}`}</>;
}
