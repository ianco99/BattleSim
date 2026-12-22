import type { ErrorBody } from "../protocol/generated/ErrorBody";
import { ApiRequestError } from "./ApiRequestError";

type HttpMethod = "GET" | "POST" | "PUT" | "DELETE";

export class ApiClient {
    private static readonly unauthorizedStatus: number = 401;
    private static readonly noContentStatus: number = 204;

    private readonly baseUrl: string;
    private sessionToken: string | null = null;
    private sessionRejectedListener: (() => void) | null = null;

    public constructor(baseUrl: string) {
        this.baseUrl = baseUrl;
    }

    public setSessionToken(sessionToken: string | null): void {
        this.sessionToken = sessionToken;
    }

    public onSessionRejected(listener: () => void): void {
        this.sessionRejectedListener = listener;
    }

    public webSocketUrl(path: string): string {
        return `${this.baseUrl.replace(/^http/, "ws")}${path}`;
    }

    public mapUrl(imageID: string): string {
        return `${this.baseUrl}/maps/${imageID}`;
    }

    public async wakeServer(): Promise<void> {
        await this.send("GET", "/health", undefined);
    }

    public async upload<TResponse>(path: string, file: Blob): Promise<TResponse> {
        const response: Response = await this.send("POST", path, file);
        const body: TResponse = await response.json();
        return body;
    }

    public async get<TResponse>(path: string): Promise<TResponse> {
        const response: Response = await this.send("GET", path, undefined);
        const body: TResponse = await response.json();
        return body;
    }

    public async post<TResponse>(path: string, requestBody: unknown): Promise<TResponse> {
        const response: Response = await this.send("POST", path, requestBody);
        const body: TResponse = await response.json();
        return body;
    }

    public async put<TResponse>(path: string, requestBody: unknown): Promise<TResponse> {
        const response: Response = await this.send("PUT", path, requestBody);
        const body: TResponse = await response.json();
        return body;
    }

    public async postWithoutResponse(path: string): Promise<void> {
        await this.send("POST", path, undefined);
    }

    public async delete(path: string): Promise<void> {
        await this.send("DELETE", path, undefined);
    }

    private async send(method: HttpMethod, path: string, requestBody: unknown): Promise<Response> {
        const headers: Headers = new Headers();
        const usedToken: string | null = this.sessionToken;
        if (usedToken !== null)
            headers.set("Authorization", `Bearer ${usedToken}`);
        const isFile: boolean = requestBody instanceof Blob;
        if (requestBody !== undefined && !isFile)
            headers.set("Content-Type", "application/json");

        let response: Response;
        try {
            response = await fetch(`${this.baseUrl}${path}`, {
                method,
                headers,
                body: ApiClient.writeBody(requestBody),
            });
        } catch {
            throw new ApiRequestError(0, "The server cannot be reached");
        }

        if (response.ok || response.status === ApiClient.noContentStatus)
            return response;

        const error: ApiRequestError = await ApiClient.readError(response);
        if (response.status === ApiClient.unauthorizedStatus && usedToken !== null && usedToken === this.sessionToken)
            this.sessionRejectedListener?.();
        throw error;
    }

    private static writeBody(requestBody: unknown): BodyInit | null {
        if (requestBody === undefined)
            return null;
        if (requestBody instanceof Blob)
            return requestBody;
        return JSON.stringify(requestBody);
    }

    private static async readError(response: Response): Promise<ApiRequestError> {
        try {
            const body: ErrorBody = await response.json();
            return new ApiRequestError(response.status, body.message);
        } catch {
            return new ApiRequestError(response.status, `The server answered ${response.status}`);
        }
    }
}
