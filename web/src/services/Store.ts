export abstract class Store<TState> {
    private state: TState;
    private readonly listeners: Set<() => void> = new Set<() => void>();

    protected constructor(initialState: TState) {
        this.state = initialState;
    }

    public readonly subscribe = (listener: () => void): (() => void) => {
        this.listeners.add(listener);
        return (): void => {
            this.listeners.delete(listener);
        };
    };

    public readonly getState = (): TState => this.state;

    protected setState(nextState: TState): void {
        this.state = nextState;
        for (const listener of this.listeners)
            listener();
    }
}
