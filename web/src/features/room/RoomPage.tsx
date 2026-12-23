import { useEffect, useMemo, type ReactElement } from "react";
import { Link, useParams } from "react-router";
import { Notice } from "../../layout/Notice";
import type { ApplicationServices } from "../../services/ApplicationServices";
import type { RoomConnection, RoomConnectionState } from "../../services/RoomConnection";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { BattlefieldView } from "../battlefield/BattlefieldView";
import { ActionBar } from "./ActionBar";
import { BattleLogPanel } from "./BattleLogPanel";
import { ClaimList } from "./ClaimList";
import { CombatantPanel } from "./CombatantPanel";
import { DungeonMasterPanel } from "./DungeonMasterPanel";
import { InitiativeTracker } from "./InitiativeTracker";
import { LabToolbar } from "./LabToolbar";
import { PlayerPanel } from "./PlayerPanel";
import { ProblemNotice } from "./ProblemNotice";
import { ReactionPrompt } from "./ReactionPrompt";
import { RoomContext, useRoom, type OpenRoom } from "./RoomContext";
import { ScenePanel } from "./ScenePanel";
import { TableModel } from "./TableModel";
import { TableShortcuts } from "./TableShortcuts";
import { TableToolStore, type SidePanel, type TableToolState } from "./TableToolStore";
import { ToolOptions } from "./ToolOptions";
import "./room.css";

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
    const openRoom: OpenRoom = useRoom();
    const { connection, toolStore, model }: OpenRoom = openRoom;
    const { panel, selectedCombatantIDs }: TableToolState = useStore(toolStore);

    useEffect((): (() => void) => {
        const shortcuts: TableShortcuts = new TableShortcuts(openRoom);
        function handle(event: KeyboardEvent): void {
            shortcuts.handle(event);
        }
        window.addEventListener("keydown", handle);
        return (): void => window.removeEventListener("keydown", handle);
    }, [openRoom]);

    const panels: SidePanel[] = model.isDungeonMaster
        ? ["table", "scenes", "combatant", "log"]
        : ["table", "combatant", "log"];
    const panelNames: Record<SidePanel, string> = {
        table: model.isDungeonMaster ? "DM" : "Table",
        scenes: "Scenes",
        combatant: selectedCombatantIDs.length > 1 ? `Group (${selectedCombatantIDs.length})` : "Combatant",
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
                {model.table.is_saved_battle_unreadable && (
                    <span className="is-problem" role="status">
                        The saved battle comes from an older version and can't be opened, so the table starts empty.
                    </span>
                )}
                {model.isDungeonMaster && model.isEnded() && (
                    <button
                        type="button"
                        className="small"
                        onClick={(): void => void connection.command("resume_battle")}
                    >
                        Continue the battle
                    </button>
                )}
                {properties.state.status === "reconnecting" && (
                    <span className="is-problem" role="status">
                        Connection lost, reconnecting…
                    </span>
                )}
            </header>
            <div className="room-table">
                <aside className="room-order" aria-label="Turn order">
                    <InitiativeTracker />
                </aside>
                <div className="room-stage">
                    <LabToolbar />
                    <div className="room-battlefield">
                        <BattlefieldView />
                        <div className="battlefield-notices">
                            <ProblemNotice />
                            <ToolOptions />
                        </div>
                    </div>
                    {model.table.decision === null ? <ActionBar /> : <ReactionPrompt />}
                </div>
                <aside className="room-side">
                    <div className="tabs" role="tablist">
                        {panels.map((candidate: SidePanel) => (
                            <button
                                key={candidate}
                                type="button"
                                role="tab"
                                aria-selected={panel === candidate}
                                className="tab"
                                onClick={(): void => toolStore.showPanel(candidate)}
                            >
                                {panelNames[candidate]}
                            </button>
                        ))}
                    </div>
                    {model.isDungeonMaster && <ClaimList />}
                    <div className="room-side-content">
                        {panel === "table" && (model.isDungeonMaster ? <DungeonMasterPanel /> : <PlayerPanel />)}
                        {panel === "scenes" && model.isDungeonMaster && <ScenePanel />}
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
