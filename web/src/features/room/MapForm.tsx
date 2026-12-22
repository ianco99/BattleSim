import { useState, type ChangeEvent, type Dispatch, type ReactElement, type SetStateAction } from "react";
import { useParams } from "react-router";
import type { MapPlacement } from "../../protocol/generated/MapPlacement";
import type { UploadedMap } from "../../protocol/generated/UploadedMap";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";
import { BattlefieldGeometry } from "../battlefield/BattlefieldGeometry";
import { MapCalibration } from "../battlefield/MapCalibration";
import { useRoom, type OpenRoom } from "./RoomContext";

type PlacementField = "left_in_feet" | "top_in_feet" | "width_in_feet" | "height_in_feet";

const labelByField: Record<PlacementField, string> = {
    left_in_feet: "Left (ft)",
    top_in_feet: "Top (ft)",
    width_in_feet: "Width (ft)",
    height_in_feet: "Height (ft)",
};
const placementFields: readonly PlacementField[] = ["left_in_feet", "top_in_feet", "width_in_feet", "height_in_feet"];

export function MapForm(): ReactElement {
    const services: ApplicationServices = useServices();
    const { roomID } = useParams<{ roomID: string }>();
    const { connection, toolStore, model }: OpenRoom = useRoom();
    const [isUploading, setIsUploading]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const mapPlacement: MapPlacement | null = model.table.map_placement;

    async function upload(event: ChangeEvent<HTMLInputElement>): Promise<void> {
        const file: File | undefined = event.target.files?.[0];
        event.target.value = "";
        if (file === undefined)
            return;

        setIsUploading(true);
        try {
            const image: ImageBitmap = await createImageBitmap(file);
            const uploadedMap: UploadedMap = await services.apiClient.upload<UploadedMap>(`/rooms/${roomID}/map`, file);
            await place(
                MapCalibration.covering(
                    uploadedMap.image_id,
                    image.width,
                    image.height,
                    new BattlefieldGeometry(model.table.battlefield),
                ),
            );
        } catch (error: unknown) {
            connection.showProblem(
                error instanceof ApiRequestError ? error.message : "That image could not be opened",
            );
        } finally {
            setIsUploading(false);
        }
    }

    async function place(nextPlacement: MapPlacement): Promise<void> {
        await connection.request({ place_map: { map_placement: nextPlacement } });
    }

    return (
        <div className="map-form">
            <label className="field">
                <span>{isUploading ? "Uploading…" : "Battlemap image (PNG, JPEG or WebP, up to 8 MB)"}</span>
                <input
                    type="file"
                    accept="image/png,image/jpeg,image/webp"
                    disabled={isUploading}
                    onChange={(event: ChangeEvent<HTMLInputElement>): void => void upload(event)}
                />
            </label>
            {mapPlacement !== null && (
                <>
                    <div className="button-row">
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void => toolStore.use({ kind: "calibrate" })}
                        >
                            Line up with the grid
                        </button>
                        <button
                            type="button"
                            className="quiet small"
                            onClick={(): void =>
                                void connection.request({
                                    set_battlefield: {
                                        battlefield: new MapCalibration(mapPlacement).battlefieldInside(
                                            "grid" in model.table.battlefield,
                                        ),
                                    },
                                })
                            }
                        >
                            Size the battlefield to the map
                        </button>
                        <button
                            type="button"
                            className="danger small"
                            onClick={(): void => void connection.request("remove_map")}
                        >
                            Remove map
                        </button>
                    </div>
                    <p className="hint">
                        To line it up, drag a box around one or more squares of the image and say how many they are.
                    </p>
                    <div className="tool-line" key={JSON.stringify(mapPlacement)}>
                        {placementFields.map((field: PlacementField) => (
                            <label key={field} className="field">
                                <span>{labelByField[field]}</span>
                                <input
                                    type="number"
                                    step="any"
                                    defaultValue={Math.round(mapPlacement[field] * 100) / 100}
                                    onBlur={(event: React.FocusEvent<HTMLInputElement>): void => {
                                        const value: number = event.target.valueAsNumber;
                                        const isChanged: boolean =
                                            !Number.isNaN(value) && Math.abs(value - mapPlacement[field]) > 0.005;
                                        if (isChanged)
                                            void place({ ...mapPlacement, [field]: value });
                                    }}
                                />
                            </label>
                        ))}
                    </div>
                </>
            )}
        </div>
    );
}
