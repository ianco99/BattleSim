import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import { ContentSecurityPolicyPlugin } from "./ContentSecurityPolicyPlugin";

export default defineConfig({
    base: "/BattleSim/",
    plugins: [react(), new ContentSecurityPolicyPlugin()],
});
