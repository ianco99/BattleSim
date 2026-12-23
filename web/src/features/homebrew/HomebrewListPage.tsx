import { useEffect, useState, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { Link } from "react-router";
import { ErrorMessage } from "../../layout/ErrorMessage";
import type { HomebrewMonsterSummary } from "../../protocol/generated/HomebrewMonsterSummary";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { HomebrewCard } from "./HomebrewCard";

export function HomebrewListPage(): ReactElement {
    const services: ApplicationServices = useServices();
    const [homebrewMonsters, setHomebrewMonsters]: [
        HomebrewMonsterSummary[] | null,
        Dispatch<SetStateAction<HomebrewMonsterSummary[] | null>>,
    ] = useState<HomebrewMonsterSummary[] | null>(null);
    const [errorMessage, setErrorMessage]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);

    async function load(): Promise<void> {
        try {
            setHomebrewMonsters(await services.apiClient.get<HomebrewMonsterSummary[]>("/homebrew/monsters"));
        } catch (error: unknown) {
            setErrorMessage(ApiRequestError.messageOf(error));
        }
    }

    async function remove(homebrewMonster: HomebrewMonsterSummary): Promise<void> {
        try {
            await services.apiClient.delete(`/homebrew/monsters/${homebrewMonster.id}`);
            await load();
        } catch (error: unknown) {
            setErrorMessage(ApiRequestError.messageOf(error));
        }
    }

    useEffect((): void => void load(), []);

    return (
        <main className="page">
            <div className="page-title">
                <h1>My monsters</h1>
                <Link className="button" to="/homebrew/new">
                    New monster
                </Link>
            </div>
            <ErrorMessage message={errorMessage} />
            {homebrewMonsters !== null && homebrewMonsters.length === 0 && (
                <p className="hint">
                    You have no monsters of your own yet. Copy one from the SRD, paste a stat block or write a new one.
                </p>
            )}
            <div className="card-grid">
                {(homebrewMonsters ?? []).map((homebrewMonster: HomebrewMonsterSummary) => (
                    <HomebrewCard
                        key={homebrewMonster.id}
                        homebrewMonster={homebrewMonster}
                        onRemove={(): void => void remove(homebrewMonster)}
                    />
                ))}
            </div>
        </main>
    );
}
