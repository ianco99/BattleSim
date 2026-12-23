export class Proportion {
    private static readonly standardErrorsFor95Percent: number = 1.96;

    public readonly count: number;
    public readonly total: number;

    public constructor(count: number, total: number) {
        this.count = count;
        this.total = total;
    }

    public percentage(): number {
        return this.total === 0 ? 0 : Math.round((this.count / this.total) * 100);
    }

    public describe(): string {
        return `${this.percentage()}%`;
    }

    public describeLikelyRange(): string {
        if (this.total === 0)
            return "unknown";

        const share: number = this.count / this.total;
        const squaredErrors: number = Proportion.standardErrorsFor95Percent ** 2;
        const center: number = share + squaredErrors / (2 * this.total);
        const spread: number =
            Proportion.standardErrorsFor95Percent *
            Math.sqrt((share * (1 - share)) / this.total + squaredErrors / (4 * this.total ** 2));
        const scale: number = 1 + squaredErrors / this.total;
        const lowest: number = Math.floor(((center - spread) / scale) * 100);
        const highest: number = Math.ceil(((center + spread) / scale) * 100);
        return `${Math.max(lowest, 0)}–${Math.min(highest, 100)}%`;
    }
}
