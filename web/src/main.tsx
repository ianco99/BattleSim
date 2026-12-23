import { StrictMode, type ReactElement } from "react";
import { createRoot, type Root } from "react-dom/client";
import { HashRouter } from "react-router";
import { Application } from "./Application";
import { ApplicationConfiguration } from "./ApplicationConfiguration";
import { MissingServerPage } from "./features/home/MissingServerPage";
import { PageErrorBoundary } from "./layout/PageErrorBoundary";
import { ApplicationServices } from "./services/ApplicationServices";
import { ServicesContext } from "./services/ServicesContext";
import "./styles/theme.css";
import "./styles/components.css";

const applicationConfiguration: ApplicationConfiguration = ApplicationConfiguration.fromEnvironment();

const rootElement: HTMLElement | null = document.getElementById("root");
if (rootElement === null)
    throw new Error("index.html has no element with id root");

let page: ReactElement = <MissingServerPage />;
if (applicationConfiguration.apiBaseUrl !== null) {
    const services: ApplicationServices = new ApplicationServices(
        applicationConfiguration.apiBaseUrl,
        window.localStorage,
    );
    services.start();
    page = (
        <ServicesContext value={services}>
            <HashRouter>
                <Application />
            </HashRouter>
        </ServicesContext>
    );
}

const root: Root = createRoot(rootElement);
root.render(
    <StrictMode>
        <PageErrorBoundary>{page}</PageErrorBoundary>
    </StrictMode>,
);
