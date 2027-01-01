/* Shared toolbar popup. */
"use strict";

const openButton = document.getElementById("open");
const pingButton = document.getElementById("ping");
const settingsButton = document.getElementById("settings");
const status = document.getElementById("status");

async function run(operation) {
    // Prevent duplicate requests while an operation is pending.
    openButton.disabled = true;
    pingButton.disabled = true;
    settingsButton.disabled = true;
    status.textContent = "Please wait…";
    try {
        const result = await operation();
        status.textContent = result.message;
        status.dataset.state = result.ok ? "success" : "error";
    } catch {
        status.textContent = "The browser could not complete the request.";
        status.dataset.state = "error";
    } finally {
        openButton.disabled = false;
        pingButton.disabled = false;
        settingsButton.disabled = false;
    }
}

openButton.addEventListener("click", () => {
    // Resolve the current tab only after the user's explicit toolbar action.
    run(async () => {
        const [tab] = await Oile.api.tabs.query({active: true, currentWindow: true});
        return Oile.open(tab?.url);
    });
});

pingButton.addEventListener("click", () => {
    // Check Native Messaging independently of the current page.
    run(Oile.ping);
});

settingsButton.addEventListener("click", () => {
    // Open the local settings window independently of the current page.
    run(Oile.configure);
});
