import type { ReactElement } from "react";
import type { SpellSummary } from "../../protocol/generated/SpellSummary";

export interface SpellDescriptionProperties {
    spell: SpellSummary;
}

export function SpellDescription(properties: SpellDescriptionProperties): ReactElement {
    const spell: SpellSummary = properties.spell;

    return (
        <div className="spell-description">
            <p className="hint">
                {spell.school}, {spell.casting_time}, {spell.range}, {spell.components}
            </p>
            <p>{spell.description}</p>
            {spell.manual_part !== "" && (
                <p className="hint">
                    <strong>By hand:</strong> {spell.manual_part}
                </p>
            )}
        </div>
    );
}
