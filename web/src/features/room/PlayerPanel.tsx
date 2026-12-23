import { useEffect, useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import type { CharacterView } from "../../protocol/generated/CharacterView";
import type { ClaimRequest } from "../../protocol/generated/ClaimRequest";
import type { ClaimSubject } from "../../protocol/generated/ClaimSubject";
import type { CombatantView } from "../../protocol/generated/CombatantView";
import type { MemberView } from "../../protocol/generated/MemberView";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { useRoom, type OpenRoom } from "./RoomContext";

export function PlayerPanel(): ReactElement {
    const services: ApplicationServices = useServices();
    const { connection, model }: OpenRoom = useRoom();
    const [characters, setCharacters]: [CharacterView[], Dispatch<SetStateAction<CharacterView[]>>] = useState<
        CharacterView[]
    >([]);

    useEffect((): void => {
        async function loadCharacters(): Promise<void> {
            try {
                setCharacters(await services.apiClient.get<CharacterView[]>("/characters"));
            } catch (error: unknown) {
                connection.showProblem(ApiRequestError.messageOf(error));
            }
        }
        if (model.isPlayer)
            void loadCharacters();
    }, []);

    function claim(subject: ClaimSubject): void {
        void connection.request({ request_claim: { subject } });
    }

    const ownClaims: ClaimRequest[] = model.table.claim_requests.filter(
        (request: ClaimRequest) => request.user_id === model.userID,
    );
    const freeCombatants: CombatantView[] = model.table.combatants.filter(
        (combatant: CombatantView) => typeof combatant.controller === "string",
    );
    const usableCharacters: CharacterView[] = characters.filter(
        (character: CharacterView) => character.edition === model.table.edition,
    );

    return (
        <div className="panel-sections">
            {!model.isPlayer && <p className="hint">You are watching this battle.</p>}
            {model.isPlayer && !model.table.is_claiming_enabled && (
                <p className="hint">The DM has not opened claiming yet.</p>
            )}
            {ownClaims.map((request: ClaimRequest) => (
                <div key={request.claim_id} className="claim">
                    <span>
                        Waiting for the DM: <strong>{request.subject_name}</strong>
                    </span>
                    <button
                        type="button"
                        className="quiet small"
                        onClick={(): void =>
                            void connection.request({ withdraw_claim: { claim_id: request.claim_id } })
                        }
                    >
                        Withdraw
                    </button>
                </div>
            ))}
            {model.isPlayer && model.table.is_claiming_enabled && (
                <>
                    <section>
                        <h3>Bring a character</h3>
                        {usableCharacters.length === 0 && (
                            <p className="hint">You have no characters made with this room's rules.</p>
                        )}
                        <div className="button-row">
                            {usableCharacters.map((character: CharacterView) => (
                                <button
                                    key={character.id}
                                    type="button"
                                    className="quiet small"
                                    onClick={(): void => claim({ character: { character_id: character.id } })}
                                >
                                    {character.name}
                                </button>
                            ))}
                        </div>
                    </section>
                    {freeCombatants.length > 0 && (
                        <section>
                            <h3>Play a combatant</h3>
                            <div className="button-row">
                                {freeCombatants.map((combatant: CombatantView) => (
                                    <button
                                        key={combatant.id}
                                        type="button"
                                        className="quiet small"
                                        onClick={(): void => claim({ combatant: { combatant_id: combatant.id } })}
                                    >
                                        {combatant.name}
                                    </button>
                                ))}
                            </div>
                        </section>
                    )}
                </>
            )}
            <section>
                <h3>At the table</h3>
                <ul className="member-list">
                    {model.table.members.map((member: MemberView) => (
                        <li key={member.user_id}>
                            <span
                                className={member.is_connected ? "presence is-connected" : "presence"}
                                aria-hidden="true"
                            />
                            <span>{member.username}</span>
                            <span className="hint">{member.role.replace("_", " ")}</span>
                        </li>
                    ))}
                </ul>
            </section>
        </div>
    );
}
