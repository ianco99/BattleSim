import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { useParams } from "react-router";
import type { SimulationView } from "../../protocol/generated/SimulationView";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { useRoom, type OpenRoom } from "./RoomContext";
import { SimulationResult } from "./SimulationResult";

interface FinishedSimulation {
    simulation: SimulationView;
    requestedCount: number;
    stepNumber: number;
}

const battleCounts: readonly number[] = [100, 300, 1000];

export function SimulationPanel(): ReactElement {
    const services: ApplicationServices = useServices();
    const { roomID } = useParams<{ roomID: string }>();
    const { connection, model }: OpenRoom = useRoom();
    const [battleCount, setBattleCount]: [number, Dispatch<SetStateAction<number>>] = useState<number>(300);
    const [isRunning, setIsRunning]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const [finishedSimulation, setFinishedSimulation]: [
        FinishedSimulation | null,
        Dispatch<SetStateAction<FinishedSimulation | null>>,
    ] = useState<FinishedSimulation | null>(null);

    async function simulate(): Promise<void> {
        const stepNumber: number = model.table.step_number;
        setIsRunning(true);
        try {
            const simulation: SimulationView = await services.apiClient.post<SimulationView>(
                `/rooms/${roomID}/simulations`,
                { battle_count: battleCount },
            );
            setFinishedSimulation({ simulation, requestedCount: battleCount, stepNumber });
        } catch (error: unknown) {
            connection.showProblem(ApiRequestError.messageOf(error));
        } finally {
            setIsRunning(false);
        }
    }

    return (
        <div className="simulation">
            <p className="hint">
                Plays the battle from this moment many times, with everyone acting automatically. Nothing changes on the
                table. Abilities run by hand are left out, and a clever group does better than this.
            </p>
            <div className="button-row">
                <select
                    aria-label="Number of battles"
                    value={battleCount}
                    onChange={(event: ChangeEvent<HTMLSelectElement>): void =>
                        setBattleCount(Number(event.target.value))
                    }
                >
                    {battleCounts.map((count: number) => (
                        <option key={count} value={count}>
                            {count} battles
                        </option>
                    ))}
                </select>
                <button type="button" disabled={isRunning} onClick={(): void => void simulate()}>
                    {isRunning ? "Simulating…" : "Simulate"}
                </button>
            </div>
            {finishedSimulation !== null && (
                <SimulationResult
                    simulation={finishedSimulation.simulation}
                    requestedCount={finishedSimulation.requestedCount}
                    isOutdated={finishedSimulation.stepNumber !== model.table.step_number}
                />
            )}
        </div>
    );
}
