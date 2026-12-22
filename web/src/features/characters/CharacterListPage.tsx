import { useEffect, useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { Link } from "react-router";
import { ErrorMessage } from "../../layout/ErrorMessage";
import type { CharacterView } from "../../protocol/generated/CharacterView";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { CharacterCard } from "./CharacterCard";

export function CharacterListPage(): ReactElement {
    const services: ApplicationServices = useServices();
    const [characters, setCharacters]: [
        CharacterView[] | null,
        Dispatch<SetStateAction<CharacterView[] | null>>,
    ] = useState<CharacterView[] | null>(null);
    const [errorMessage, setErrorMessage]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);

    async function load(): Promise<void> {
        try {
            setCharacters(await services.apiClient.get<CharacterView[]>("/characters"));
        } catch (error: unknown) {
            setErrorMessage(ApiRequestError.messageOf(error));
        }
    }

    async function remove(character: CharacterView): Promise<void> {
        try {
            await services.apiClient.delete(`/characters/${character.id}`);
            await load();
        } catch (error: unknown) {
            setErrorMessage(ApiRequestError.messageOf(error));
        }
    }

    useEffect((): void => void load(), []);

    return (
        <main className="page">
            <div className="page-title">
                <h1>Characters</h1>
                <Link className="button" to="/characters/new">
                    New character
                </Link>
            </div>
            <ErrorMessage message={errorMessage} />
            {characters !== null && characters.length === 0 && (
                <p className="hint">You have no characters yet.</p>
            )}
            <div className="card-grid">
                {(characters ?? []).map((character: CharacterView) => (
                    <CharacterCard
                        key={character.id}
                        character={character}
                        onRemove={(): void => void remove(character)}
                    />
                ))}
            </div>
        </main>
    );
}
