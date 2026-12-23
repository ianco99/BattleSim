import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import type { MonsterDefinition } from "../../protocol/generated/MonsterDefinition";
import type { HomebrewDraftStore } from "./HomebrewDraftStore";

export interface JsonSectionProperties {
    definition: MonsterDefinition;
    draftStore: HomebrewDraftStore;
}

const indentation: number = 4;

export function JsonSection(properties: JsonSectionProperties): ReactElement {
    const [writtenText, setWrittenText]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);
    const currentText: string = JSON.stringify(properties.definition, null, indentation);

    return (
        <section className="card">
            <details>
                <summary>Everything as JSON</summary>
                <p className="hint">
                    The same format as the files in the content folder. Auras, lasting effects and other details without
                    a form can be written here.
                </p>
                <textarea
                    className="json-text"
                    rows={24}
                    spellCheck={false}
                    aria-label="The monster as JSON"
                    value={writtenText ?? currentText}
                    onChange={(event: ChangeEvent<HTMLTextAreaElement>): void => setWrittenText(event.target.value)}
                />
                <div className="button-row">
                    <button
                        type="button"
                        disabled={writtenText === null}
                        onClick={(): void => void properties.draftStore.readJson(writtenText ?? currentText)}
                    >
                        Use this JSON
                    </button>
                    <button
                        type="button"
                        className="quiet"
                        disabled={writtenText === null}
                        onClick={(): void => setWrittenText(null)}
                    >
                        Discard my changes
                    </button>
                </div>
            </details>
        </section>
    );
}
