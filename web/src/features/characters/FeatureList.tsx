import type { ReactElement } from "react";
import type { CharacterFeature } from "../../protocol/generated/CharacterFeature";

export interface FeatureListProperties {
    features: CharacterFeature[];
}

const longestOpenSummary: number = 260;

export function FeatureList(properties: FeatureListProperties): ReactElement {
    return (
        <section className="card">
            <h2>Features</h2>
            <ul className="feature-list">
                {properties.features.map((feature: CharacterFeature, featureIndex: number) => (
                    <li key={`${featureIndex}-${feature.display_name}`}>
                        <details open={feature.summary.length <= longestOpenSummary}>
                            <summary>
                                <strong>{feature.display_name}</strong>{" "}
                                {feature.is_run_by_hand && <span className="badge">By hand</span>}
                            </summary>
                            {feature.summary}
                        </details>
                        {feature.manual_part !== null && <p className="hint">By hand: {feature.manual_part}</p>}
                    </li>
                ))}
            </ul>
        </section>
    );
}
