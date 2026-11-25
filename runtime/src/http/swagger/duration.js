const requestTiming = () => ({
    statePlugins: {
        spec: {
            wrapActions: {
                executeRequest: (execute) => (request) => {
                    if (typeof request.fetch !== "function") return execute(request);

                    const fetch = async (...args) => {
                        const start = performance.now();
                        try {
                            return await request.fetch(...args);
                        } catch (error) {
                            if (error.response) {
                                error.response.duration = Math.max(0.01, performance.now() - start);
                            }
                            throw error;
                        }
                    };
                    return execute({ ...request, fetch });
                }
            }
        }
    }
});

const observeDurations = () => {
    const renderDurations = () => {
        for (const heading of document.querySelectorAll(".live-responses-table h5")) {
            if (heading.textContent !== "Request duration") continue;
            const value = heading.nextElementSibling;
            const match = value?.textContent.match(/^([\d.]+) ms$/);
            if (!match) continue;
            const milliseconds = Number(match[1]);
            if (milliseconds >= 60000) {
                const minutes = Math.floor(milliseconds / 60000);
                const seconds = Math.floor((milliseconds % 60000) / 1000);
                value.textContent = `${minutes} min ${seconds} s`;
            } else if (milliseconds >= 1000) {
                value.textContent = `${(milliseconds / 1000).toFixed(2)} s`;
            } else if (!Number.isInteger(milliseconds)) {
                const formatted = milliseconds.toFixed(2) + " ms";
                if (value.textContent !== formatted) value.textContent = formatted;
            }
        }
    };
    renderDurations();
    new MutationObserver(renderDurations).observe(document.getElementById("swagger-ui"), {
        childList: true, subtree: true, characterData: true
    });
};
