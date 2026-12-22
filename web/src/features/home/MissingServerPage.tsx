import type { ReactElement } from "react";
import { Notice } from "../../layout/Notice";

export function MissingServerPage(): ReactElement {
    return (
        <Notice
            title="BattleSim"
            message="This page was built without a server address. Set VITE_API_URL and build it again."
        />
    );
}
