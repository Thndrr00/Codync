<!--
Google Play release notes for the Android app. Write it in the change that bumps the version:
a `## <version>` section with one `### <locale>` per Play language (zh-Hant, published as zh-TW;
en-US), listing what Android users notice, each under 500 characters (Play's limit;
tools/play-submit.py cuts longer notes at the last whole line). tools/play-submit.py reads the
released version's section; a version without one gets the PRs' "What's New: Android" bullets,
else a generic "Bug fixes and improvements" line. Delete old sections.
-->

## 2.55.0

### zh-Hant
- Bot 詳情新增「Computer」頁：瀏覽工作區、預覽文字與圖片、上傳、下載、重新命名及刪除。重新命名與刪除要先批准，每個檔案也有變更記錄。
- 工作區快照：比較新增／修改／刪除的檔案，只還原你勾選的檔案；還原前會先建立安全快照。
- Git 面板：查看分支、變更、差異與提交，建立或切換分支、提交、推送及建立 Pull Request；寫入都要批准。
- 終端機分頁為唯讀：可看即時輸出、搜尋、複製及批准關閉；輸入仍在電腦上進行。
- 電腦健康頁：查看各服務的記憶體、CPU、磁碟、連接埠與大型檔案，勾選安全清理項目後批准刪除。

### en-US
- A bot's details now has a Computer page: browse its workspace, preview text and images, upload, download, rename and delete. Rename and delete wait for your approval, and every file keeps its change history.
- Workspace snapshots compare added, modified and deleted files and restore only what you select; a safety snapshot is taken first.
- A Git panel shows branches, changes, diff and commits, and lets you create or switch branches, commit, push and open a pull request after approval.
- Terminals are read-only on the phone: read live output, search, copy and approve closing a tab; typing stays on the computer.
- Health shows memory, CPU, disk, ports and large files per service, with a safe cleanup list you approve.

## 2.54.0

### zh-Hant
- 新的「Artifacts」小工具：在主畫面上看到所選電腦最新的三個 artifact，以及等待你審閱的數量，點一下即可開啟。
- 現在可以直接在 artifact 上用觸控筆或手指標註，並把畫面和說明一起留言給 Bot。
- 從其他 App 分享圖片或連結到 Codync 時，可以先選 Bot，再決定是否送出。
- 「電腦管理」新增「OpenDesign」與「Design projects」：唯讀查看工作室狀態、版本、目錄、專案、算圖佇列、備份與更新，以及這台電腦共用的設計專案與讀取它們的 Bot。
- 每個 Bot 的 Routine 新增「Calendar」：用日曆看未來七天的執行與排程，依日期分組，並標出同一分鐘重疊的 Routine。
- 「電腦管理」新增「Services」：唯讀查看這台電腦的 n8n 與 OpenDesign 是否執行、版本與連接埠。

### en-US
- A new Artifacts widget shows the three newest artifacts of your selected computer and how many wait for your review; tap one to open it.
- Annotate an artifact with your stylus or finger and send the drawing with a note to the bot in one comment.
- Sharing an image or a link to Codync from another app now lets you pick the bot first and send when you are ready.
- Computer management has read-only OpenDesign and Design projects rows: the studio's state, version, catalog, projects, renders, backups and update, plus the folders shared on the computer and the bots that read them.
- Every bot's Routines now has a Calendar view of the next seven days, grouped by day, marking routines that overlap at the same minute.
- Computer management has a read-only Services page for n8n and OpenDesign: whether each runs, its version and its port.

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
