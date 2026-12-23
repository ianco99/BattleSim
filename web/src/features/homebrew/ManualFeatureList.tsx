import type { ReactElement } from "react";
import type { ManualFeature } from "../../protocol/generated/ManualFeature";

export interface ManualFeatureListProperties {
    features: readonly ManualFeature[];
}

export function ManualFeatureList(properties: ManualFeatureListProperties): ReactElement | null {
    if (properties.features.length === 0)
        return null;

    return (
        <section className="card">
            <h2>Notes for the DM</h2>
            <ul className="feature-list">
                {properties.features.map((feature: ManualFeature, featureIndex: number) => (
                    <li key={`${featureIndex}-${feature.display_name}`}>
                        <strong>{feature.display_name}</strong> {feature.summary}
                    </li>
                ))}
            </ul>
        </section>
    );
}
