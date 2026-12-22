import { createContext, useContext, type Context } from "react";
import type { RoomConnection } from "../../services/RoomConnection";
import type { TableModel } from "./TableModel";
import type { TableToolStore } from "./TableToolStore";

export interface OpenRoom {
    connection: RoomConnection;
    toolStore: TableToolStore;
    model: TableModel;
}

export const RoomContext: Context<OpenRoom | null> = createContext<OpenRoom | null>(null);

export function useRoom(): OpenRoom {
    const openRoom: OpenRoom | null = useContext(RoomContext);
    if (openRoom === null)
        throw new Error("RoomContext has no open room");
    return openRoom;
}
