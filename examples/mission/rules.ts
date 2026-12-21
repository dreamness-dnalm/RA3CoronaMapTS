export interface Rule {
    allowed(level: number): boolean;
}

export class Threshold implements Rule {
    private static created: number = 0;
    private minimum: number;
    constructor(level: number) {
        this.minimum = level;
        Threshold.created++;
    }
    allowed(level: number): boolean {
        return level >= this.minimum;
    }
    static count(): number { return Threshold.created; }
}

export function first<T>(items: T[]): T|nil {
    return items[0];
}
