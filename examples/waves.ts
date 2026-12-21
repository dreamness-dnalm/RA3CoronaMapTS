class Wave {
    count: number;
    readonly step: number;

    constructor(initial: number, amount: number) {
        this.count = initial;
        this.step = amount;
    }

    advance(): void {
        this.count = this.count + this.step;
    }

    reached(limit: number): boolean {
        return this.count >= limit;
    }
}

const first = new Wave(0, 1);
const second = new Wave(10, 2);
first.advance();
assert(first.count === 1);
assert(second.count === 10);
assert(!first.reached(2));
frame {
    first.advance();
    assert(first.reached(2));
    assert(second.count === 10);
}
