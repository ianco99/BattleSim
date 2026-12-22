import { createContext, useContext, type Context } from "react";
import type { ApplicationServices } from "./ApplicationServices";

export const ServicesContext: Context<ApplicationServices | null> = createContext<ApplicationServices | null>(null);

export function useServices(): ApplicationServices {
    const services: ApplicationServices | null = useContext(ServicesContext);
    if (services === null)
        throw new Error("ServicesContext has no ApplicationServices");
    return services;
}
