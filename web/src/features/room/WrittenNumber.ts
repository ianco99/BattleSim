export class WrittenNumber {
    private static readonly pattern: RegExp = /^([+-]?)\s*(\d{1,5})$/;

    public readonly amount: number;
    public readonly isGain: boolean;
    public readonly isLoss: boolean;

    private constructor(amount: number, sign: string) {
        this.amount = amount;
        this.isGain = sign === "+";
        this.isLoss = sign === "-";
    }

    public static read(text: string): WrittenNumber | null {
        const match: RegExpExecArray | null = WrittenNumber.pattern.exec(text.trim().replace("−", "-"));
        return match === null ? null : new WrittenNumber(Number(match[2]), match[1] ?? "");
    }

    public appliedTo(currentNumber: number): number {
        if (this.isGain)
            return currentNumber + this.amount;
        return this.isLoss ? Math.max(0, currentNumber - this.amount) : this.amount;
    }
}
