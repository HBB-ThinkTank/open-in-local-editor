/* Shared browser-side Native Messaging client. */
"use strict";

const Oile = (() => {
    const api = typeof browser !== "undefined" ? browser : chrome;
    const host = "com.hbb.open_in_local_editor";
    const errors = {
        unsupported_url: "Only local file URLs are supported.",
        invalid_url: "The file URL is invalid.",
        invalid_path: "The file path is invalid or unsupported.",
        unsupported_resolved_path: "The resolved file path is unsupported.",
        extension_not_allowed: "This file type is not enabled in the local configuration.",
        file_unavailable: "The file is missing or inaccessible.",
        not_regular_file: "The selected path is not a regular file.",
        configuration_missing: "The local editor configuration is missing.",
        configuration_invalid: "The local editor configuration is invalid.",
        configurator_unavailable: "The OILE Configurator is missing or inaccessible. Install it next to the native host.",
        configurator_launch_failed: "The native host could not start the OILE Configurator.",
        editor_invalid: "The configured editor is not supported.",
        editor_unavailable: "The configured editor is unavailable.",
        launch_failed: "The native host could not start the editor.",
        unsupported_platform: "The native host does not support this platform yet.",
        unsupported_version: "The native host protocol version is unsupported.",
        invalid_request: "The native host rejected the request."
    };

    function isLocalFile(url) {
        // Preserve the original URL; the native host performs authoritative validation.
        return typeof url === "string" && /^file:\/\/\/[^/]/i.test(url);
    }

    async function send(operation) {
        // A one-shot message launches the host only when explicitly requested.
        try {
            const response = await api.runtime.sendNativeMessage(host, {version: 1, operation});
            if (!response || response.version !== 1 || typeof response.ok !== "boolean" ||
                typeof response.code !== "string") {
                return {ok: false, message: "Invalid response from the native host."};
            }
            // Each operation has its own success code; never confuse editor and settings launches.
            const expected = {
                ping: {code: "pong", message: "Native host connection successful."},
                open: {code: "launched", message: "Editor launch requested."},
                configure: {code: "configurator_launched", message: "OILE Configurator launch requested."}
            }[operation.type];
            if (response.ok && expected && response.code === expected.code) {
                return {ok: true, message: expected.message};
            }
            return {ok: false, message: errors[response.code] || "Unexpected native host response."};
        } catch {
            // Avoid displaying raw errors that may contain private local paths.
            return {ok: false, message: "Cannot communicate with the native host. Check its registration and browser permissions."};
        }
    }

    async function open(url) {
        // Never send remote URLs or arbitrary commands to the native host.
        if (!isLocalFile(url)) {
            return {ok: false, message: "Open a local file first. Check file URL access in the browser settings."};
        }
        return send({type: "open", url});
    }

    async function ping() {
        // The connection test cannot launch an editor.
        return send({type: "ping"});
    }

    async function configure() {
        // Settings are local: no tab URL, executable path or arguments are sent.
        return send({type: "configure"});
    }

    return {api, isLocalFile, open, ping, configure};
})();
