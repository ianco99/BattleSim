export class ApiRequestError extends Error {
    public readonly status: number;

    public constructor(status: number, message: string) {
        super(message);
        this.name = "ApiRequestError";
        this.status = status;
    }

    public static messageOf(error: unknown): string {
        return error instanceof Error ? error.message : "Something failed";
    }
}
