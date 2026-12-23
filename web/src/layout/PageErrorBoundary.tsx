import { Component, type ReactNode } from "react";
import { Notice } from "./Notice";

export interface PageErrorBoundaryProperties {
    children: ReactNode;
}

export interface PageErrorBoundaryState {
    hasFailed: boolean;
}

export class PageErrorBoundary extends Component<PageErrorBoundaryProperties, PageErrorBoundaryState> {
    public override state: PageErrorBoundaryState = { hasFailed: false };

    public static getDerivedStateFromError(): PageErrorBoundaryState {
        return { hasFailed: true };
    }

    public override render(): ReactNode {
        if (!this.state.hasFailed)
            return this.props.children;

        return (
            <Notice
                title="Something went wrong"
                message="This page could not be shown. The battle is safe on the server."
            >
                <button type="button" onClick={(): void => window.location.reload()}>
                    Load it again
                </button>
            </Notice>
        );
    }
}
