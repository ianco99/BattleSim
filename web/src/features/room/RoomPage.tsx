import { useEffect, useMemo, useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { Link, useParams } from "react-router";
import { Notice } from "../../layout/Notice";
import type { ApplicationServices } from "../../services/ApplicationServices";
import type { RoomConnection, RoomConnectionState } from "../../services/RoomConnection";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { BattlefieldView } from "../battlefield/BattlefieldView";
import { ActionBar } from "./ActionBar";
import { BattleLogPanel } from "./BattleLogPanel";
import { CombatantPanel } from "./CombatantPanel";
import { DungeonMasterPanel } from "./DungeonMasterPanel";
import { InitiativeTracker } from "./InitiativeTracker";
import { PlayerPanel } from "./PlayerPanel";
import { ReactionPrompt } from "./ReactionPrompt";
import { RoomContext, useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";
import { TableToolStore } from "./TableToolStore";
import "./room.css";

type SidePanel = "combatant" | "log" | "table";

export interface RoomPageProperties {
    sessionToken: string;
}

export function RoomPage(properties: RoomPageProperties): ReactElement {
    const services: ApplicationServices = useServices();
    const { roomID } = useParams<{ roomID: string }>();
    const connection: RoomConnection = useMemo(
        () => services.createRoomConnection(Number(roomID), properties.sessionToken),
        [services, roomID, properties.sessionToken],
    );
    const toolStore: TableToolStore = useMemo(() => new TableToolStore(connection), [connection]);
    const state: RoomConnectionState = useStore(connection);

    useEffect((): (() => void) => {
        connection.open();
        return (): void => connection.close();
    }, [connection]);

    const edition = state.content?.table.edition;
    useEffect((): void => {
        if (edition !== undefined)
            void services.compendiumStore.load(edition);
    }, [services, edition]);

    if (state.status === "refused")
        return (
            <Notice title="This room is not open" message={state.refusal ?? ""}>
                <Link className="button" to="/rooms">
                    Back to my rooms
                </Link>
            </Notice>
        );
    if (state.content === null)
        return <Notice title="Room" message="Connecting…" />;

    const openRoom: OpenRoom = { connection, toolStore, model: new TableModel(state.content) };
    return (
        <RoomContext value={openRoom}>
            <OpenRoomView roomName={state.content.room.name} state={state} />
        </RoomContext>
    );
}

interface OpenRoomViewProperties {
    roomName: string;
    state: RoomConnectionState;
}

function OpenRoomView(properties: OpenRoomViewProperties): ReactElement {
    const { connection, model }: OpenRoom = useRoom();
    const [panel, setPanel]: [SidePanel, Dispatch<SetStateAction<SidePanel>>] = useState<SidePanel>("table");

    const panelNames: Record<SidePanel, string> = {
        table: model.isDungeonMaster ? "DM" : "Table",
        combatant: "Combatant",
        log: "Log",
    };

    return (
        <main className="room">
            <header className="room-header">
                <h1>{properties.roomName}</h1>
                <span className="badge">{model.table.edition === "srd-5.1" ? "2014 rules" : "2024 rules"}</span>
                <span>{describePhase()}</span>
                {model.isDungeonMaster && model.table.is_automatic_play_paused && (
                    <button
                        type="button"
                        className="small"
                        onClick={(): void =>
                            void connection.request({ set_automatic_play_paused: { is_paused: false } })
                        }
                    >
                        Automatic combatants are paused: resume
                    </button>
                )}
                {properties.state.status === "reconnecting" && (
                    <span className="is-problem" role="status">
                        Connection lost, reconnecting…
                    </span>
                )}
            </header>
            {properties.state.problem !== null && (
                <p className="error-message room-problem" role="alert">
                    {properties.state.problem}
                    <button type="button" className="quiet small" onClick={(): void => connection.dismissProblem()}>
                        Dismiss
                    </button>
                </p>
            )}
            <div className="room-table">
                <aside className="room-order" aria-label="Turn order">
                    <InitiativeTracker />
                </aside>
                <div className="room-stage">
                    <BattlefieldView />
                    {model.table.decision === null ? <ActionBar /> : <ReactionPrompt />}
                </div>
                <aside className="room-side">
                    <div className="tabs" role="tablist">
                        {(["table", "combatant", "log"] satisfies SidePanel[]).map((candidate: SidePanel) => (
                            <button
                                key={candidate}
                                type="button"
                                role="tab"
                                aria-selected={panel === candidate}
                                className="tab"
                                onClick={(): void => setPanel(candidate)}
                            >
                                {panelNames[candidate]}
                            </button>
                        ))}
                    </div>
                    <div className="room-side-content">
                        {panel === "table" && (model.isDungeonMaster ? <DungeonMasterPanel /> : <PlayerPanel />)}
                        {panel === "combatant" && <CombatantPanel />}
                        {panel === "log" && <BattleLogPanel />}
                    </div>
                </aside>
            </div>
        </main>
    );

    function describePhase(): string {
        const phase = model.table.phase;
        if (phase === "setup")
            return "Setting up";
        if (phase === "in_progress")
            return `Round ${model.table.round}`;
        return phase.ended.winning_side_id === null
            ? "The battle ended"
            : `${TableModel.sideName(phase.ended.winning_side_id)} won`;
    }
}
