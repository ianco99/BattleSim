import { useEffect, useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { Link, useNavigate, type NavigateFunction } from "react-router";
import { ErrorMessage } from "../../layout/ErrorMessage";
import type { Edition } from "../../protocol/generated/Edition";
import type { JoinRequest } from "../../protocol/generated/JoinRequest";
import type { RoomDraft } from "../../protocol/generated/RoomDraft";
import type { RoomSummary } from "../../protocol/generated/RoomSummary";
import type { SessionState } from "../../services/SessionStore";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";

export function RoomListPage(): ReactElement {
    const services: ApplicationServices = useServices();
    const session: SessionState = useStore(services.sessionStore);
    const navigate: NavigateFunction = useNavigate();
    const [rooms, setRooms]: [RoomSummary[] | null, Dispatch<SetStateAction<RoomSummary[] | null>>] = useState<
        RoomSummary[] | null
    >(null);
    const [errorMessage, setErrorMessage]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);
    const [name, setName]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [edition, setEdition]: [Edition, Dispatch<SetStateAction<Edition>>] = useState<Edition>("srd-5.2");
    const [inviteCode, setInviteCode]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [isSpectator, setIsSpectator]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const [roomIDToDelete, setRoomIDToDelete]: [number | null, Dispatch<SetStateAction<number | null>>] = useState<
        number | null
    >(null);

    async function attempt(perform: () => Promise<void>): Promise<void> {
        setErrorMessage(null);
        try {
            await perform();
        } catch (error: unknown) {
            setErrorMessage(ApiRequestError.messageOf(error));
        }
    }

    async function load(): Promise<void> {
        setRooms(await services.apiClient.get<RoomSummary[]>("/rooms"));
    }

    async function create(): Promise<void> {
        const draft: RoomDraft = { name, edition };
        const roomID: number = await services.apiClient.post<number>("/rooms", draft);
        await navigate(`/rooms/${roomID}`);
    }

    async function join(): Promise<void> {
        const joinRequest: JoinRequest = { invite_code: inviteCode, is_spectator: isSpectator };
        const roomID: number = await services.apiClient.post<number>("/rooms/join", joinRequest);
        await navigate(`/rooms/${roomID}`);
    }

    async function leave(room: RoomSummary): Promise<void> {
        if (room.role === "dungeon_master")
            await services.apiClient.delete(`/rooms/${room.id}`);
        else if (session.status === "signed_in")
            await services.apiClient.delete(`/rooms/${room.id}/members/${session.user.id}`);
        setRoomIDToDelete(null);
        await load();
    }

    useEffect((): void => void attempt(load), []);

    return (
        <main className="page">
            <h1>Rooms</h1>
            <ErrorMessage message={errorMessage} />
            <div className="card-grid">
                {(rooms ?? []).map((room: RoomSummary) => (
                    <article key={room.id} className="card">
                        <h2>{room.name}</h2>
                        <p className="hint">
                            {room.edition === "srd-5.1" ? "2014 rules" : "2024 rules"} · run by{" "}
                            {room.dungeon_master_name} · {room.member_count}{" "}
                            {room.member_count === 1 ? "member" : "members"}
                        </p>
                        <div className="button-row">
                            <Link className="button" to={`/rooms/${room.id}`}>
                                Enter
                            </Link>
                            {roomIDToDelete === room.id ? (
                                <>
                                    <button
                                        type="button"
                                        className="danger"
                                        onClick={(): void => void attempt((): Promise<void> => leave(room))}
                                    >
                                        {room.role === "dungeon_master" ? "Delete for everyone" : "Leave for good"}
                                    </button>
                                    <button
                                        type="button"
                                        className="quiet"
                                        onClick={(): void => setRoomIDToDelete(null)}
                                    >
                                        Keep
                                    </button>
                                </>
                            ) : (
                                <button
                                    type="button"
                                    className="quiet"
                                    onClick={(): void => setRoomIDToDelete(room.id)}
                                >
                                    {room.role === "dungeon_master" ? "Delete" : "Leave"}
                                </button>
                            )}
                        </div>
                    </article>
                ))}
            </div>
            {rooms !== null && rooms.length === 0 && <p className="hint">You are not in any room yet.</p>}
            <div className="card-grid">
                <form
                    className="card"
                    onSubmit={(event: React.FormEvent): void => {
                        event.preventDefault();
                        void attempt(join);
                    }}
                >
                    <h2>Join with a code</h2>
                    <label className="field">
                        <span>Invite code</span>
                        <input
                            required={true}
                            autoComplete="off"
                            value={inviteCode}
                            onChange={(event: React.ChangeEvent<HTMLInputElement>): void =>
                                setInviteCode(event.target.value)
                            }
                        />
                    </label>
                    <label className="setting">
                        <input
                            type="checkbox"
                            checked={isSpectator}
                            onChange={(event: React.ChangeEvent<HTMLInputElement>): void =>
                                setIsSpectator(event.target.checked)
                            }
                        />
                        Only watch
                    </label>
                    <button type="submit">Join</button>
                </form>
                <form
                    className="card"
                    onSubmit={(event: React.FormEvent): void => {
                        event.preventDefault();
                        void attempt(create);
                    }}
                >
                    <h2>Open a room</h2>
                    <label className="field">
                        <span>Name</span>
                        <input
                            required={true}
                            maxLength={60}
                            value={name}
                            onChange={(event: React.ChangeEvent<HTMLInputElement>): void => setName(event.target.value)}
                        />
                    </label>
                    <label className="field">
                        <span>Rules</span>
                        <select
                            value={edition}
                            onChange={(event: React.ChangeEvent<HTMLSelectElement>): void =>
                                setEdition(event.target.value === "srd-5.1" ? "srd-5.1" : "srd-5.2")
                            }
                        >
                            <option value="srd-5.2">2024 (SRD 5.2)</option>
                            <option value="srd-5.1">2014 (SRD 5.1)</option>
                        </select>
                    </label>
                    <button type="submit">Open the room</button>
                </form>
            </div>
        </main>
    );
}
