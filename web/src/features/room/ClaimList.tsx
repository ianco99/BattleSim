import type { ReactElement } from "react";
import type { ClaimRequest } from "../../protocol/generated/ClaimRequest";
import { useRoom, type OpenRoom } from "./RoomContext";

export function ClaimList(): ReactElement | null {
    const { connection, model }: OpenRoom = useRoom();
    if (model.table.claim_requests.length === 0)
        return null;

    return (
        <section aria-label="Claims" className="claim-list">
            {model.table.claim_requests.map((claim: ClaimRequest) => (
                <div key={claim.claim_id} className="claim">
                    <span>
                        <strong>{model.nameOfUser(claim.user_id)}</strong>{" "}
                        {"character" in claim.subject ? "wants to bring" : "wants to play"}{" "}
                        <strong>{claim.subject_name}</strong>
                    </span>
                    <span className="button-row">
                        <button
                            type="button"
                            className="small"
                            onClick={(): void =>
                                void connection.request({
                                    answer_claim: { claim_id: claim.claim_id, is_approved: true },
                                })
                            }
                        >
                            Accept
                        </button>
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                void connection.request({
                                    answer_claim: { claim_id: claim.claim_id, is_approved: false },
                                })
                            }
                        >
                            Refuse
                        </button>
                    </span>
                </div>
            ))}
        </section>
    );
}
