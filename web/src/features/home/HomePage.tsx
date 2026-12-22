import type { ReactElement } from "react";
import { Link } from "react-router";

export function HomePage(): ReactElement {
    return (
        <main className="page">
            <h1>BattleSim</h1>
            <section className="card">
                <h2>Rooms</h2>
                <p>Open a room to run a battle, or join one with an invite code.</p>
                <Link className="button" to="/rooms">
                    My rooms
                </Link>
            </section>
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
