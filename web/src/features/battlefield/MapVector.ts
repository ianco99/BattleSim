export class MapVector {
    public readonly x: number;
    public readonly y: number;

    public constructor(x: number, y: number) {
        this.x = x;
        this.y = y;
    }

    public plus(other: MapVector): MapVector {
        return new MapVector(this.x + other.x, this.y + other.y);
    }

    public minus(other: MapVector): MapVector {
        return new MapVector(this.x - other.x, this.y - other.y);
    }

    public times(factor: number): MapVector {
        return new MapVector(this.x * factor, this.y * factor);
    }

    public length(): number {
        return Math.hypot(this.x, this.y);
    }

    public direction(): MapVector {
        const length: number = this.length();
        return length === 0 ? new MapVector(1, 0) : this.times(1 / length);
    }

    public perpendicular(): MapVector {
        return new MapVector(-this.y, this.x);
    }
}
