<!--
Google Play release notes for the Android app. Write it in the change that bumps the version:
a `## <version>` section with one `### <locale>` per Play language (zh-Hant, published as zh-TW;
en-US), listing what Android users notice, each under 500 characters (Play's limit;
tools/play-submit.py cuts longer notes at the last whole line). tools/play-submit.py reads the
released version's section; a version without one gets the PRs' "What's New: Android" bullets,
else a generic "Bug fixes and improvements" line. Delete old sections.
-->

## 2.49.0

### zh-Hant
- Bot 的 Agent 卡片新增 OmniRoute：可以選擇不啟用、立即使用，或在帳戶額度用完後才使用這台電腦上的本機閘道。
- 閘道的金鑰只留在電腦上；手機顯示金鑰是否已儲存、OmniRoute 是否在執行，以及它是否接受了金鑰。
- 只有 Claude Code、Codex 和 OpenCode 可以經過 OmniRoute；換成其他代理程式會自動關閉這條路徑。
- 你的服務現在直接在 Codync 內開啟：可在上方選用 Codync 的登入或服務自己的帳戶，也可以改用瀏覽器開啟。位於電腦 127.0.0.1 的服務會標示出來，並在電腦上開啟。

### en-US
- A bot's Agent card now offers OmniRoute, the gateway on your computer: off, from the first turn, or only after your account reaches its limit.
- The gateway's key stays on the computer; your phone shows whether it is saved, whether OmniRoute is running and whether it accepted the key.
- Only Claude Code, Codex and OpenCode can go through it; changing to another agent turns the route off.
- Your own services now open inside Codync: choose Codync's session or the service's own account at the top, or open it in the browser. A service that lives on the computer's own 127.0.0.1 says so and opens there.

## 2.48.0

### zh-Hant
- 搜尋也能找到 Bot 的記憶：筆記和它與你共用的記憶都會出現在結果裡，點一下就能讀。
- 可以只看主要對話或只看各個討論串，頁面和記憶都歸類在「全部」。
- 延伸功能新增「程式」分頁：看看每部電腦的 Codync 開放目錄裝了哪些程式，可搜尋、只顯示已安裝，並讀到版本與每個領域的數量。
- 延伸功能新增「服務」分頁：列出這部電腦設定的服務，可直接在瀏覽器開啟或請它檢查更新；網址仍留在電腦上。

### en-US
- Search now reaches into the bot's memory too: its notes, and the shared ones, show up in the results and open with a tap.
- Keep just the main chat or just the threads; pages and memory stay under "Everything".
- Extensions has a Programs tab: see what each computer has from Codync's open catalog, search it, show only what's installed, and read each program's version and its area's count.
- Extensions has a Services tab: see the instances set up on the computer, open one in the browser and ask for its update check; the addresses stay on the computer.

## 2.47.0

### zh-Hant
- 對話裡多了一個放大鏡：搜尋這段對話說過的話和它的頁面，結果依相關度排序，附上片段與日期。
- 可以只看你、Bot 或所有人的話，也能選擇是否包含工具軌跡；點一則訊息會跳到它的上下文，點一頁就在原處開啟。

### en-US
- A magnifying glass inside a chat searches what it said and what its pages hold, best match first, each with its snippet and date.
- Keep only your words, the bot's, or everyone's, and choose whether tool traces count; a message jumps to its context, a page opens in place.

## 2.46.0

### zh-Hant
- 歷史搜尋改為以索引比對，輸入開頭幾個字就能找到（例如用「部署」找到「部署計畫」），結果也更快。
- Bot 回答前會想起這段對話與它頁面裡相關的舊訊息，並標上時間與來源。

### en-US
- History search now uses an index, so a word's beginning is enough (typing "deploy" finds "deployment") and results come faster.
- Before answering, a bot recalls the relevant earlier messages and pages of the chat, each with its date and source.

## 2.39.0

### zh-Hant
- 擴充功能現在是市集：應用程式、代理程式與技能三個分頁，附精選項目與分類。
- 代理程式會以自己的指令、外觀、技能與例行工作建立 Bot；先讀它的頁面再新增。
- 技能隨 App 內建、可離線安裝；目錄中的應用程式一步就能加入對應的連接器。
- 新的 Workflow Builder 會把觸發條件、步驟與結果建成流程，步驟會依次出現在畫布上。
- 每個 Bot 可以在設定中命名瀏覽器設定檔，讓登入與 Cookie 保留在該設定檔裡。
- 可以從訊息選單刪除任何訊息；它會在所有裝置上消失。
- 每個 Bot 的聊天可以選擇顏色，方便一眼分辨。
- Slack、Telegram 與 Discord 的提及可以啟動流程；GitHub 的 issue、PR 與失敗檢查也一樣。
- 新增 TickTick 等應用程式，以及每個代理程式的建立者、審核狀態、分類與更新日期。

### en-US
- Extensions is now a marketplace with Apps, Agents and Skills, featured picks and categories.
- Adding an agent creates a bot with its instructions, look, skills and routines; read its page first.
- Bundled skills install offline, and catalogued apps add their connector in one step.
- The new Workflow Builder turns a trigger, steps and a result into a workflow that draws itself on the canvas.
- Each bot can name a browser profile, keeping sign-ins and cookies inside that profile.
- Any message can be deleted from its menu and disappears on every device.
- Each bot's chat can have its own color, so it is easy to tell apart.
- Slack, Telegram and Discord mentions can start a workflow, as can GitHub issues, pull requests and failed checks.
- New apps such as TickTick, and each agent page now names its creator, review, category and update date.

## 2.32.0

### zh-Hant
- Bot 清單可以分成自己的分組，例如「工作」和「個人」：長按 Bot 選「移到分組」，點分組標題即可收合，收合時會顯示裡面的未讀數。
- 遠端畫面連線更快，網路短暫中斷時也不會斷掉。

### en-US
- Sort the bot list into your own sections, like Work and Personal: touch and hold a bot and choose Move to section, then tap a section's heading to fold it, with its unread count showing while it's folded.
- The remote screen connects faster and stays up through a brief connection drop.
