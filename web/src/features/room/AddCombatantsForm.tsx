import { useEffect, useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { NumberInput } from "../../layout/NumberInput";
import type { CharacterView } from "../../protocol/generated/CharacterView";
import type { HomebrewMonsterSummary } from "../../protocol/generated/HomebrewMonsterSummary";
import type { MonsterSummary } from "../../protocol/generated/MonsterSummary";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import type { CompendiumState } from "../../services/CompendiumStore";
import { useServices } from "../../services/ServicesContext";
import { useStore } from "../../services/useStore";
import { useRoom, type OpenRoom } from "./RoomContext";
import { TableModel } from "./TableModel";

const longestResultList: number = 40;
const sideIDs: readonly number[] = [0, 1, 2, 3];

export function AddCombatantsForm(): ReactElement {
    const services: ApplicationServices = useServices();
    const { connection, model }: OpenRoom = useRoom();
    const compendium: CompendiumState = useStore(services.compendiumStore);
    const [searchText, setSearchText]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [count, setCount]: [number, Dispatch<SetStateAction<number>>] = useState<number>(1);
    const [sideID, setSideID]: [number, Dispatch<SetStateAction<number>>] = useState<number>(1);
    const [isAutomatic, setIsAutomatic]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(true);
    const [isConcealed, setIsConcealed]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const [characters, setCharacters]: [CharacterView[], Dispatch<SetStateAction<CharacterView[]>>] = useState<
        CharacterView[]
    >([]);
    const [homebrewMonsters, setHomebrewMonsters]: [
        HomebrewMonsterSummary[],
        Dispatch<SetStateAction<HomebrewMonsterSummary[]>>,
    ] = useState<HomebrewMonsterSummary[]>([]);

    useEffect((): void => {
        async function loadOwnCreatures(): Promise<void> {
            try {
                setCharacters(await services.apiClient.get<CharacterView[]>("/characters"));
                setHomebrewMonsters(await services.apiClient.get<HomebrewMonsterSummary[]>("/homebrew/monsters"));
            } catch (error: unknown) {
                connection.showProblem(ApiRequestError.messageOf(error));
            }
        }
        void loadOwnCreatures();
    }, []);

    const monsters: readonly MonsterSummary[] =
        compendium.compendiumByEdition.get(model.table.edition)?.monsters ?? [];
    const matchingMonsters: MonsterSummary[] = monsters.filter((monster: MonsterSummary) =>
        monster.display_name.toLowerCase().includes(searchText.trim().toLowerCase()),
    );
    const ownCharacters: CharacterView[] = characters.filter(
        (character: CharacterView) => character.edition === model.table.edition,
    );

    const ownMonsters: HomebrewMonsterSummary[] = homebrewMonsters.filter(
        (homebrewMonster: HomebrewMonsterSummary) => homebrewMonster.edition === model.table.edition,
    );

    return (
        <div className="add-combatants">
            <div className="tool-line">
                <input
                    type="search"
                    placeholder="Search monsters"
                    aria-label="Search monsters"
                    value={searchText}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => setSearchText(event.target.value)}
                />
                <NumberInput label="How many" value={count} minimum={1} maximum={20} onChange={setCount} />
                <select
                    aria-label="Side"
                    value={sideID}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void => setSideID(Number(event.target.value))}
                >
                    {sideIDs.map((candidate: number) => (
                        <option key={candidate} value={candidate}>
                            {TableModel.sideName(candidate)}
                        </option>
                    ))}
                </select>
            </div>
            <label className="setting">
                <input
                    type="checkbox"
                    checked={isAutomatic}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => setIsAutomatic(event.target.checked)}
                />
                They act automatically
            </label>
            <label className="setting">
                <input
                    type="checkbox"
                    checked={isConcealed}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => setIsConcealed(event.target.checked)}
                />
                Hidden from players until I show them
            </label>
            <ul className="monster-list">
                {matchingMonsters.slice(0, longestResultList).map((monster: MonsterSummary) => (
                    <li key={monster.id}>
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                void connection.request({
                                    add_monsters: {
                                        monster_id: monster.id,
                                        count,
                                        side_id: sideID,
                                        position: null,
                                        is_automatic: isAutomatic,
                                        is_concealed: isConcealed,
                                    },
                                })
                            }
                        >
                            Add
                        </button>
                        <span>{monster.display_name}</span>
                        <span className="hint">
                            CR {monster.challenge_rating} · AC {monster.armor_class} · {monster.hit_points} HP
                        </span>
                    </li>
                ))}
                {matchingMonsters.length > longestResultList && (
                    <li className="hint">{matchingMonsters.length - longestResultList} more: search to narrow it.</li>
                )}
            </ul>
            {ownMonsters.length > 0 && (
                <div className="button-row">
                    <span className="hint">My monsters:</span>
                    {ownMonsters.map((homebrewMonster: HomebrewMonsterSummary) => (
                        <button
                            key={homebrewMonster.id}
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                void connection.request({
                                    add_homebrew_monsters: {
                                        homebrew_monster_id: homebrewMonster.id,
                                        count,
                                        side_id: sideID,
                                        position: null,
                                        is_automatic: isAutomatic,
                                        is_concealed: isConcealed,
                                    },
                                })
                            }
                        >
                            {homebrewMonster.monster.display_name}
                        </button>
                    ))}
                </div>
            )}
            {ownCharacters.length > 0 && (
                <div className="button-row">
                    <span className="hint">My characters:</span>
                    {ownCharacters.map((character: CharacterView) => (
                        <button
                            key={character.id}
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                void connection.request({
                                    add_character: { character_id: character.id, side_id: 0, position: null },
                                })
                            }
                        >
                            {character.name}
                        </button>
                    ))}
                </div>
            )}
        </div>
    );
}
