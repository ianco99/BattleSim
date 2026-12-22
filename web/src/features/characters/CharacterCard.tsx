import { useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { Link } from "react-router";
import type { CharacterView } from "../../protocol/generated/CharacterView";

export interface CharacterCardProperties {
    character: CharacterView;
    onRemove: () => void;
}

export function CharacterCard(properties: CharacterCardProperties): ReactElement {
    const [isConfirming, setIsConfirming]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const character: CharacterView = properties.character;

    return (
        <article className="card">
            <h2>{character.name}</h2>
            <p className="capitalized hint">
                {character.choices.species_id.replaceAll("-", " ")} {character.choices.class_id}, level{" "}
                {character.choices.level}
            </p>
            <span>
                <span className="badge">{character.edition === "srd-5.1" ? "2014 rules" : "2024 rules"}</span>
            </span>
            <div className="button-row">
                <Link className="button quiet" to={`/characters/${character.id}`}>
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
