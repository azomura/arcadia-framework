import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { runInNewContext } from "node:vm";

const source = readFileSync(new URL("../../../src/http/swagger/duration.js", import.meta.url), "utf8");

function harness(entries, clockValues = [0, 5, 107]) {
    const send = async () => ({ ok: true });
    const plugin = runInNewContext(source + "\nrequestTiming()", {
        URL,
        document: { baseURI: "https://api.example/docs/" },
        window: { fetch: send },
        performance: {
            now: () => clockValues.shift(),
            getEntriesByName(url, type) {
                assert.equal(url, "https://api.example/channels");
                assert.equal(type, "resource");
                return entries;
            }
        }
    });
    const execute = plugin.statePlugins.spec.wrapActions.executeRequest((request) => request.fetch);
    return { execute, plugin };
}

test("uses the complete browser resource timing for successful and failing responses", async () => {
    const entry = { initiatorType: "fetch", startTime: 6, responseEnd: 18.5, duration: 12.5 };
    const { execute } = harness([entry]);
    const fetch = async ({ userFetch }) => {
        await userFetch("/channels", {});
        return { duration: 99 };
    };
    fetch.withCredentials = true;
    const request = execute({ fetch });
    assert.equal(request.withCredentials, true);
    const response = await request({});
    assert.equal(response.duration, 99);
    assert.equal(response.arcadiaNetworkDuration, 12.5);

    const failed = harness([entry]).execute({
        fetch: async ({ userFetch }) => {
            await userFetch("/channels", {});
            throw Object.assign(new Error("Bad request"), { response: { status: 400 } });
        }
    });
    await assert.rejects(failed({}), (error) => {
        assert.equal(error.response.status, 400);
        assert.equal(error.response.arcadiaNetworkDuration, 12.5);
        assert.equal(error.response.arcadiaSwaggerDuration, 107);
        return true;
    });
});

test("omits network timing if multiple requests match the same response", async () => {
    const { execute } = harness([
        { initiatorType: "fetch", startTime: 7, responseEnd: 20, duration: 13 },
        { initiatorType: "fetch", startTime: 8, responseEnd: 21, duration: 13 }
    ]);
    const request = execute({
        fetch: async ({ userFetch }) => {
            await userFetch("/channels", {});
            return {};
        }
    });
    const response = await request({});
    assert.equal(response.arcadiaNetworkDuration, undefined);
    assert.equal(response.arcadiaSwaggerDuration, 107);
});

test("renders network and Swagger timings separately with adaptive units", () => {
    const { plugin } = harness([]);
    const React = {
        Fragment: Symbol("fragment"),
        createElement: (type, props, ...children) => ({ type, props, children })
    };
    const Original = () => {};
    const wrap = plugin.wrapComponents.liveResponse(Original, { React });
    const props = {
        response: new Map([["arcadiaNetworkDuration", 12.5], ["duration", 61500]]),
        displayRequestDuration: true
    };
    const result = wrap(props);
    assert.equal(result.children[0].props.displayRequestDuration, false);
    assert.equal(result.children[1].children[0].children[0], "Request duration");
    assert.equal(result.children[1].children[1].children[0], "12.50 ms");
    assert.equal(result.children[2].children[0].children[0], "Swagger execution time");
    assert.equal(result.children[2].children[1].children[0], "1.02 min");
    assert.equal(wrap({ ...props, displayRequestDuration: false }).type, Original);
});
