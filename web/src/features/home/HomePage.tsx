import type { ReactElement } from "react";
import { Link } from "react-router";

export function HomePage(): ReactElement {
    return (
        <main className="page">
            <h1>BattleSim</h1>
            <section className="card">
                <h2>Characters</h2>
                <p>Create the characters you bring to a battle.</p>
                <Link className="button" to="/characters">
                    My characters
                </Link>
            </section>
        </main>
    );
}
