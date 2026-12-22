export interface ReceivedRequest {
    method: string;
    path: string;
    authorization: string | null;
    body: unknown;
}

export interface PreparedAnswer {
    status: number;
    body: unknown;
}

export class FakeServer {
    public static readonly baseUrl: string = "http://server.test";

    public readonly receivedRequests: ReceivedRequest[] = [];
    private readonly answersByRequest: Map<string, PreparedAnswer> = new Map<string, PreparedAnswer>();

    public answer(method: string, path: string, status: number, body: unknown): void {
        this.answersByRequest.set(`${method} ${path}`, { status, body });
    }

    public readonly fetch = async (url: string | URL | Request, options?: RequestInit): Promise<Response> => {
        const path: string = String(url).replace(FakeServer.baseUrl, "");
        const method: string = options?.method ?? "GET";
        this.receivedRequests.push({
            method,
            path,
            authorization: new Headers(options?.headers).get("Authorization"),
            body: typeof options?.body === "string" ? JSON.parse(options.body) : null,
        });
        const answer: PreparedAnswer | undefined = this.answersByRequest.get(`${method} ${path}`);
        if (answer === undefined)
            throw new TypeError("connection refused");
        if (answer.status === 204)
            return new Response(null, { status: 204 });
        return new Response(JSON.stringify(answer.body), { status: answer.status });
    };
}
