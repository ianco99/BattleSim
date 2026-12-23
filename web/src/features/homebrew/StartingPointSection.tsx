import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import type { MonsterSummary } from "../../protocol/generated/MonsterSummary";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";

export interface StartingPointSectionProperties {
    monsters: readonly MonsterSummary[];
    missingParts: readonly string[];
    draftStore: HomebrewDraftStore;
}

const longestResultList: number = 8;

export function StartingPointSection(properties: StartingPointSectionProperties): ReactElement {
    const [searchText, setSearchText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [statBlockText, setStatBlockText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const wantedText: string = searchText.trim().toLowerCase();
    const matchingMonsters: MonsterSummary[] =
        wantedText === ""
            ? []
            : properties.monsters.filter((monster: MonsterSummary) =>
                  monster.display_name.toLowerCase().includes(wantedText),
              );

    return (
        <section className="card">
            <h2>Start from something</h2>
            <p className="hint">Both ways replace everything below.</p>
            <input
                type="search"
                placeholder="Copy an SRD monster"
                aria-label="Search a monster to copy"
                value={searchText}
                onChange={(event: ChangeEvent<HTMLInputElement>): void => setSearchText(event.target.value)}
            />
            {matchingMonsters.length > 0 && (
                <div className="button-row">
                    {matchingMonsters.slice(0, longestResultList).map((monster: MonsterSummary) => (
                        <button
                            key={monster.id}
                            type="button"
                            className="quiet small"
                            onClick={(): void => void properties.draftStore.copyMonster(monster.id)}
                        >
                            {monster.display_name}
                        </button>
                    ))}
                </div>
            )}
            <details>
                <summary>Paste the text of a stat block</summary>
                <label className="field">
                    <span>In the layout of the 2014 or the 2024 books</span>
                    <textarea
                        rows={10}
                        value={statBlockText}
                        onChange={(event: ChangeEvent<HTMLTextAreaElement>): void =>
                            setStatBlockText(event.target.value)
                        }
                    />
                </label>
                <div className="button-row">
                    <button
                        type="button"
                        disabled={statBlockText.trim() === ""}
                        onClick={(): void => void properties.draftStore.readText(statBlockText)}
                    >
                        Read it
                    </button>
                </div>
                <p className="hint">
                    Check the result: whatever the reader does not understand becomes a note for the DM.
                </p>
            </details>
            {properties.missingParts.length > 0 && (
                <p className="error-message" role="alert">
                    Not found in the text, fill it in below: {properties.missingParts.join(", ")}.
                </p>
            )}
        </section>
    );
}
