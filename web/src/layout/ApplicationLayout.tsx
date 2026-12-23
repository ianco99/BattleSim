import type { ReactElement } from "react";
import { NavLink, Outlet } from "react-router";
import type { UserAccount } from "../protocol/generated/UserAccount";
import type { ApplicationServices } from "../services/ApplicationServices";
import { useServices } from "../services/ServicesContext";

export interface ApplicationLayoutProperties {
    user: UserAccount;
}

export function ApplicationLayout(properties: ApplicationLayoutProperties): ReactElement {
    const services: ApplicationServices = useServices();

    return (
        <div className="application">
            <header className="application-header">
                <NavLink to="/" className="application-title">
                    BattleSim
                </NavLink>
                <nav>
                    <NavLink to="/rooms">Rooms</NavLink>
                    <NavLink to="/characters">Characters</NavLink>
                    <NavLink to="/homebrew">My monsters</NavLink>
                    <NavLink to="/license">License</NavLink>
                </nav>
                <div className="application-user">
                    <span>{properties.user.username}</span>
                    <button
                        type="button"
                        className="quiet"
                        onClick={(): void => void services.sessionStore.signOut()}
                    >
                        Sign out
                    </button>
                </div>
            </header>
            <Outlet />
        </div>
    );
}
