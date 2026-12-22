export class ApplicationConfiguration {
    public readonly apiBaseUrl: string | null;

    public constructor(apiBaseUrl: string | null) {
        this.apiBaseUrl = apiBaseUrl;
    }

    public static fromEnvironment(): ApplicationConfiguration {
        const configuredApiBaseUrl: string | undefined = import.meta.env.VITE_API_URL;
        if (configuredApiBaseUrl === undefined || configuredApiBaseUrl === "")
            return new ApplicationConfiguration(null);

        return new ApplicationConfiguration(configuredApiBaseUrl.replace(/\/+$/, ""));
    }
}
