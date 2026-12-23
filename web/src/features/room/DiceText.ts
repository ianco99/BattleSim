export class DiceText {
    private static readonly pattern: RegExp = /^((100|[1-9]?\d)?d[1-9]\d{0,2}([+-]\d{1,4})?|\d{1,4})$/;

    public static isUsable(text: string): boolean {
        const compactText: string = DiceText.compact(text);
        return DiceText.pattern.test(compactText) && !compactText.startsWith("0d");
    }

    public static compact(text: string): string {
        return text.toLowerCase().replaceAll(/\s/g, "");
    }
}
