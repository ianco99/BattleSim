import { useSyncExternalStore } from "react";
import type { Store } from "./Store";

export function useStore<TState>(store: Store<TState>): TState {
    return useSyncExternalStore(store.subscribe, store.getState);
}
