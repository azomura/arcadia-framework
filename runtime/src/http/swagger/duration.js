const formatTiming = (milliseconds) => {
    if (milliseconds >= 60000) return (milliseconds / 60000).toFixed(2) + " min";
    if (milliseconds >= 1000) return (milliseconds / 1000).toFixed(2) + " s";
    return milliseconds.toFixed(2) + " ms";
};

const measureRequest = (fetch) => async (request) => {
    const started = performance.now();
    let networkStarted;
    let resourceUrl;
    const send = request.userFetch || window.fetch.bind(window);
    const userFetch = (url, options) => {
        resourceUrl = new URL(url, document.baseURI);
        resourceUrl.hash = "";
        networkStarted = performance.now();
        return send(url, options);
    };
    const record = (response) => {
        const finished = performance.now();
        response.arcadiaSwaggerDuration = finished - started;
        if (resourceUrl) {
            const entries = performance.getEntriesByName(resourceUrl.href, "resource")
                .filter((entry) => entry.initiatorType === "fetch"
                    && entry.startTime >= networkStarted
                    && entry.responseEnd <= finished);
            if (entries.length === 1) response.arcadiaNetworkDuration = entries[0].duration;
        }
    };
    try {
        const response = await fetch({ ...request, userFetch });
        record(response);
        return response;
    } catch (error) {
        if (error.response) record(error.response);
        throw error;
    }
};

const requestTiming = () => ({
    statePlugins: {
        spec: {
            wrapActions: {
                executeRequest: (execute) => (request) => {
                    if (typeof request.fetch !== "function") return execute(request);
                    const fetch = measureRequest(request.fetch);
                    fetch.withCredentials = request.fetch.withCredentials;
                    return execute({ ...request, fetch });
                }
            }
        }
    },
    wrapComponents: {
        liveResponse: (Original, { React }) => (props) => {
            const element = React.createElement;
            const network = props.response.get("arcadiaNetworkDuration");
            const execution = props.response.get("duration")
                ?? props.response.get("arcadiaSwaggerDuration");
            if (!props.displayRequestDuration || !Number.isFinite(execution)) {
                return element(Original, props);
            }
            const time = (label, value) => element("div", null,
                element("h5", null, label),
                element("pre", { className: "microlight" }, formatTiming(value)));
            return element(React.Fragment, null,
                element(Original, { ...props, displayRequestDuration: false }),
                Number.isFinite(network) && time("Request duration", network),
                time("Swagger execution time", execution));
        }
    }
});
