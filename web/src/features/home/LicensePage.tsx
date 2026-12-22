import type { ReactElement } from "react";
import { Link } from "react-router";

export function LicensePage(): ReactElement {
    return (
        <main className="page license">
            <h1>License</h1>
            <p>
                This work includes material from the System Reference Document 5.1 (&ldquo;SRD 5.1&rdquo;) by Wizards of
                the Coast LLC, available at{" "}
                <a href="https://dnd.wizards.com/resources/systems-reference-document">
                    https://dnd.wizards.com/resources/systems-reference-document
                </a>
                . The SRD 5.1 is licensed under the Creative Commons Attribution 4.0 International License, available at{" "}
                <a href="https://creativecommons.org/licenses/by/4.0/legalcode">
                    https://creativecommons.org/licenses/by/4.0/legalcode
                </a>
                .
            </p>
            <p>
                This work includes material from the System Reference Document 5.2 (&ldquo;SRD 5.2&rdquo;) by Wizards of
                the Coast LLC, available at{" "}
                <a href="https://www.dndbeyond.com/srd">https://www.dndbeyond.com/srd</a>. The SRD 5.2 is licensed under
                the Creative Commons Attribution 4.0 International License, available at{" "}
                <a href="https://creativecommons.org/licenses/by/4.0/legalcode">
                    https://creativecommons.org/licenses/by/4.0/legalcode
                </a>
                .
            </p>
            <p>
                The rules were turned into data for this simulator: texts are shortened or rearranged, and effects are
                expressed as numbers the engine can apply. Part of that data was prepared with the help of the{" "}
                <a href="https://github.com/5e-bits/5e-database">5e-database</a> project (MIT License).
            </p>
            <p>BattleSim is not affiliated with, endorsed or sponsored by Wizards of the Coast.</p>
            <Link to="/">Back</Link>
        </main>
    );
}
