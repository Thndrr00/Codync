<!--
Google Play release notes for the Android app. Write it in the change that bumps the version:
a `## <version>` section with one `### <locale>` per Play language (zh-Hant, published as zh-TW;
en-US), listing what Android users notice, each under 500 characters (Play's limit;
tools/play-submit.py cuts longer notes at the last whole line). tools/play-submit.py reads the
released version's section; a version without one gets the PRs' "What's New: Android" bullets,
else a generic "Bug fixes and improvements" line. Delete old sections.
-->

## 2.59.0

### zh-Hant
- 輸入「/」會列出指令與可用參數（如 /fast on、/template 專案範本）；缺少或錯誤的參數在送出前先被擋下。
- 每個專案可存提示範本（含 {{變數}}）：填入後先看實際送出的內容，必填未填時無法使用。
- 自己送出的訊息可編輯並保留各版本，可比較差異或還原，聊天中標示「已編輯」。
- 訊息可在獨立討論串回覆，主聊天只留一行；結束時只收到一則彙總通知。
- 附件上限明確：每個檔案 100 MB、每則最多 20 個、合計 256 MB，加入前即告知。

### en-US
- Typing `/` lists the commands and the values they take (`/fast on`, `/template` for a project prompt); a missing or unknown argument is refused before sending.
- Each project can save prompt templates with `{{variables}}`: see the text before sending, and keep **Use prompt** off until required variables are filled.
- Your own messages can be edited with every earlier version kept: compare or restore one; the chat marks the message as edited.
- Any message can be answered in a thread of its own, leaving one line in the chat and one summary alert when it closes.
- Attachments have clear limits — each file 100 MB, at most 20 files per message and 256 MB together.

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
- 檔案：上傳中斷後可以「重試」，從電腦已收到的地方繼續，不必整個重傳；每個用戶端都有上傳進度條。
- 檔案變更記錄可持續載入較舊的項目（「較舊的變更」），不再只顯示最近一百筆。
- 快照可設定保留政策：保留最新幾份與可選的天數上限，並以一次審核的「立即清理」刪除超出政策的快照。
- Git：建立 pull request 時會先說明分支是否已推送到 origin；尚未推送時必須先推送，才能開啟。
- 終端機：重新連線會重播整段輸出並顯示提示，複製後也會顯示提示。

### en-US
- Files: an interrupted upload can be retried from the byte the computer already holds instead of starting over, and every client shows upload progress.
- A file's change history now keeps loading older entries with **Older changes** instead of stopping at the last hundred.
- Snapshots get a retention policy: keep the newest few and an optional age limit in days, with a reviewed **Clean up now** that removes everything outside it.
- Git: opening a pull request says whether the branch is on origin yet; a branch that hasn't been pushed must be pushed first.
- Terminals: reconnecting replays the whole output with a confirmation, and copying confirms with a note.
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
- 回報問題、Codync Cloud、品牌套件與團隊的按鈕現在會對 TalkBack 說明每個動作的作用，重複的「測試」「暫停」「重試」會說出是哪一個 Bot 或哪一列。
- 這些畫面在放大字級下標題會換行、按鈕會改為上下排列，不再被裁切。

### en-US
- Computer management now includes Codync Cloud: the plan's state, the hosted computer, limits and usage, billing links, and preparing a setup bundle to move from a local computer. Without a subscription everything keeps working as before.
- A failed cloud computer shows the provider's one-sentence reason and a Try again action; a lapsed or unpaid plan never stops a local computer or its bots.
- Computer management → Services now says when a computer still needs ComfyUI set up, and the desktop can download and verify ComfyUI before pointing it there.
- Extension health can test every connector at once, retrying a failure twice; a credential can carry an expiry date with a reminder; a plugin review shows its permission risk and compares one file between two versions side by side; agent adapters list their upstream issues and can refresh.
- Encrypted cloud backup now says why a scheduled backup failed and when it tries again, lets you delete a backup after confirming, and asks for the recovery code before restoring on a computer that doesn't have the key yet.
- Routine Tools shows what a reschedule batch changes before you apply it, with an Undo, lets you reorder pipeline steps, filters templates by category and search with a link to Extensions, exports a run comparison as CSV or JSON, and asks before restoring a run's output.
- Team gains an Audit tab: filter role, card, handoff and intervention changes by kind and bot, and see who made each one.
- Apply one role preset to several devices at once (owner, editor, operator, reader); the task board gains search, owner, state, ordering and saved views.
- The buttons in Report a problem, Codync Cloud, brand kits and team now tell TalkBack what each action does, so a repeated Test, Pause or Retry says which bot or row it belongs to.
- Those screens hold up at the largest font sizes: headings wrap and the report's actions stack instead of clipping.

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
- 新的設計審閱室：比較 artifact 版本、查看留言是否已處理，並核准或附上說明要求 Bot 修改。
- 可唯讀瀏覽工作室檔案、HTML 歷史版本與留言。
- 可依核准狀態、類型、Bot、標籤與日期儲存自動更新的 artifact 集合。
- Artifact 審閱新增「要求修改」；目前版本需核准後才能匯出或建立公開連結。
- 在聊天輸入 `/replies` 或從「+」開啟「Saved replies」，儲存、編輯並插入文字、提示或程式碼；可供單一 Bot 或這台電腦的所有 Bot 使用，插入後由你決定送出。
- 搜尋對話現在也能找到通話逐字稿與你確認的通話決定。
- 「電腦管理」新增「Security center」：查看每台裝置的公鑰、權限、最後存取時間與警示，並可撤銷這支手機的存取權。
- 「電腦管理」新增「Data and privacy」：查看資料儲存位置、保留時間、離開電腦的內容，以及匯出與刪除說明。
- 「Memory tools」可瀏覽連結的記憶筆記、編輯、合併、確認忘記及還原歷史版本。
- 「Memory tools」新增信念來源（訊息、日期、信心、反駁與你的決定）、可固定或略過區塊的 Context、固定對話的記憶檢索 Benchmark，以及附 [pack/path:line] 引用的唯讀 Knowledge packs。
- 通話結束後會留下摘要與待辦事項；你可以在通話裡寫下自己的筆記，搜尋也找得到。
- 設定新增「回報問題」：先看過要送出的內容再確認，可自行附上截圖；訊息與檔案不會被送出。
- 草稿與閱讀位置會在所有裝置之間同步；若另一台裝置改過草稿，可選擇保留本機或採用對方的版本。
- 搜尋一切：用同一個搜尋框找 Bot、訊息、Artifacts、檔案、Routines 與設定。
- 每個 Bot 可有自己的通知規則、安靜時段與每日摘要。
- 離線時寫的訊息、批准的請求、建立的 Routine、草稿和閱讀位置會在重新連線後送出。
- 新的「Artifacts」小工具：在主畫面上看到所選電腦最新的三個 artifact，以及等待你審閱的數量，點一下即可開啟。
- 新的「Routines」小工具：列出電腦接下來要執行的例行工作，點一下即可開啟對應的對話。
- 現在可以直接在 artifact 上用觸控筆或手指標註，並把畫面和說明一起留言給 Bot。
- 從其他 App 分享圖片或連結到 Codync 時，可以先選 Bot，再決定是否送出。
- 「電腦管理」新增「OpenDesign」與「Design projects」：唯讀查看工作室狀態、版本、目錄、專案、算圖佇列、備份與更新，以及這台電腦共用的設計專案與讀取它們的 Bot。
- 每個 Bot 的 Routine 新增「Calendar」：用日曆看未來七天的執行與排程，依日期分組，並標出同一分鐘重疊的 Routine。
- Routine 新增「Tools」：規劃負載、把 Routine 串成流程、檢查並重送 Webhook、預覽並安裝範本，以及比較兩次執行並還原輸出。
- 「電腦管理」新增「Services」：唯讀查看這台電腦的 n8n 與 OpenDesign 是否執行、版本與連接埠。
- 「電腦管理」新增「Brand kits」：唯讀查看這台電腦的品牌標誌、字體、顏色與規則；在桌面上可編輯並套用到 Bot。
- 匯出品牌套件時也會產生 DESIGN.md，和 tokens.css 一起放在 zip 裡。
- 「Services」現在也顯示 ComfyUI，以及它正在產生與等待中的佇列數量。
- 「電腦管理」新增「Extensions health」：查看每個連接器的工具、登入狀態與最後錯誤，並可測試、停用或重新安裝；金鑰清單只顯示參照，可測試與輪換，也可查看外掛的權限、檔案與更新差異後核准或撤銷。
- 「Extensions health」也顯示每個代理轉接器的版本、健康狀態、已套用的 workaround 數量與最近的失敗。
- 「電腦管理」新增「Account archive」：把 Bot、設定、Routine、記憶與 artifact 中繼資料匯出成一個檔案，或先預覽再匯入，並選擇衝突時保留哪一份。
- 「電腦管理」新增「Cloud backup」：排程加密備份到 Codync 雲端、用預覽還原，並顯示可在遺失這台電腦的金鑰時使用的復原碼；雲端只看得到密文。
- 「設定」新增「Team」：領隊 Bot 的控制室、任務看板、交接工作，以及誰能對每個 Bot 做什麼；角色分別決定對話、核准、修改規則、安裝擴充功能與查看 artifact 的權限。
- 任務可指定負責的 Bot、狀態與阻礙，Bot 能移動卡片並留下佐證；交接工作會帶著完整脈絡送到較有空閒的 Bot 或另一台電腦，結果回到原本的對話，卡片也會跟著完成或顯示失敗。
- 重新指派任務會依卡片目前的負責人檢查權限，只有能對話的人可以建立或移動卡片。
- Bot 詳情新增「Computer」頁：瀏覽工作區、預覽文字與圖片、上傳、下載、重新命名及刪除。重新命名與刪除要先批准，每個檔案也有變更記錄。
- 工作區快照：比較新增／修改／刪除的檔案，只還原你勾選的檔案；還原前會先建立安全快照。
- Git 面板：查看分支、變更、差異與提交，建立或切換分支、提交、推送及建立 Pull Request；寫入都要批准。
- 終端機分頁為唯讀：可看即時輸出、搜尋、複製及批准關閉；輸入仍在電腦上進行。
- 電腦健康頁：查看各服務的記憶體、CPU、磁碟、連接埠與大型檔案，以及安全清理清單；清理只能在電腦上批准。
- 賬戶選單新增「Delete account」：刪除你的 Codync 賬戶與其裝置存取權；電腦上的 Bot 與對話會保留。
- 通知規則現在也能在終端機編輯：選擇 Bot、事件、通知管道、安靜時段與每日摘要。
- Routines 小工具可以只顯示某個 Bot 的排程，長按後選「編輯小工具」即可切換。
- 每日摘要只會開啟 Bot 清單，不會回覆到剛好排在第一個的 Bot。
- Routine 的進度也會顯示在即時更新，重新註冊活動時不會消失。
- 回報問題現在會送出你選擇的截圖與診斷內容；只有成功送達才會標示為已送出，失敗會保留並自動重試。
- 每個 Artifact 版本會標示是哪個回合發布的；「完整對話」會顯示代理回報的權杖用量與費用。
- 當機回報會帶上最後開啟的對話與回合，方便與該回合的事件對照。

### en-US
- A new design review room compares artifact revisions, shows which comments are answered, and lets you approve or ask the bot for changes with a note.
- Browse studio files, saved HTML revisions and comments in read-only mode.
- Save live artifact collections with approval, kind, bot, label and date filters.
- Request changes during artifact review. Approve the current revision before exporting or publishing a public link.
- Type `/replies` or use + to save, edit and insert text, prompts or code for one bot or every bot on this computer. Inserting a reply keeps it in the draft until you send.
- Conversation search now finds call transcripts and your confirmed call decisions.
- Computer management now includes a Security center: each device's public key, scopes, last access and warnings, and revoking this phone's access.
- Computer management now includes Data and privacy: storage locations, retention, what leaves your computer, and export and deletion guidance.
- Memory tools lets you follow linked notes, edit, merge, confirm forgetting and restore retained versions.
- Memory tools adds belief sources (message, date, confidence, contradictions and your decisions), a Context view with pin and leave-out controls, a fixed retrieval Benchmark, and read-only Knowledge packs cited as [pack/path:line].
- A finished call keeps a summary and its action items, and you can add your own notes; search finds all of them.
- Settings has Report a problem: review exactly what is sent, optionally attach a screenshot; messages and files are never included.
- Drafts and reading positions stay in sync across your devices; when another device changed a draft, choose yours or theirs.
- Search everything: bots, messages, artifacts, files, routines and settings from one search field.
- Each bot can have its own notification rules, quiet hours and a daily summary.
- Messages, approvals, routines, drafts and reading positions written offline go out when the connection returns.
- A new Artifacts widget shows the three newest artifacts of your selected computer and how many wait for your review; tap one to open it.
- A new Routines widget lists the next runs of your computer; tap one to open its chat.
- Annotate an artifact with your stylus or finger and send the drawing with a note to the bot in one comment.
- Sharing an image or a link to Codync from another app now lets you pick the bot first and send when you are ready.
- Computer management has read-only OpenDesign and Design projects rows: the studio's state, version, catalog, projects, renders, backups and update, plus the folders shared on the computer and the bots that read them.
- Every bot's Routines now has a Calendar view of the next seven days, grouped by day, marking routines that overlap at the same minute.
- Routines has a Tools page: plan the load, link routines into pipelines, inspect and replay webhooks, install templates, and compare two runs side by side.
- Computer management has a read-only Services page for n8n and OpenDesign: whether each runs, its version and its port.
- Computer management has a read-only Brand kits page: the logos, fonts, colors and rules this computer keeps. Edit a kit and apply it to bots on the desktop.
- Exporting a brand kit now writes DESIGN.md beside tokens.css in the zip.
- Services now includes ComfyUI, with how many jobs run and wait in its queue.
- Computer management has Extensions health: each connector's tools, sign-in and last error, with Test, Disable and Reinstall; credential references with Test and Rotate; and each plugin's permissions, files and update diff before you approve or revoke it.
- Extensions health also summarizes every agent adapter's version, health, applied workarounds and recent failures.
- Computer management now includes Account archive: export bots, settings, routines, memory and artifact metadata as one file, or preview an import and choose what to keep when an item already exists.
- Computer management now includes Cloud backup: schedule encrypted backups to the Codync cloud, restore with a preview, and see a recovery code for when this computer's key is lost. The cloud only receives ciphertext.
- Settings has a new Team screen: the lead bot's control room, a task board with owners, states, blockers and evidence, handoffs that choose a healthy target, and who may do what with each bot.
- Handed-off work returns to its card: done with the result, or blocked with the failure.
- Roles decide separately whether someone can chat, approve, change rules, install extensions or see artifacts, and every role change is kept in the security log.
- A bot's Computer page browses its workspace, previews files, uploads, downloads and approves rename or delete, with per-file history.
- Snapshots compare added, modified and deleted files and restore only what you select; a safety snapshot is taken first.
- Git shows branches, changes and commits, and commits, pushes or opens a pull request after approval.
- Read-only terminals show live output with search, copy and approved close; Health shows services, ports, large files and a cleanup list only the computer can approve.
- The account sheet can delete your Codync account and its device access; each computer keeps its bots and chats.
- Notification rules are editable from the terminal too: bot, event, channel, quiet hours and the daily summary.
- The Routines widget can follow one bot; touch and hold it, then Edit widget, to choose.
- A daily summary opens your bot list and never offers a reply to whichever bot came first.
- A routine's progress also moves the Live update, and survives activity re-registration.
- Report a problem now sends the screenshot and diagnostics you chose; it is marked sent only after delivery, and a failed report is kept and retried.
- Every artifact version names the turn that published it, and the full conversation shows the tokens and cost the agent reported.
- A crash report carries the chat and turn you last had open, so it lines up with that turn's events.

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
