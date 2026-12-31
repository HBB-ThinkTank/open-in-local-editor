/* Shared context menu and toolbar feedback. */
"use strict";

const menuId = "open-in-local-editor";

Oile.api.runtime.onInstalled.addListener(() => {
    // Replace our menu on extension installation or update.
    chrome.contextMenus.removeAll(() => {
        chrome.contextMenus.create({
            id: menuId,
            title: "Open in Local Editor",
            contexts: ["page", "selection", "link", "image", "video", "audio"],
            documentUrlPatterns: ["file:///*"]
        }, () => {
            // Read lastError to avoid an unhandled browser callback error.
            if (chrome.runtime.lastError) {
                console.warn("Could not create the local editor context menu.");
            }
        });
    });
});

Oile.api.contextMenus.onClicked.addListener(async (info, tab) => {
    // Always open the top-level document, never a link or embedded frame target.
    if (info.menuItemId !== menuId || !tab || !Number.isInteger(tab.id)) {
        return;
    }
    const result = await Oile.open(tab.url);
    // Keep feedback local to the originating tab and avoid extra permissions.
    try {
        await Oile.api.action.setBadgeText({tabId: tab.id, text: result.ok ? "OK" : "!"});
        await Oile.api.action.setBadgeBackgroundColor({tabId: tab.id, color: result.ok ? "#24743c" : "#b42318"});
        await Oile.api.action.setTitle({tabId: tab.id, title: result.message});
    } catch {
        // The tab may have closed while the host was responding.
    }
});
