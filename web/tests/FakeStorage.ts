export class FakeStorage implements Storage {
    private readonly valueByKey: Map<string, string> = new Map<string, string>();

    public get length(): number {
        return this.valueByKey.size;
    }

    public clear(): void {
        this.valueByKey.clear();
    }

    public getItem(key: string): string | null {
        return this.valueByKey.get(key) ?? null;
    }

    public key(index: number): string | null {
        return [...this.valueByKey.keys()][index] ?? null;
    }

    public removeItem(key: string): void {
        this.valueByKey.delete(key);
    }

    public setItem(key: string, value: string): void {
        this.valueByKey.set(key, value);
    }
}
