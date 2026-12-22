import type { ReactElement } from "react";
import { useParams } from "react-router";
import type { MemberView } from "../../protocol/generated/MemberView";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import type { RoomConnectionState } from "../../services/RoomConnection";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";

const roleNames: Record<MemberView["role"], string> = {
    dungeon_master: "DM",
    player: "player",
    spectator: "spectator",
};

export function MemberPanel(): ReactElement {
    const services: ApplicationServices = useServices();
    const { roomID } = useParams<{ roomID: string }>();
    const { connection, model }: OpenRoom = useRoom();
    const state: RoomConnectionState = useStore(connection);
    const inviteCode: string | null = state.content?.room.invite_code ?? null;

    async function removeMember(member: MemberView): Promise<void> {
        try {
            await services.apiClient.delete(`/rooms/${roomID}/members/${member.user_id}`);
        } catch (error: unknown) {
            connection.showProblem(ApiRequestError.messageOf(error));
        }
    }

    return (
        <div className="member-panel">
            {inviteCode !== null && (
                <p>
                    Invite code: <strong className="invite-code">{inviteCode}</strong>
                </p>
            )}
            <label className="setting">
                <input
                    type="checkbox"
                    checked={model.table.is_claiming_enabled}
                    onChange={(event: React.ChangeEvent<HTMLInputElement>): void =>
                        void connection.request({ set_claiming: { is_enabled: event.target.checked } })
                    }
                />
                Players can ask for combatants and bring characters
            </label>
            <ul className="member-list">
                {model.table.members.map((member: MemberView) => (
                    <li key={member.user_id}>
                        <span className={member.is_connected ? "presence is-connected" : "presence"} aria-hidden="true" />
                        <span>{member.username}</span>
                        <span className="hint">
                            {roleNames[member.role]}
                            {member.is_connected ? "" : ", away"}
                        </span>
                        {member.role !== "dungeon_master" && (
                            <button
                                type="button"
                                className="quiet small"
                                onClick={(): void => void removeMember(member)}
                            >
                                Remove
                            </button>
                        )}
                    </li>
                ))}
            </ul>
        </div>
    );
}
