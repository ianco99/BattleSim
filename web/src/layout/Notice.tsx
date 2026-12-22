import type { ReactElement, ReactNode } from "react";

export interface NoticeProperties {
    title: string;
    message: string;
    children?: ReactNode;
}

export function Notice(properties: NoticeProperties): ReactElement {
    return (
        <main className="notice">
            <h1>{properties.title}</h1>
            <p>{properties.message}</p>
            {properties.children}
        </main>
    );
}
