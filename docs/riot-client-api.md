# Riot client API reference (unofficial)

The internal API the Riot Client and VALORANT use, which AccountSwitcher Lite reads ranks from. Riot doesn't document
or support it for other apps, and can change it at any time.

Summarised from [techchrism/valorant-api-docs](https://github.com/techchrism/valorant-api-docs) (MIT, copyright 2021
Techdoodle), last updated April 2024, so some paths may be out of date. Full request and response types are at
<https://valapidocs.techchrism.me>.

## Hosts

| Host | Address | Sign-in |
|---|---|---|
| local | `https://127.0.0.1:{port}/` | Port and password from the Riot Client's lockfile |
| pd | `https://pd.{shard}.a.pvp.net/` | The signed-in player's tokens |
| shared | `https://shared.{shard}.a.pvp.net/` | The signed-in player's tokens |
| glz | `https://glz-{region}-1.{shard}.a.pvp.net/` | The signed-in player's tokens |

`{puuid}` is a player's id.

## What AccountSwitcher Lite uses now

- local: `entitlements/v1/token`, `riotclient/region-locale`, `product-session/v1/external-sessions`,
  `rso-auth/v1/authorization/userinfo`
- shared: `content-service/v3/content` (which act is current)
- pd: `mmr/v1/players/{puuid}/competitiveupdates` (rank and RR)
- pd: `mmr/v1/players/{puuid}` (peak rank), `store/v3/storefront/{puuid}` and `store/v1/wallet/{puuid}` (shop)
- League client on this PC: `/lol-summoner/v1/current-summoner`, `/riotclient/region-locale`,
  `/lol-ranked/v1/ranked-stats/{puuid}`. These aren't in the tables below.

## Peak rank

`GET pd mmr/v1/players/{puuid}` has `QueueSkills.competitive.SeasonalInfoBySeasonID`: for each act, `CompetitiveTier`
(rank at the end), `RankedRating`, `NumberOfWins`, `NumberOfGames` and `WinsByTier` (wins at each tier number). The peak
is the highest tier across all acts. Acts before Episode 5 had no Ascendant, so their tiers 21-24 (Immortal 1 to
Radiant) are today's 24-27.

## Shop

`POST pd store/v3/storefront/{puuid}` with the body `{}`. It replaced the `GET store/v2/storefront/{puuid}` listed below,
which newer community projects say now returns 404. `SkinsPanelLayout` has the daily offers and `BonusStore` the Night
Market. It only works for the signed-in player. The docs list no call for buying.

## Player card

`GET pd personalization/v2/players/{puuid}/playerloadout` has `Identity.PlayerCardID`, `PlayerTitleID` and
`AccountLevel`. It only works for the signed-in player. Riot gives only the card's id; the community site
<https://valorant-api.com> has the picture: `https://media.valorant-api.com/playercards/{id}/smallart.png`.

## All endpoints

Anything other than GET usually changes something on the account or in the game.

### Player data (ranks, matches, loadout)

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Account XP | GET | pd | `account-xp/v1/players/{puuid}` | Get the account level, XP, and XP history for the current player. This endpoint only works with the authenticated player's PUUID. |
| Competitive Updates | GET | pd | `mmr/v1/players/{puuid}/competitiveupdates` | Get recent games and how they changed ranking |
| Config | GET | pd | `v1/config/{region}` | Get the config for the given player |
| Fetch Content | GET | shared | `content-service/v3/content` | Get a list of seasons, acts, and events |
| Leaderboard | GET | pd | `mmr/v1/leaderboards/affinity/na/queue/competitive/season/{season id}` | Get the leaderboard for a given season |
| Match Details | GET | pd | `match-details/v1/matches/{matchID}` | Get the details of a match after it ends |
| Match History | GET | pd | `match-history/v1/history/{puuid}` | Get the match history for the given player |
| Name Service | PUT | pd | `name-service/v2/players` | Get a player's name and tagline by their PUUID. Supports retrieving multiple players in one request. |
| Penalties | GET | pd | `restrictions/v3/penalties` | Get the matchmaking penalties for the given player |
| Player Loadout | GET | pd | `personalization/v2/players/{puuid}/playerloadout` | Get the player's current loadout. Only works for your own PUUID. |
| Player MMR | GET | pd | `mmr/v1/players/{puuid}` | Get a player's MMR and history |
| Set Player Loadout | PUT | pd | `personalization/v2/players/{puuid}/playerloadout` | Set the player's current loadout. |

### Store

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Owned Items | GET | pd | `store/v1/entitlements/{puuid}/{ItemTypeID}` |  |
| Prices | GET | pd | `store/v1/offers/` | Get the current store prices for all items |
| Storefront | GET | pd | `store/v2/storefront/{puuid}` | Get the currently available items in the store |
| Wallet | GET | pd | `store/v1/wallet/{puuid}` | Get the current wallet balance for the user |

### Contracts and battle pass

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Activate Contract | POST | pd | `contracts/v1/contracts/{puuid}/special/{contract id}` | Activate a specific contract by ID |
| Contracts | GET | pd | `contracts/v1/contracts/{puuid}` | Get contract details including agents, battlepass, missions, and recent games |
| Item Upgrades | GET | pd | `contract-definitions/v3/item-upgrades` | Get details for item upgrades |

### Current game

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Current Game Loadouts | GET | glz | `core-game/v1/matches/{current game match id}/loadouts` | Get the current game loadout info for all players in the match |
| Current Game Match | GET | glz | `core-game/v1/matches/{current game match id}` | Get the current game match info |
| Current Game Player | GET | glz | `core-game/v1/players/{puuid}` | Get the current game match ID for the provided player |
| Current Game Quit | POST | glz | `core-game/v1/players/{puuid}/disassociate/{current game match id}` | Quits the current game |

### Agent select

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Lock Character | POST | glz | `pregame/v1/matches/{pre-game match id}/lock/{agent id}` |  |
| Pre-Game Loadouts | GET | glz | `pregame/v1/matches/{pre-game match id}/loadouts` | Get Pre-Game loadout data |
| Pre-Game Match | GET | glz | `pregame/v1/matches/{pre-game match id}` | Get Pre-Game match data |
| Pre-Game Player | GET | glz | `pregame/v1/players/{puuid}` | Get the pre-game match ID for the provided player |
| Pre-Game Quit | POST | glz | `pregame/v1/matches/{pre-game match id}/quit` | Quit the pre-game lobby |
| Select Character | POST | glz | `pregame/v1/matches/{pre-game match id}/select/{agent id}` |  |

### Party

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Change Queue | POST | glz | `parties/v1/parties/{party id}/queue` | Change the queue for the party |
| Custom Game Configs | GET | glz | `parties/v1/parties/customgameconfigs` | Get information about the available gamemodes, maps, queues, and gamepods |
| Enter Matchmaking Queue | POST | glz | `parties/v1/parties/{party id}/matchmaking/join` | Enter the matchmaking queue for the party |
| Leave Matchmaking Queue | POST | glz | `parties/v1/parties/{party id}/matchmaking/leave` | Leave the matchmaking queue for the party |
| Party | GET | glz | `parties/v1/parties/{party id}` | Get the party information for the given party ID |
| Party Chat Token | GET | glz | `/parties/v1/parties/{party id}/muctoken` | Get the party chat token |
| Party Decline | POST | glz | `parties/v1/parties/{party id}/request/{request id}/decline` | Decline a party invite request |
| Party Disable Code | DELETE | glz | `parties/v1/parties/{party id}/invitecode` | Disable the party invite code |
| Party Generate Code | POST | glz | `parties/v1/parties/{party id}/invitecode` | Generate a party invite code |
| Party Invite | POST | glz | `parties/v1/parties/{party id}/invites/name/{name}/tag/{tagline}` | Invite a player to the party by name and tagline |
| Party Join By Code | POST | glz | `parties/v1/players/joinbycode/{code}` | Join a party using an invite code |
| Party Player | GET | glz | `parties/v1/players/{puuid}` | Get the party information for the given player |
| Party Remove Player | DELETE | glz | `parties/v1/players/{puuid}` | Remove a player from the current party |
| Party Request | POST | glz | `parties/v1/parties/{party id}/request` | Requests to join the specified party ID |
| Party Set Member Ready | POST | glz | `parties/v1/parties/{party id}/members/{puuid}/setReady` | Set the ready status of a player in the current party |
| Party Voice Token | GET | glz | `/parties/v1/parties/{party id}/voicetoken` | Get the party voice token |
| Refresh Competitive Tier | POST | glz | `parties/v1/parties/{party id}/members/{puuid}/refreshCompetitiveTier` | Refresh the competitive tier of the specified player |
| Refresh Pings | POST | glz | `parties/v1/parties/{party id}/members/{puuid}/refreshPings` | Refresh the pings of the specified player |
| Refresh Player Identity | POST | glz | `parties/v1/parties/{party id}/members/{puuid}/refreshPlayerIdentity` | Refresh the identity of the specified player |
| Set Custom Game Settings | POST | glz | `parties/v1/parties/{party id}/customgamesettings` | Changes the settings for a custom game |
| Set Party Accessibility | POST | glz | `parties/v1/parties/{party id}/accessibility` | Set the accessibility of the party |
| Start Custom Game | POST | glz | `parties/v1/parties/{party id}/startcustomgame` | Start a custom game |

### Riot Client on this PC

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Account Alias | GET | local | `player-account/aliases/v1/active` | Gets the player username and tagline |
| Chat Session | GET | local | `chat/v1/session` | Get the current session including player name and PUUID |
| Client Region | GET | local | `riotclient/region-locale` | Gets info about the region and locale from the Riot client |
| Entitlements Token | GET | local | `entitlements/v1/token` | The signed-in player's tokens and player id |
| Friend Requests | GET | local | `chat/v4/friendrequests` | Get a list of friend requests |
| Friends | GET | local | `chat/v4/friends` | Get a list of friends |
| Local Help | GET | local | `help` | Get help for the local client |
| Local Swagger Docs | GET | local | `swagger/v3/openapi.json` | Fetches json Swagger docs for local endpoints. Can be imported into Swagger or Insomnia. |
| Presence | GET | local | `chat/v4/presences` | Online friends and their activity (yours included), with card, level and rank for VALORANT players |
| Remove Friend Request | DELETE | local | `chat/v4/friendrequests` | Removes an outgoing friend request |
| RSO User Info | GET | local | `rso-auth/v1/authorization/userinfo` | Get RSO user info |
| Send Friend Request | POST | local | `chat/v4/friendrequests` | Sends a friend request to a player. Can be used in conjunction with [GET Friend Requests] and [DELETE Remove Friend Request] to determine a player's PUUID from their game name. |
| Sessions | GET | local | `product-session/v1/external-sessions` |  |
| Settings | GET | local | `player-preferences/v1/data-json/Ares.PlayerSettings` | Get a list of client settings |

### Chat on this PC

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| All Chat Info | GET | local | `chat/v6/conversations` | Get information about all active conversations |
| Chat History | GET | local | `chat/v6/messages` | Get chat history for all conversations or a specific conversation if the cid is provided |
| Chat Participants | GET | local | `chat/v5/participants` | Get information about the participants of all active conversations or a specific conversation if a cid is provided |
| Current Game Chat Info | GET | local | `chat/v6/conversations/ares-coregame` | Get information about the current game chat |
| Party Chat Info | GET | local | `chat/v6/conversations/ares-parties` | Get information about the party chat |
| Pre-Game Chat Info | GET | local | `chat/v6/conversations/ares-pregame` | Get information about the pre-game chat |
| Send Chat | POST | local | `chat/v6/messages` | Send a message to the specified group |

### Sign-in

| Name | Method | Host | Path | What it does |
|---|---|---|---|---|
| Auth Cookies | POST | other | `https://auth.riotgames.com/api/v1/authorization` | Prepare cookies for auth request |
| Auth Request | PUT | other | `https://auth.riotgames.com/api/v1/authorization` |  |
| Cookie Reauth | GET | other | `https://auth.riotgames.com/authorize` |  |
| Entitlement | POST | other | `https://entitlements.auth.riotgames.com/api/token/v1` | Get entitlement for remote requests with a token |
| Multi-Factor Authentication | PUT | other | `https://auth.riotgames.com/api/v1/authorization` | Submits a multi-factor authentication code for login |
| PAS Token | GET | other | `https://riot-geo.pas.si.riotgames.com/pas/v1/service/chat` | Get a PAS token using the auth token. The PAS token is a JWT that contains the affinity for the XMPP server. |
| Player Info | GET | other | `https://auth.riotgames.com/userinfo` | Get the PUUID and other info from a token |
| Riot Client Config | GET | other | `https://clientconfig.rpg.riotgames.com/api/v1/config/player` | Gets the config file used by the Riot Client. This includes a ton of info, most of it undocumented. |
| Riot Geo | PUT | other | `https://riot-geo.pas.si.riotgames.com/pas/v1/product/valorant` | Get the region for a given ID token and auth token. The ID token and auth token can be obtained from [PUT Cookie Reauth] |
