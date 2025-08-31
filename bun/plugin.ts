import { plugin } from "bun";
import type { Stack } from "./pkg/stock_rs";

await plugin({
    name: ".st loader",
    async setup(build) {
        const stock = await import("./pkg/stock_rs");

        build.module("stack", () => ({
            exports: {
                default: stock.Stack,
            },
            loader: "object",
        }));

        build.onLoad(
            {
                filter: /\.st$/,
            },
            async ({ path }) => {
                let code = await Bun.file(path).text();
                let program = stock.parse(code, path);
                let obj: Record<string, (stack: Stack) => void> = {};
                program.functions.forEach(func => {
                    obj[func] = (stack: Stack) => {
                        program.call(func, stack);
                    }
                });

                return { exports: obj, loader: "object" }
            },
        );
    },
});
