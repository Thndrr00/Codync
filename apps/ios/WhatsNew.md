<!--
App Store "What's New" for the iPhone app. Write it in the change that bumps the version:
a `## <version>` section with one `### <locale>` per App Store language (zh-Hant, en-US),
listing what iPhone users notice, without emoji (the App Store rejects them; asc-submit.py drops
any left). tools/asc-submit.py reads the released version's section;
a version without one gets a generic "Bug fixes and improvements" line. Delete old sections.
-->

## 2.59.0

### zh-Hant
- 輸入訊息時打「/」會列出指令，並提示可用的參數（例如 /fast on、/template 專案範本）；缺少或錯誤的參數會在送出前先被擋下，並說明原因。
- 每個專案可儲存提示範本，內含 {{變數}}：填入後先顯示實際送出的內容，必填變數未填時無法使用。
- 自己送出的訊息可以編輯，並保留每個舊版本：可比較差異或還原；聊天中會標示「已編輯」。
- 任一訊息都可以改在獨立討論串中回覆，主聊天只留一行；討論串結束時只收到一則彙總通知。
- 附件有明確上限：每個檔案 100 MB、每則訊息最多 20 個檔案、合計 256 MB，並在加入前就告知。

### en-US
- Typing `/` in the message box lists the commands and the values they take (`/fast on`, `/template` for a project prompt); a missing or unknown argument is refused before sending, with the reason.
- Each project can save prompt templates with `{{variables}}`: fill them, see the text as it will be sent, and keep **Use prompt** off until every required variable is filled.
- Your own messages can be edited with every earlier version kept: compare the difference or restore one; the chat marks the message as edited.
- Any message can be answered in a thread of its own, leaving one line in the chat and sending a single summary alert when the thread closes.
- Attachments have clear limits — each file 100 MB, at most 20 files per message and 256 MB together — stated before you add them.

## 2.58.0

### zh-Hant
- 通知規則現在可以依裝置微調：每個手機或電腦可各自選擇通知方式、安靜時段與每日摘要，且只影響該裝置；「跟隨共用規則」可清除。
- 安靜時段與摘要時間可從完整的時區清單選擇，不再需要手動輸入。
- 開啟每日摘要時可「預覽」下一次會送出的內容，並可立即送出。

### en-US
- Notification rules can now be tuned per device: each phone or the computer keeps its own channel, quiet window and summary, affecting only that device; **Follow the shared rules** clears it.
- Quiet hours and the summary's hour are picked from the full list of time zones instead of typed by hand.
- With a daily summary on, **Preview** shows what the next one will say, and **Send it now** delivers it without waiting.

## 2.57.0

### zh-Hant
- 檔案：上傳中斷後可以「重試」，從電腦已收到的地方繼續，不必整個重傳；每個用戶端都有上傳進度條。圖片預覽與終端機繪製更一致。
- 檔案變更記錄可持續載入較舊的項目（「較舊的變更」），不再只顯示最近一百筆。
- 快照可設定保留政策：保留最新幾份與可選的天數上限，並以一次審核的「立即清理」刪除超出政策的快照。
- Git：建立 pull request 時會先說明分支是否已推送到 origin；尚未推送時必須先推送，才能開啟。
- 終端機：重新連線會重播整段輸出，複製後會顯示提示。

### en-US
- Files: an interrupted upload can be retried from the byte the computer already holds instead of starting over, and every client shows upload progress. Image previews and terminal drawing are consistent across clients.
- A file's change history now keeps loading older entries with **Older changes** instead of stopping at the last hundred.
- Snapshots get a retention policy: keep the newest few and an optional age limit in days, with a reviewed **Clean up now** that removes everything outside it.
- Git: opening a pull request says whether the branch is on origin yet; a branch that hasn't been pushed must be pushed first.
- Terminals: reconnecting replays the whole output, and copying confirms with a note.
- 「團隊」畫面的交接項目現在可以手動關閉：在 iPhone 與 Android 上點「關閉交接」，其卡片會回到待辦，接收的 Bot 停止處理。
- Handoffs on the Team screen can now be closed by hand: on iPhone and Android, tap Close handoff and its card returns to To do while the receiving bot stops working on it.

## 2.56.0

### zh-Hant
- 「電腦管理」新增「Codync Cloud」：查看雲端方案狀態、雲端電腦、方案限制與用量、帳單連結，以及從本機準備搬移設定；沒有訂閱時一切照常運作。
- 建立雲端電腦失敗時會顯示提供者的一句話原因並可重試；方案到期或付款失敗不會影響本機電腦與它的 Bot。
- 「電腦管理」→「服務」現在會顯示電腦是否仍需要設定 ComfyUI；桌面版可以下載並驗證 ComfyUI，校驗不符就不會保留。
- 「擴充功能健康」可以一次測試所有連接器，失敗會自動重試兩次；憑證可設定到期日並在到期前收到提醒；外掛審查會顯示權限風險標籤，並可並排比對新舊版本的同一個檔案；代理轉接器會列出上游問題連結並可重新整理。
- 例行工作的「工具」更完整：套用排程調整前會先顯示「有什麼改變」的差異，套用後可以「復原」；管線步驟可以上下移動；範本可以依分類和搜尋篩選，並能直接開啟「擴充功能」；執行比較可匯出 CSV 或 JSON，還原輸出前會先確認。
- 「團隊」新增「稽核」分頁，可依角色、卡片、交接或介入篩選，並看到是誰做的變更。
- 團隊角色可一次套用到多台裝置（擁有者、編輯者、操作者、唯讀）；任務看板新增搜尋、擁有者、狀態、排序與儲存的檢視。
- 回報問題、Codync Cloud、品牌套件與團隊的按鈕現在會對 VoiceOver 說明每個動作的作用，重複的「測試」「暫停」「重試」會說出是哪一個 Bot 或哪一列。
- 這些畫面在放大字級（Dynamic Type 最大到 XXL）下標題會換行、按鈕會改為上下排列，不再被裁切。

### en-US
- Computer management now includes Codync Cloud: the plan's state, the hosted computer, limits and usage, billing links, and preparing a setup bundle to move from a local computer. Without a subscription everything keeps working as before.
- A failed cloud computer shows the provider's one-sentence reason and a Try again action; a lapsed or unpaid plan never stops a local computer or its bots.
- Computer management → Services now says when a computer still needs ComfyUI set up, and the desktop can download and verify ComfyUI before pointing it there.
- Extension health can test every connector at once, retrying a failure twice; a credential can carry an expiry date with a reminder; a plugin review shows its permission risk and compares one file between two versions side by side; agent adapters list their upstream issues and can refresh.
- Encrypted cloud backup now says why a scheduled backup failed and when it tries again, lets you delete a backup after confirming, and asks for the recovery code before restoring on a computer that doesn't have the key yet.
- Routine Tools shows what a reschedule batch changes before you apply it, with an Undo, lets you reorder pipeline steps, filters templates by category and search with a link to Extensions, exports a run comparison as CSV or JSON, and asks before restoring a run's output.
- Team gains an Audit tab: filter role, card, handoff and intervention changes by kind and bot, and see who made each one.
- Apply one role preset to several devices at once (owner, editor, operator, reader); the task board gains search, owner, state, ordering and saved views.
- The buttons in Report a problem, Codync Cloud, brand kits and team now tell VoiceOver what each action does, so a repeated Test, Pause or Retry says which bot or row it belongs to.
- Those screens hold up at the largest Dynamic Type sizes: headings wrap and the report's actions stack instead of clipping.

## 2.55.0

### zh-Hant
- 新的「Attention」收件匣把每個 Bot 的待核准事項、問題、錯誤、失敗的 Routine 與待審閱 artifact 集中在一處；可依類型、Bot 或等待時間篩選，並批次核准、拒絕、重試或延後。
- 每個 Bot 的對話可以開分支：命名、選色、在分支裡以獨立工作階段平行工作，完成後把摘要帶回主對話；分支可封存或重新開啟。
- 對話新增「Outline」：依回合查看工具、artifacts、核准與錯誤，以及花費的時間。
- Roster 可儲存常用的篩選檢視（未讀、待處理、工作中、模型、區段或電腦），每個裝置各自保存並顯示符合的數量。

### en-US
- A new Attention inbox gathers every bot's approvals, questions, errors, failed routines and artifacts waiting for review. Filter by type, bot or age, then approve, reject, retry or snooze in a batch.
- Each bot's conversation can branch: name it, give it a color, work in its own session in parallel, then bring a summary back to the main chat. Branches can be archived or reopened.
- A conversation outline shows each turn's tools, artifacts, approvals and errors, with the time it took.
- The roster saves views (unread, needs attention, working, model, section or computer) per device, with a live count on each.

## 2.54.0

### zh-Hant
- 可唯讀瀏覽工作室檔案、HTML 歷史版本與留言。
- 可依核准狀態、類型、Bot、標籤與日期儲存自動更新的 artifact 集合。
- Artifact 審閱新增「要求修改」；目前版本需核准後才能匯出或建立公開連結。
- 在聊天輸入 `/replies` 或從「+」開啟「Saved replies」，儲存、編輯並插入文字、提示或程式碼；可供單一 Bot 或這台電腦的所有 Bot 使用，插入後由你決定送出。
- 搜尋對話現在也能找到通話逐字稿與你確認的通話決定。
- 「Memory tools」可瀏覽連結的記憶筆記、編輯、合併、確認忘記及還原歷史版本。
- 「Memory tools」新增「Belief sources」：每則信念顯示來源訊息與日期、信心程度、後來取代或反駁的內容，以及你確認、更正或忘記的紀錄。
- 「Context」顯示新工作階段會帶入的指令區塊與估算 token、被省略或截斷的內容和原因，並可固定筆記或略過選填區塊；「Benchmark」在固定對話上比較記憶檢索的召回率、精確率、token 與延遲。
- 「Knowledge packs」可把資料夾或文件設為唯讀知識，Bot 會以 [pack/path:line] 標示引用，並依手動、每日或檔案變更時重新索引。
- 通話結束後會留下摘要與待辦事項；你可以在通話裡寫下自己的筆記，搜尋也找得到。
- 設定新增「回報問題」：先看過要送出的內容再確認，可自行附上截圖；訊息與檔案不會被送出。
- 「電腦管理」新增「Security center」：查看可存取這台電腦的裝置、金鑰、權限與最後存取時間，撤銷存取，並查看安全活動與警示。
- 「電腦管理」新增「Data and privacy」：查看資料儲存位置、保留時間、離開電腦的內容，以及匯出與刪除說明。
- 「電腦管理」新增「Account archive」：把 Bot、設定、Routine、記憶與 artifact 中繼資料匯出成一個檔案，或先預覽再匯入，並選擇衝突時保留哪一份。
- 「電腦管理」新增「Cloud backup」：排程加密備份到 Codync 雲端、用預覽還原，並顯示可在遺失這台電腦的金鑰時使用的復原碼；雲端只看得到密文。
- 草稿與閱讀位置會在所有裝置之間同步；若另一台裝置改過草稿，可選擇保留本機或採用對方的版本。
- 搜尋一切：用同一個搜尋框找 Bot、訊息、Artifacts、檔案、Routines 與設定。
- 每個 Bot 可有自己的通知規則、安靜時段與每日摘要。
- 可直接從通知批准、拒絕或回覆，不必先開啟對話。
- Routine 執行時會在 Live Activity 顯示進度。
- 新的「Artifacts」小工具：在主畫面上看到所選電腦最新的三個 artifact，以及等待你審閱的數量，點一下即可開啟。
- 匯出或算圖時，「即時動態」會在鎖定畫面與動態島顯示進度，完成後自動結束。
- 現在可以直接在 artifact 上用 Apple Pencil 或手指標註，並把畫面和說明一起留言給 Bot。
- 「電腦管理」新增「OpenDesign」與「Design projects」：唯讀查看工作室狀態、版本、目錄、專案、算圖佇列、備份與更新，以及這台電腦共用的設計專案與讀取它們的 Bot。
- 每個 Bot 的 Routine 新增「Calendar」：用日曆看未來七天的執行與排程，依日期分組，並標出同一分鐘重疊的 Routine。
- Routine 新增「Tools」：負載規劃會找出重疊的執行、同一個模型太忙或用量視窗快滿，並可整批改時間或把 Routine 移到另一個 Bot；也能把 Routine 串成流程（條件、重試、跳過與取消）。
- 「Tools」還有 Webhook 檢查器（標頭、內容、回應、耗時，可用同一個或新的 idempotency key 重送）、可預覽並安裝的 Routine 範本，以及兩次執行的並排比較（輸出、artifacts、時間、tokens、費用），可還原舊的輸出。
- 「電腦管理」新增「Services」：唯讀查看這台電腦的 n8n 與 OpenDesign 是否執行、版本與連接埠。
- 「電腦管理」新增「Brand kits」：唯讀查看這台電腦的品牌標誌、字體、顏色與規則；在桌面上可編輯並套用到 Bot。
- 匯出品牌套件時也會產生 DESIGN.md，和 tokens.css 一起放在 zip 裡。
- 「Services」現在也顯示 ComfyUI，以及它正在產生與等待中的佇列數量。
- 「電腦管理」新增「Extensions health」：查看每個連接器的工具、登入狀態與最後錯誤，並可測試、停用或重新安裝；金鑰清單只顯示參照，可測試與輪換，也可查看外掛的權限、檔案與更新差異後核准或撤銷。
- 「Extensions health」也顯示每個代理轉接器的版本、健康狀態、已套用的 workaround 數量與最近的失敗。
- 「設定」新增「Team」：領隊 Bot 的控制室、任務看板、交接工作，以及誰能對每個 Bot 做什麼；角色分別決定對話、核准、修改規則、安裝擴充功能與查看 artifact 的權限。
- 任務可指定負責的 Bot、狀態與阻礙，Bot 能移動卡片並留下佐證；交接工作會帶著完整脈絡送到較有空閒的 Bot 或另一台電腦，結果回到原本的對話，卡片也會跟著完成或顯示失敗。
- 重新指派任務會依卡片目前的負責人檢查權限，只有能對話的人可以建立或移動卡片。
- Bot 詳情新增「Computer」頁：可直接瀏覽工作區檔案、預覽文字與圖片、上傳、下載、重新命名及刪除；重新命名與刪除會先顯示變更內容，等你確認後才執行，每個檔案也保留變更記錄。
- 新增工作區快照：可在危險操作前建立快照、比較新增／修改／刪除的檔案，並只還原你勾選的檔案；還原前會先自動建立「還原前」快照，所以可以復原。
- 新增 Git 面板：查看分支、變更、差異與最近提交，建立或切換分支、提交、推送，並透過電腦上的 GitHub 連線建立 Pull Request；所有寫入都需要你批准。
- 終端機分頁在手機上為唯讀：可查看即時輸出、搜尋、複製及批准關閉分頁；輸入仍在電腦或終端機介面進行。
- 新增電腦健康頁：查看各服務的記憶體、CPU、磁碟、使用中的連接埠、大型檔案與安全清理清單；清理只能在電腦上批准執行，手機只讀取清單。
- 通知規則現在也能在終端機編輯：選擇 Bot、事件、通知管道、安靜時段與每日摘要。
- Routines 小工具與 State 頁的 Widget 圖庫會顯示接下來要執行的排程。
- 每日摘要只會開啟 Bot 清單，不會回覆到剛好排在第一個的 Bot。
- Routine 的進度會留在 Live Activity，狀態更新與重新註冊活動時都不會消失。
- 回報問題現在會送出你選擇的截圖與診斷內容；只有成功送達才會標示為已送出，失敗會保留並自動重試。
- 每個 Artifact 版本會標示是哪個回合發布的；「完整對話」會顯示代理回報的權杖用量與費用。
- 手機當機回報會帶上最後開啟的對話與回合，方便與該回合的事件對照。

### en-US
- Browse studio files, saved HTML revisions and comments in read-only mode.
- Save live artifact collections with approval, kind, bot, label and date filters.
- Request changes during artifact review. Approve the current revision before exporting or publishing a public link.
- Type `/replies` or use + to save, edit and insert text, prompts or code for one bot or every bot on this computer. Inserting a reply keeps it in the draft until you send.
- Conversation search now finds call transcripts and your confirmed call decisions.
- Memory tools lets you follow linked notes, edit, merge, confirm forgetting and restore retained versions.
- Memory tools now shows where each belief came from (the message and date), its confidence and what contradicted it, and keeps a record of your confirmations, corrections and reasons.
- Context shows the instruction blocks and estimated tokens a new session opens with, what was left out or cut and why, with controls to pin a note or leave an optional block out; Benchmark compares memory retrieval recall, precision, tokens and latency on a fixed conversation.
- Knowledge packs attach a folder or documents as read-only knowledge; the bot cites facts as [pack/path:line] and reindexes manually, daily or when files change.
- A finished call keeps a summary and its action items, and you can add your own notes; search finds all of them.
- Settings has Report a problem: review exactly what is sent, optionally attach a screenshot; messages and files are never included.
- Computer management now includes a Security center: the devices that can reach this computer with their keys, scopes and last access, revocation, and security activity with alerts.
- Computer management now includes Data and privacy: storage locations, retention, what leaves your computer, and export and deletion guidance.
- Computer management now includes Account archive: export bots, settings, routines, memory and artifact metadata as one file, or preview an import and choose what to keep when an item already exists.
- Computer management now includes Cloud backup: schedule encrypted backups to the Codync cloud, restore with a preview, and see a recovery code for when this computer's key is lost. The cloud only receives ciphertext.
- Drafts and reading positions stay in sync across your devices; when another device changed a draft, choose yours or theirs.
- Search everything: bots, messages, artifacts, files, routines and settings from one search field.
- Each bot can have its own notification rules, quiet hours and a daily summary.
- Approve, reject or reply from a notification without opening the conversation first.
- A routine's run shows its progress in the Live Activity.
- A new Artifacts widget shows the three newest artifacts of your selected computer and how many wait for your review; tap one to open it.
- A Live Activity follows exports and renders on the Lock Screen and Dynamic Island, then ends when the work is done.
- Annotate an artifact with Apple Pencil or your finger and send the drawing with a note to the bot in one comment.
- Computer management has read-only OpenDesign and Design projects rows: the studio's state, version, catalog, projects, renders, backups and update, plus the folders shared on the computer and the bots that read them.
- Every bot's Routines now has a Calendar view of the next seven days, grouped by day, marking routines that overlap at the same minute.
- Routines has a Tools page: the load planner finds overlapping runs, a busy model or a nearly used usage window, then reschedules in a batch or moves a routine to another bot; it also links routines into pipelines with conditions, retries, skips and cancellation.
- Tools also has a webhook inspector (headers, body, response, duration; replay with the same or a new idempotency key), routine templates with a next-run preview, and a side-by-side run comparison (output, artifacts, duration, tokens, cost) that can restore an older output.
- Computer management has a read-only Services page for n8n and OpenDesign: whether each runs, its version and its port.
- Computer management has a read-only Brand kits page: the logos, fonts, colors and rules this computer keeps. Edit a kit and apply it to bots on the desktop.
- Exporting a brand kit now writes DESIGN.md beside tokens.css in the zip.
- Services now includes ComfyUI, with how many jobs run and wait in its queue.
- Computer management has Extensions health: each connector's tools, sign-in and last error, with Test, Disable and Reinstall; credential references with Test and Rotate; and each plugin's permissions, files and update diff before you approve or revoke it.
- Extensions health also summarizes every agent adapter's version, health, applied workarounds and recent failures.
- Settings has a new Team screen: the lead bot's control room, a task board with owners, states, blockers and evidence, handoffs that choose a healthy target, and who may do what with each bot.
- Handed-off work returns to its card: done with the result, or blocked with the failure.
- Roles decide separately whether someone can chat, approve, change rules, install extensions or see artifacts, and every role change is kept in the security log.
- A bot's details now has a Computer page: browse its workspace, preview text and images, upload, download, rename and delete. Rename and delete show the exact change and wait for your approval, and every file keeps its change history.
- Workspace snapshots: take one before a risky change, compare added, modified and deleted files, and restore only the files you select. A "Before restore" snapshot is taken first, so a restore can be undone.
- A Git panel shows the branch, changes, diff and recent commits; create or switch branches, commit, push and open a pull request through the computer's GitHub connection. Every write waits for your approval.
- Terminals are read-only on the phone: read live output, search it, copy it and approve closing a tab. Typing stays on the computer or in the terminal UI.
- A Health page shows memory, CPU, disk, listening ports, large files and a safe cleanup list. Cleanup is approved on the computer itself; the phone only reads the list.
- Notification rules are editable from the terminal too: bot, event, channel, quiet hours and the daily summary.
- The Routines widget and the State tab's widget gallery show the next runs.
- A daily summary opens your bot list and never offers a reply to whichever bot came first.
- A routine's progress stays on its Live Activity through status updates and activity re-registration.
- Report a problem now sends the screenshot and diagnostics you chose; it is marked sent only after delivery, and a failed report is kept and retried.
- Every artifact version names the turn that published it, and the full conversation shows the tokens and cost the agent reported.
- A crash report carries the chat and turn you last had open, so it lines up with that turn's events.

## 2.30.0

### zh-Hant
- 擴充功能現在有應用程式、代理與技能三個分頁。應用程式把服務連到你的電腦：用瀏覽器登入或貼上金鑰即可，還能加入任何 MCP 伺服器。
- 代理分頁有現成的代理，各有自己的指示、技能與例行工作。點進去看它們做什麼，再按「加入代理」建立 Bot。
- 技能分頁有依類別整理的技能，包含 OpenBot 的整套技能。安裝後每個 Bot 都能使用。
- 現成的 Bot 與團隊移到代理分頁，與其他代理並列。

### en-US
- Extensions now has Apps, Agents and Skills tabs. Apps connect a service to your computer with a browser sign-in or a key, and custom connectors add any MCP server.
- The Agents tab has ready-made agents, each with its own instructions, skills and routines. Open one to see its work, then Add agent to create the bot.
- The Skills tab groups skills by category, including the whole OpenBot set. Every bot can use an installed skill.
- Ready-made bots and teams moved under Agents, beside the other agents.

## 2.29.0

### zh-Hant
- 介面新增巴西葡萄牙文：可在設定選擇「Português (Brasil)」，或跟隨系統的葡萄牙文語言。
- 新增俄文介面：在設定選擇「Русский」，或跟隨系統的俄文語言。
- 用 QR Code 配對時，如果電腦當下沒能加入你的帳號（例如手機連不上 Codync 雲端，或電腦的雲端關著），下次連上時會自動補上。

### en-US
- Agent, model, reasoning effort and Fast mode now share compact, expandable settings. Each bot keeps its own effort preference, with the default level shown.
- Rating invitations wait until you have used Codync for a while, viewed a bot's result, and returned to the list. You can also rate Codync anytime from Settings.
- Settings is now its own tab, next to State, with only this iPhone's own settings. Each computer's Extensions, Voice chat, Screen, Push notifications and Connection are on its card in Manage computers, and push can be turned off for each computer.
- Codync at the bottom of a computer's card shows the version it runs; when a newer one is out, tap Update to have that computer update from your phone.
- A network button (beta) on each computer's card: a computer can be in several networks, and it shows each one's computers, whether each answers, the bots it offers, who may message the bots here, and whether cloud assistants are on. You set up and invite computers in Codync on a computer.
- Bot settings have Offered to the network and Reachable by cloud assistants, so you choose whether bots on your other computers, ChatGPT or Claude can find a bot.

## 2.28.0

### zh-Hant
- 主助理的頭像右下角新增金色星星；點一下詳細頁的星星，即可了解它如何追蹤目標、協調 bots 與定時關心進度。
- 你的電腦連成一個網路後（在電腦上執行 codync-host network），Bot 可以請其他電腦上的 Bot 幫忙；聊天裡會寫出對方 Bot 和它在哪台電腦。
- 可以把 Codync 加進 ChatGPT 或 Claude 當聯結器，從那裡請你的 Bot 做事；Bot 的聊天會顯示「Message from Cloud assistant」。

### en-US
- Your lead agent now has a gold star on its avatar. Tap the larger star in its details to learn how it follows your goals, coordinates bots, and checks in.
- Once your computers share a network (codync-host network on each), a bot can ask a bot on another computer; the chat names that bot and its computer.
- Add Codync to ChatGPT or Claude as a connector to give your bots tasks from there; the bot's chat shows Message from Cloud assistant.

## 2.27.0

### zh-Hant
- 此版本起需要 iOS 26 或更新版本。
- 修正送出文字、清空或替換聊天草稿時可能閃退的問題。
- 擴充套件的列表改回往下捲動，不再分頁；聯結器捲到底會自動從 MCP Registry 載入更多。
- 點聯結器或智慧體只會打開詳情，要按「Add」或「Set up」才會加入或下載。
- 用量也會顯示這台電腦上其他 agent 的額度，包括 oh-my-pi、Amp、Kiro、Kimi、Antigravity、OpenCode、Mistral Vibe 和 Junie。Cursor 會用本機已登入的帳號向 cursor.com 查詢用量。

### en-US
- This version requires iOS 26 or later.
- Fixed a possible crash when sending text or clearing or replacing a chat draft.
- Extensions lists scroll again instead of paging; connectors load more from the MCP Registry as you reach the end.
- Tapping a connector or agent only opens its details; nothing is added or downloaded until you press Add or Set up.
- Usage limits now include the other agents installed on your computer: oh-my-pi, Amp, Kiro, Kimi, Antigravity, OpenCode, Mistral Vibe and Junie. Cursor asks cursor.com with the sign-in saved on that computer.

## 2.26.2

### zh-Hant
- Bot 傳來的圖片會直接顯示在聊天裡，點一下可以放大看，不用先下載。
- 電腦上的 Codync 版本太舊時，更新提示多了「Update now」按鈕，直接從手機叫那台電腦更新。
- 擴充套件一次顯示一個分類：智慧體、聯結器或技能，每個列表都分頁。點列表兩側的圓形按鈕或左右滑動就能翻頁，下方可選每頁 6、10、20 或 50 筆，並顯示目前在第幾頁。
- 聯結器翻到還沒載入的頁面時，會從 MCP Registry 接著載入。
- 「憑證」移到上方電腦名稱旁；「自定義聯結器」和「自己的技能」放在各自分類的列表上方。
- 電腦使用自建中繼時，設定和連線狀態會顯示該中繼的地址，不再一律寫成 Cloudflare。
- 可以建立使用 WorkBuddy 的 Bot：Codync 會使用 WorkBuddy 桌面 App 內附的 CLI，並在聊天裡請你登入。

### en-US
- Images a bot sends now show right in the chat; tap one to see it full size, no download needed.
- When a computer's Codync is too old for this app, Update now on the notice updates that computer from your phone.
- Extensions shows one section at a time: Agents, Connectors or Skills, each in pages. Tap the round buttons beside the list or swipe left or right to turn the page; under it, pick 6, 10, 20 or 50 per page and see which page you're on.
- Connectors keep loading from the MCP Registry as you page past what's loaded.
- Credentials sits beside the computer's name at the top, and Custom connector and Your own skill sit above their lists.
- When a computer uses a private relay, Settings and connection status show that relay's address instead of always saying Cloudflare.
- Create bots that run WorkBuddy: Codync uses the CLI inside the WorkBuddy desktop app and asks you to sign in from the chat.

## 2.26.1

### zh-Hant
- 在背景從即時動態或鎖定畫面掛斷通話時，聊天裡也會留下這通電話的紀錄，回到 App 不再顯示連不上電腦。

### en-US
- A call you end from its Live Activity or the Lock Screen, with the app in the background, still leaves its line in the chat, and coming back no longer says your computer can't be reached.

## 2.26.0

### zh-Hant

- 配對電腦時可選擇 Windows，並查看安裝與掃描配對碼的步驟。
- 配對指引更清楚說明如何在兩台裝置使用相同的 Codync 或 Codync Dev 版本。
- 支援的 Antigravity 代理程式可回報各帳號與模型群組的方案用量。
- Bot 工作時，Gemini 與 OpenAI 的語音會主動告訴你它在做什麼、有沒有等你核准或遇到問題，做完就念出結果。
- 通話中短暫斷線再連上時，錯過的回覆會補念給你聽。
- Gemini 或 OpenAI 通話斷線時會自動重新連上並接著聊，不必重打；來電、Siri 或其他 App 佔用聲音時通話會暫停，結束後自動繼續，也可以點一下通話列下方繼續。
- 通話中，Bot 的即時動態會在鎖定畫面和動態島顯示通話時長和它正在做的事，還能直接靜音或結束通話，不用打開 App。
- Gemini 與 OpenAI 的語音用你正在說的語言回答，你換語言它就跟著換。

### en-US

- Choose Windows when pairing a computer and follow the installation and QR scanning steps.
- Clearer instructions for using matching Codync or Codync Dev apps on both devices when pairing.
- Supported Antigravity adapters report plan usage separately for each account and model group.
- While the bot works, the Gemini and OpenAI voice keeps you posted on what it's doing, tells you when an approval waits or something fails, and reads the result when it's done.
- A reply that arrives while a call briefly loses its connection is read once it's back.
- A Gemini or OpenAI call that loses its connection reconnects and carries on without hanging up; a phone call, Siri or another app's audio pauses the call, which picks up again when it ends, or with a tap under the call bar.
- During a call, the bot's Live Activity on the Lock Screen and in the Dynamic Island shows how long the call has run and what the bot is doing, with buttons to mute or end it without opening Codync.
- The Gemini and OpenAI voice answers in the language you speak and follows when you switch.

## 2.25.0

### zh-Hant

- 新增文件庫、Markdown 編輯與自動儲存，可審閱機器人提出的文件變更並查看電腦操作紀錄。
- 可依專案分組及篩選機器人，搜尋完整訊息紀錄，並預覽最近三則訊息而不標記已讀。
- 可在模型選單搜尋模型名稱與說明。
- 可為 Antigravity 機器人選擇獨立帳號。
- 機器人可透過安全卡片向你索取 API 金鑰或指令變數，值不會進入對話；可在「Credentials」中查看並移除。
- 改善遠端螢幕連線與例行工作通知的可靠性。
- 每台電腦都有一個主助理，固定在 Bot 列表最上面、帶著星星：它會主動跟進你在做的事，每天兩次看看有沒有該提醒你或能先幫你做的，需要時請你授權 Gmail、行事曆等服務；打電話給它時由它先開口。
- Bot 可以做 Artifact：報告、追蹤表、儀表板這類要回來看的內容會以卡片出現在聊天裡，點開看完整內容，直接在下方留言請它改，改好就自動更新。
- 每個 Bot 的「資料庫」收齊它做的 Artifact，以及聊天裡分享過的檔案和圖片。
- 可以建立使用 Hermes Agent 的 Bot。
- Bot 之間交辦工作不必等待，對方的回覆會回到發問的 Bot，再由它回覆你。
- 鎖定畫面的即時動態加上進度條，四格依任務進度填滿，顏色跟著狀態走。
- 帳號選單裡的「電腦與設定」和它打開的頁面同名。
- 新增聯結器失敗後再試一次，會使用你改好的金鑰。
- 使用 Hermes Agent 或 Gemini CLI 的 Bot，記憶頁會說明它們自己的記憶由所有用同一個 agent 的 Bot 共用，Codync 沒辦法關掉。
- 在設定的「對話」開啟「顯示思考細節」後，Bot 工作中點一下狀態膠囊，就能在對話裡展開這一輪的思考、工具與 MCP 呼叫，太長時在膠囊內捲動。
- 新增「Open Live Mode」捷徑，選擇 Bot 後直接開啟語音聊天；不選 Bot 就打給主助理，也可以對 Siri 說「Talk to Codync」。
- 新增「Send Text to Bot」捷徑，可選擇 Bot 並傳送文字；預設在背景傳送，也可開啟「Open Chat」顯示對話。
- 點對話上方的 Bot 會打開它的詳情、資料庫、記憶與設定；「新會話」改到 Bot 列表的長按選單。
- 用 Gemini 即時語音通話時，Gemini 聽得到你說話並會回答，也會念出 Bot 的回覆；先前通話可能一直沒有聲音、也沒有回應。
- 通話中在設定換了語音（例如從本機換成 Gemini），關掉設定後通話就改用新的語音繼續，不必掛斷重打。
- 語音通話連線中，通話列會顯示一條左右來回的線，真正連上、聽得到你說話後才換回音量點點。
- 有多台電腦時，Bot 列表中每台電腦的標題列都有自己的「擴充套件」按鈕，電腦的連線狀態也靠右對齊；擴充套件裡不再能切換電腦。
- 通話內容不再塞滿聊天：結束後只留一行，標題寫著這通電話在談什麼，點開可以看完整逐字稿；Bot 的記憶也會記住你在通話裡說的話。
- Gemini 與 OpenAI 的語音是 Bot 的轉接者：它知道你的記憶、Bot 的設定、專案現況和最近的對話，轉給 Bot 時附上你說的原話，也能停止 Bot、查 Bot 的記憶。

### en-US

- Keep Markdown documents with each bot, edit with autosave and conflict recovery, review proposed changes, and inspect computer activity.
- Filter bots, group them by project, search message history, and preview the last three messages without marking them read.
- Search model names and descriptions in the model picker.
- Choose a separate Antigravity account for each bot.
- Bots can ask for an API key or command variable on a secure card, and the value never enters the chat; review and remove them in Credentials.
- Improved remote screen connections and routine notification reliability.
- Every computer has a lead bot, starred on top of the Bots list: it follows up on what you're working on, checks in twice a day for anything worth a reminder or a head start, asks for access to services like Gmail or your calendar when it would help, and speaks first when you call it.
- Bots can make artifacts: reports, trackers and dashboards you come back to show as a card in the chat. Open one full screen and message the bot below it to change it; it updates in place.
- Each bot's Library collects its artifacts and the files and images shared in the chat.
- Create bots that run Hermes Agent.
- Bots hand work to each other without waiting; the answer comes back to the bot that asked, which then replies to you.
- Live Activities on the Lock Screen show a progress line that fills as the task moves, in the state's color.
- The account sheet's Computers & settings row now has the same name as the page it opens.
- Trying again after adding a connector failed uses the key you corrected.
- For bots that run Hermes Agent or Gemini CLI, Memory explains that the agent's own memory is shared by every bot that runs it and Codync can't turn it off.
- Turn on Show thinking details in Settings › Chat, then tap a working bot's status pill to unfold this turn's thinking, tool and MCP calls right in the chat; a long turn scrolls inside the pill.
- Use Open Live Mode in Shortcuts to choose a bot and start voice chat; leave the bot out to call your lead bot, or say "Talk to Codync" to Siri.
- Use Send Text to Bot to choose a bot and send text in the background by default, or enable Open Chat to show the conversation.
- Tapping the bot at the top of its chat opens its Details, Library, Memory and Settings; New session moved to the bot's touch-and-hold menu in the list.
- Gemini realtime voice calls hear you, answer and read the bot's replies aloud; before, a call could stay silent with no reply.
- Pick another voice in the call settings mid-call (on-device to Gemini, say) and the call carries on with it once you close them.
- While a voice call connects, the call bar shows a line gliding back and forth until the voice can really hear you.
- With several computers, each computer's heading in the Bots list has its own Extensions button, with its connection status on the right; Extensions no longer switches computers.
- Calls no longer fill the chat: each one leaves a single line titled with what it was about; tap it for the full transcript. The bot's memory keeps what you said on the call.
- The Gemini and OpenAI voice relays to your bot: it knows your memory, the bot's setup, the project and the recent conversation, passes your own words along, and can stop the bot or look up what it remembers.

## 2.24.0

### zh-Hant
- 設定與語音聊天的標題加入清楚的圖示。
- 可在設定中自行選擇英文、簡體中文、繁體中文、日語、韓語、法語、德語或西班牙語，也可跟隨系統語言。
- 語言偏好保留在這台裝置，聊天內容維持原文。

### en-US
- Identify Settings and Voice chat with clearer header icons.
- Choose English, Simplified Chinese, Traditional Chinese, Japanese, Korean, French, German or Spanish in Settings, or follow your system language.
- Keep your language preference on this device without translating your conversations.

## 2.23.1

### zh-Hant
- 點一下聊天訊息或空白區域即可收起鍵盤，保留正常捲動與按鈕操作
- 聊天停在底部時，鍵盤開啟後仍保持最後一則訊息可見
- 回到最新訊息按鈕改用系統 Liquid Glass
