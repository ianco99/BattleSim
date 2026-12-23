import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { Link } from "react-router";
import type { HomebrewMonsterSummary } from "../../protocol/generated/HomebrewMonsterSummary";
import type { MonsterSummary } from "../../protocol/generated/MonsterSummary";

export interface HomebrewCardProperties {
    homebrewMonster: HomebrewMonsterSummary;
    onRemove: () => void;
}

export function HomebrewCard(properties: HomebrewCardProperties): ReactElement {
    const [isConfirming, setIsConfirming]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const homebrewMonster: HomebrewMonsterSummary = properties.homebrewMonster;
    const monster: MonsterSummary = homebrewMonster.monster;

    return (
        <article className="card">
            <h2>{monster.display_name}</h2>
            <p className="capitalized hint">
                {monster.size} {monster.creature_type}
            </p>
            <p className="hint">
                CR {monster.challenge_rating} · AC {monster.armor_class} · {monster.hit_points} HP
            </p>
            <span>
                <span className="badge">{homebrewMonster.edition === "srd-5.1" ? "2014 rules" : "2024 rules"}</span>
            </span>
            <div className="button-row">
                <Link className="button quiet" to={`/homebrew/${homebrewMonster.id}`}>
                    Open
                </Link>
                {isConfirming ? (
                    <>
                        <button type="button" className="danger" onClick={properties.onRemove}>
                            Delete for good
                        </button>
                        <button type="button" className="quiet" onClick={(): void => setIsConfirming(false)}>
                            Keep
                        </button>
                    </>
                ) : (
                    <button type="button" className="quiet" onClick={(): void => setIsConfirming(true)}>
                        Delete
                    </button>
                )}
            </div>
        </article>
    );
}
