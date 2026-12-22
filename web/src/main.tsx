import { StrictMode } from "react";
import { createRoot, type Root } from "react-dom/client";
import { HashRouter } from "react-router";
import { Application } from "./Application";
import { ApplicationConfiguration } from "./ApplicationConfiguration";

const applicationConfiguration: ApplicationConfiguration = ApplicationConfiguration.fromEnvironment();

const rootElement: HTMLElement | null = document.getElementById("root");
if (rootElement === null)
    throw new Error("index.html has no element with id root");

const root: Root = createRoot(rootElement);
root.render(
    <StrictMode>
        <HashRouter>
            <Application applicationConfiguration={applicationConfiguration} />
        </HashRouter>
    </StrictMode>,
);
