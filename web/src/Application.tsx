import type { ReactElement } from "react";
import { Navigate, Route, Routes } from "react-router";
import { SignInPage } from "./features/accounts/SignInPage";
import { CharacterEditorPage } from "./features/characters/CharacterEditorPage";
import { CharacterListPage } from "./features/characters/CharacterListPage";
import { HomebrewEditorPage } from "./features/homebrew/HomebrewEditorPage";
import { HomebrewListPage } from "./features/homebrew/HomebrewListPage";
import { HomePage } from "./features/home/HomePage";
import { LicensePage } from "./features/home/LicensePage";
import { RoomPage } from "./features/room/RoomPage";
import { RoomListPage } from "./features/rooms/RoomListPage";
import { ApplicationLayout } from "./layout/ApplicationLayout";
import { Notice } from "./layout/Notice";
import { useServices } from "./services/ServicesContext";
import type { ApplicationServices } from "./services/ApplicationServices";
import type { SessionState } from "./services/SessionStore";
import { useStore } from "./services/useStore";

export function Application(): ReactElement {
    const services: ApplicationServices = useServices();
    const session: SessionState = useStore(services.sessionStore);

    if (session.status === "restoring")
        return (
            <Notice title="BattleSim" message="Connecting…">
                <p className="hint">When nobody has played for a while, the server needs up to a minute to wake up.</p>
            </Notice>
        );

    if (session.status === "unreachable")
        return (
            <Notice title="BattleSim" message={session.message}>
                <button type="button" onClick={(): void => void services.sessionStore.restore()}>
                    Try again
                </button>
            </Notice>
        );

    if (session.status === "signed_out")
        return (
            <Routes>
                <Route path="/license" element={<LicensePage />} />
                <Route path="/register" element={<SignInPage key="register" isRegistering={true} />} />
                <Route path="*" element={<SignInPage key="sign-in" isRegistering={false} />} />
            </Routes>
        );

    return (
        <Routes>
            <Route element={<ApplicationLayout user={session.user} />}>
                <Route path="/" element={<HomePage />} />
                <Route path="/rooms" element={<RoomListPage />} />
                <Route path="/rooms/:roomID" element={<RoomPage sessionToken={session.sessionToken} />} />
                <Route path="/characters" element={<CharacterListPage />} />
                <Route path="/characters/new" element={<CharacterEditorPage key="new" />} />
                <Route path="/characters/:characterID" element={<CharacterEditorPage />} />
                <Route path="/homebrew" element={<HomebrewListPage />} />
                <Route path="/homebrew/new" element={<HomebrewEditorPage key="new" />} />
                <Route path="/homebrew/:homebrewMonsterID" element={<HomebrewEditorPage />} />
                <Route path="/license" element={<LicensePage />} />
                <Route path="*" element={<Navigate to="/" replace={true} />} />
            </Route>
        </Routes>
    );
}
