# Workshop browser feasibility — 2026-12-04

Research only. No account login, subscription, download, installation or activation was performed.

## Search and display

A public Uptime Workshop search can be opened in the user's browser/Steam client. Existing Tools code already retrieves details/previews for known Workshop IDs; that is not a full search API. An integrated catalog with title/preview/tags and installed-state matching is technically feasible, but its source needs to be selected deliberately.

Valve documents [IPublishedFileService/QueryFiles](https://partner.steamgames.com/doc/webapi/IPublishedFileService#QueryFiles) with search text, tags, app IDs and pagination; it requires a Web API user authentication key. Do not promise anonymous keyless access based on the known-ID preview endpoint. This review did not use a key or verify a live Uptime search response. A Steam Community browse request was not accessible through the research tool, so no successful HTML integration is claimed. Scraping that UI would also be a fragile application contract.

## Subscription and installation

Valve's [ISteamUGC SubscribeItem](https://partner.steamgames.com/doc/api/ISteamUGC#SubscribeItem) subscribes and schedules automatic download/installation. [DownloadItem](https://partner.steamgames.com/doc/api/ISteamUGC#DownloadItem) additionally exposes download requests; subscription and one-off downloads are distinct. These APIs require an initialized Steam client/app context. [SteamAPI_Init](https://partner.steamgames.com/doc/api/steam_api#SteamAPI_Init) documents the running client, app ID, same OS-user context and account ownership requirements. QueryAllUGCRequest also has current-app restrictions.

Tools is an independent third-party executable. The existence of these SDK functions is not proof that arbitrary Uptime subscriptions/downloads are supported from Tools. A direct in-app installation feature needs an agreed supported Steam/app integration with the game developer, native runtime tests, asynchronous progress and explicit user actions. No Steam runtime DLLs are bundled or account/session data accessed in this research.

## Suggested staged implementation

1. Browser/catalog with search and details from an agreed supported source; match installed IDs from existing local discovery.
2. Open the selected item's official Workshop page, letting Steam handle the user's subscription/download.
3. Refresh local discovery after installation. Adding that mod to a selected snapshot remains the existing separate validated action.
4. Add direct Subscribe/Install only after the Steam integration has been demonstrated for this standalone application. Workshop download completion must never silently register a mod in player saves.

The practical first step is the read-only browser plus Open in Steam/Workshop, rather than a misleading Install button without an authenticated and supported installation path. This is secondary to the unified editor preview.
