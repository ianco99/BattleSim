import type { MapVector } from "./MapVector";

export class MapBox {
    public readonly firstCorner: MapVector;
    public readonly secondCorner: MapVector;
    public readonly left: number;
    public readonly top: number;
    public readonly width: number;
    public readonly height: number;

    public constructor(firstCorner: MapVector, secondCorner: MapVector) {
        this.firstCorner = firstCorner;
        this.secondCorner = secondCorner;
        this.left = Math.min(firstCorner.x, secondCorner.x);
        this.top = Math.min(firstCorner.y, secondCorner.y);
        this.width = Math.abs(firstCorner.x - secondCorner.x);
        this.height = Math.abs(firstCorner.y - secondCorner.y);
    }

    public contains(point: MapVector): boolean {
        return (
            point.x >= this.left &&
            point.y >= this.top &&
            point.x <= this.left + this.width &&
            point.y <= this.top + this.height
        );
    }
}
