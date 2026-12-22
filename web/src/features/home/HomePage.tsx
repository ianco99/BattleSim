import type { ReactElement } from "react";

export interface HomePageProperties {
    apiBaseUrl: string | null;
}

export function HomePage(properties: HomePageProperties): ReactElement {
    const serverDescription: string = properties.apiBaseUrl ?? "not configured";

    return (
        <main>
            <h1>BattleSim</h1>
            <p>Server: {serverDescription}</p>
        </main>
    );
}
