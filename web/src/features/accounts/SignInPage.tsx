import { useState, type Dispatch, type FormEvent, type ReactElement, type SetStateAction } from "react";
import { Link } from "react-router";
import { ErrorMessage } from "../../layout/ErrorMessage";
import type { Credentials } from "../../protocol/generated/Credentials";
import { ApiRequestError } from "../../services/ApiRequestError";
import type { ApplicationServices } from "../../services/ApplicationServices";
import { useServices } from "../../services/ServicesContext";

export interface SignInPageProperties {
    isRegistering: boolean;
}

export function SignInPage(properties: SignInPageProperties): ReactElement {
    const services: ApplicationServices = useServices();
    const [username, setUsername]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [password, setPassword]: [string, Dispatch<SetStateAction<string>>] = useState<string>("");
    const [isSending, setIsSending]: [boolean, Dispatch<SetStateAction<boolean>>] = useState<boolean>(false);
    const [errorMessage, setErrorMessage]: [string | null, Dispatch<SetStateAction<string | null>>] = useState<
        string | null
    >(null);

    const title: string = properties.isRegistering ? "Create an account" : "Sign in";

    async function submit(event: FormEvent<HTMLFormElement>): Promise<void> {
        event.preventDefault();
        const credentials: Credentials = { username, password };
        setIsSending(true);
        setErrorMessage(null);
        try {
            if (properties.isRegistering)
                await services.sessionStore.register(credentials);
            else
                await services.sessionStore.signIn(credentials);
        } catch (error: unknown) {
            setErrorMessage(ApiRequestError.messageOf(error));
            setIsSending(false);
        }
    }

    return (
        <main className="sign-in">
            <h1>BattleSim</h1>
            <form className="card" onSubmit={(event: FormEvent<HTMLFormElement>): void => void submit(event)}>
                <h2>{title}</h2>
                <label className="field">
                    <span>Username</span>
                    <input
                        name="username"
                        autoComplete="username"
                        required={true}
                        value={username}
                        onChange={(event): void => setUsername(event.target.value)}
                    />
                </label>
                <label className="field">
                    <span>Password</span>
                    <input
                        name="password"
                        type="password"
                        autoComplete={properties.isRegistering ? "new-password" : "current-password"}
                        required={true}
                        value={password}
                        onChange={(event): void => setPassword(event.target.value)}
                    />
                </label>
                {properties.isRegistering && (
                    <p className="hint">
                        There is no email, so a forgotten password cannot be recovered. Use 8 characters or more.
                    </p>
                )}
                <ErrorMessage message={errorMessage} />
                <button type="submit" disabled={isSending}>
                    {title}
                </button>
            </form>
            {properties.isRegistering ? (
                <Link to="/">I already have an account</Link>
            ) : (
                <Link to="/register">Create an account</Link>
            )}
            <Link to="/license" className="hint">
                License
            </Link>
        </main>
    );
}
