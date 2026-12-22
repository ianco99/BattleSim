import type { ReactElement } from "react";
import { Route, Routes } from "react-router";
import type { ApplicationConfiguration } from "./ApplicationConfiguration";
import { HomePage } from "./features/home/HomePage";

export interface ApplicationProperties {
    applicationConfiguration: ApplicationConfiguration;
}

export function Application(properties: ApplicationProperties): ReactElement {
    return (
        <Routes>
            <Route path="/" element={<HomePage apiBaseUrl={properties.applicationConfiguration.apiBaseUrl} />} />
        </Routes>
    );
}
