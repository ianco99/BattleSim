import type { HtmlTagDescriptor, Plugin, ResolvedConfig } from "vite";

export class ContentSecurityPolicyPlugin implements Plugin {
    public readonly name: string = "content-security-policy";
    public readonly apply: "build" = "build";
    private apiOrigin: string | null = null;

    public readonly configResolved = (configuration: ResolvedConfig): void => {
        const apiUrl: unknown = configuration.env.VITE_API_URL;
        if (typeof apiUrl === "string" && apiUrl !== "")
            this.apiOrigin = new URL(apiUrl).origin;
    };

    public readonly transformIndexHtml = (): HtmlTagDescriptor[] => [
        {
            tag: "meta",
            attrs: { "http-equiv": "Content-Security-Policy", content: this.createPolicy() },
            injectTo: "head-prepend",
        },
    ];

    private createPolicy(): string {
        const apiSource: string = this.apiOrigin === null ? "" : ` ${this.apiOrigin}`;
        const socketSource: string = apiSource.replace(" http", " ws");
        return [
            "default-src 'none'",
            "script-src 'self'",
            "style-src 'self' 'unsafe-inline'",
            `img-src 'self' blob:${apiSource}`,
            `connect-src 'self'${apiSource}${socketSource}`,
            "base-uri 'none'",
            "form-action 'none'",
        ].join("; ");
    }
}
