import type { ReactElement } from "react";
import { NumberInput } from "../../layout/NumberInput";
import { ToggleButton } from "../../layout/ToggleButton";
import { useStore } from "../../services/useStore";
import { TemplatePlanner, type TemplateKind } from "../battlefield/TemplatePlanner";
import { useRoom, type OpenRoom } from "./RoomContext";
import type { TemplateTool } from "./TableTool";

export interface TemplateOptionsProperties {
    tool: TemplateTool;
}

export function TemplateOptions(properties: TemplateOptionsProperties): ReactElement {
    const { toolStore, model }: OpenRoom = useRoom();
    const tool: TemplateTool = properties.tool;
    const coveredIDs: readonly number[] = useStore(toolStore).preview?.target_ids ?? [];
    const kind: TemplateKind = TemplatePlanner.kindOf(tool.shape);
    const sizeInFeet: number = TemplatePlanner.sizeOf(tool.shape);
    const lineWidthInFeet: number = TemplatePlanner.lineWidthOf(tool.shape);

    function change(nextKind: TemplateKind, nextSizeInFeet: number, nextLineWidthInFeet: number): void {
        toolStore.changeTemplate(tool, TemplatePlanner.createShape(nextKind, nextSizeInFeet, nextLineWidthInFeet));
    }

    return (
        <>
            <div className="button-row">
                {TemplatePlanner.kinds.map((candidate: TemplateKind) => (
                    <ToggleButton
                        key={candidate}
                        label={TemplatePlanner.labelOf(candidate)}
                        isPressed={candidate === kind}
                        onPress={(): void => change(candidate, sizeInFeet, lineWidthInFeet)}
                    />
                ))}
                <label className="inline-field number-field">
                    {TemplatePlanner.labelOfSize(kind)}
                    <NumberInput
                        label={null}
                        value={sizeInFeet}
                        minimum={TemplatePlanner.smallestSizeInFeet}
                        maximum={TemplatePlanner.largestSizeInFeet}
                        onChange={(size: number): void => change(kind, size, lineWidthInFeet)}
                    />
                </label>
                {kind === "line" && (
                    <label className="inline-field number-field">
                        Width (ft)
                        <NumberInput
                            label={null}
                            value={lineWidthInFeet}
                            minimum={TemplatePlanner.smallestSizeInFeet}
                            maximum={TemplatePlanner.largestSizeInFeet}
                            onChange={(width: number): void => change(kind, sizeInFeet, width)}
                        />
                    </label>
                )}
            </div>
            <div className="button-row">
                <span className="hint">{TemplatePlanner.describe(tool)}</span>
                {coveredIDs.length > 0 && (
                    <span>Covers {coveredIDs.map((combatantID: number) => model.nameOf(combatantID)).join(", ")}</span>
                )}
                {tool.placement !== null && coveredIDs.length > 0 && model.isDungeonMaster && (
                    <button
                        type="button"
                        className="small"
                        onClick={(): void => {
                            toolStore.selectTogether(coveredIDs);
                            toolStore.showPanel("combatant");
                        }}
                    >
                        Select {coveredIDs.length === 1 ? "it" : `these ${coveredIDs.length}`}
                    </button>
                )}
            </div>
        </>
    );
}
