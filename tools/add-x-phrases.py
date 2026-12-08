"""Insert the X connector's phrases into every language file, line by line.

Appends each missing key before the closing brace, in the order the source lists them, so the
existing lines keep their exact bytes and the diff is only the new ones. A key already present is
left alone, so running this again after a wording change adds only what is new.
"""

import json
import re

LANGUAGES = ['ar', 'de', 'es', 'fr', 'it', 'ja', 'ko', 'pt-BR', 'ru', 'zh-Hans', 'zh-Hant']
ROOT = 'apps/ios/Kit/Sources/CodyncKit/Resources/Languages'

ENTRIES = [
    ('Answer posts on X with the agent you pick.', {
        'ar': 'أجب على المنشورات على X بالوكيل الذي تختاره.',
        'de': 'Antworte auf Beiträge auf X mit dem Agenten, den du wählst.',
        'es': 'Responde a publicaciones en X con el agente que elijas.',
        'fr': "Réponds aux publications sur X avec l'agent que tu choisis.",
        'it': "Rispondi ai post su X con l'agente che scegli.",
        'ja': '選んだエージェントで X の投稿に回答します。',
        'ko': '선택한 에이전트로 X의 게시물에 답합니다.',
        'pt-BR': 'Responda a publicações no X com o agente que você escolher.',
        'ru': 'Отвечайте на публикации в X выбранным агентом.',
        'zh-Hans': '用你选择的智能体回答 X 上的帖子。',
        'zh-Hant': '用你選擇的智慧體回答 X 上的貼文。',
    }),
    ('Answers with {agent}', {
        'ar': 'يجيب باسم {agent}',
        'de': 'Antwortet mit {agent}',
        'es': 'Responde con {agent}',
        'fr': 'Répond avec {agent}',
        'it': 'Risponde con {agent}',
        'ja': '{agent} が回答します',
        'ko': '{agent}이(가) 답합니다',
        'pt-BR': 'Responde com {agent}',
        'ru': 'Отвечает {agent}',
        'zh-Hans': '由 {agent} 回答',
        'zh-Hant': '由 {agent} 回答',
    }),
    ('Pick the agent that answers on X.', {
        'ar': 'اختر الوكيل الذي يجيب على X.',
        'de': 'Wähle den Agenten, der auf X antwortet.',
        'es': 'Elige el agente que responde en X.',
        'fr': "Choisis l'agent qui répond sur X.",
        'it': "Scegli l'agente che risponde su X.",
        'ja': 'X で回答するエージェントを選びます。',
        'ko': 'X에서 답할 에이전트를 고르세요.',
        'pt-BR': 'Escolha o agente que responde no X.',
        'ru': 'Выберите агента, который отвечает в X.',
        'zh-Hans': '选择在 X 上回答的智能体。',
        'zh-Hant': '選擇在 X 上回答的智慧體。',
    }),
    ('Reply to a post on X and the agent you pick answers there. Only you can write to it.', {
        'ar': 'ردّ على منشور على X وسيجيب هناك الوكيل الذي تختاره. أنت وحدك من يمكنه الكتابة فيه.',
        'de': 'Antworte auf einen Beitrag auf X, und der gewählte Agent antwortet dort. Nur du kannst dort schreiben.',
        'es': 'Responde a una publicación en X y el agente que elijas contestará allí. Solo tú puedes escribir en ella.',
        'fr': "Réponds à une publication sur X et l'agent choisi y répondra. Toi seul peux y écrire.",
        'it': "Rispondi a un post su X e l'agente che scegli risponderà lì. Solo tu puoi scrivere lì.",
        'ja': 'X の投稿に返信すると、選んだエージェントがそこで回答します。書き込めるのはあなただけです。',
        'ko': 'X의 게시물에 답장하면 선택한 에이전트가 그곳에서 답합니다. 글을 쓸 수 있는 사람은 당신뿐입니다.',
        'pt-BR': 'Responda a uma publicação no X e o agente que você escolher responderá ali. Só você pode escrever ali.',
        'ru': 'Ответьте на публикацию в X, и выбранный агент ответит там. Писать там можете только вы.',
        'zh-Hans': '回复 X 上的帖子，你选择的智能体会在那里回答。只有你能在那里发帖。',
        'zh-Hant': '回覆 X 上的貼文，你選擇的智慧體會在那裡回答。只有你能在那裡發文。',
    }),
    ('Checking the X account…', {
        'ar': 'جارٍ التحقق من حساب X…',
        'de': 'X-Konto wird geprüft…',
        'es': 'Comprobando la cuenta de X…',
        'fr': 'Vérification du compte X…',
        'it': "Verifica dell'account X…",
        'ja': 'X アカウントを確認しています…',
        'ko': 'X 계정을 확인하는 중…',
        'pt-BR': 'Verificando a conta do X…',
        'ru': 'Проверяем аккаунт X…',
        'zh-Hans': '正在检查 X 账号…',
        'zh-Hant': '正在檢查 X 帳號…',
    }),
    ('Finish signing in in the browser on this computer.', {
        'ar': 'أكمل تسجيل الدخول في المتصفح على هذا الكمبيوتر.',
        'de': 'Schließe die Anmeldung im Browser auf diesem Computer ab.',
        'es': 'Termina de iniciar sesión en el navegador de este ordenador.',
        'fr': "Termine la connexion dans le navigateur de cet ordinateur.",
        'it': "Completa l'accesso nel browser su questo computer.",
        'ja': 'このコンピューターのブラウザーでサインインを完了してください。',
        'ko': '이 컴퓨터의 브라우저에서 로그인을 마치세요.',
        'pt-BR': 'Conclua o login no navegador deste computador.',
        'ru': 'Завершите вход в браузере на этом компьютере.',
        'zh-Hans': '请在这台电脑的浏览器中完成登录。',
        'zh-Hant': '請在這台電腦的瀏覽器中完成登入。',
    }),
    ('X stopped answering: {reason}', {
        'ar': 'توقف X عن الإجابة: {reason}',
        'de': 'X antwortet nicht mehr: {reason}',
        'es': 'X dejó de responder: {reason}',
        'fr': 'X ne répond plus : {reason}',
        'it': 'X ha smesso di rispondere: {reason}',
        'ja': 'X が応答しなくなりました: {reason}',
        'ko': 'X가 응답을 멈췄습니다: {reason}',
        'pt-BR': 'O X parou de responder: {reason}',
        'ru': 'X перестал отвечать: {reason}',
        'zh-Hans': 'X 停止响应了：{reason}',
        'zh-Hant': 'X 停止回應了：{reason}',
    }),
    ('X adds one agent to this computer. Reply to any post and mention your bot with what you want: '
     'summarize it, translate it, draft a reply. The answer comes back as a reply on X; the agent '
     'never posts, likes or follows on its own.', {
        'ar': 'يضيف X وكيلًا واحدًا إلى هذا الكمبيوتر. ردّ على أي منشور واذكر روبوتك بما تريده: لخّصه أو ترجمه أو اكتب ردًا. تعود الإجابة كردّ على X؛ والوكيل لا ينشر ولا يعجب ولا يتابع من تلقاء نفسه.',
        'de': 'X fügt diesem Computer einen Agenten hinzu. Antworte auf einen Beitrag und nenne deinen Bot mit dem, was du willst: zusammenfassen, übersetzen, eine Antwort entwerfen. Die Antwort kommt als Antwort auf X zurück; der Agent veröffentlicht, liket oder folgt nie von selbst.',
        'es': 'X añade un agente a este ordenador. Responde a cualquier publicación y menciona a tu bot con lo que quieres: resumirla, traducirla, redactar una respuesta. La respuesta vuelve como respuesta en X; el agente nunca publica, da me gusta ni sigue por su cuenta.',
        'fr': "X ajoute un agent à cet ordinateur. Réponds à n'importe quelle publication et mentionne ton bot avec ce que tu veux : résumer, traduire, rédiger une réponse. La réponse revient comme réponse sur X ; l'agent ne publie, n'aime et ne suit jamais de lui-même.",
        'it': "X aggiunge un agente a questo computer. Rispondi a qualsiasi post e menziona il tuo bot con ciò che vuoi: riassumere, tradurre, scrivere una risposta. La risposta torna come risposta su X; l'agente non pubblica, non mette mi piace e non segue mai da solo.",
        'ja': 'X はこのコンピューターに 1 つのエージェントを追加します。任意の投稿に返信して、ボットにやりたいことを伝えてください。要約、翻訳、返信の下書きなどです。回答は X への返信として届きます。エージェントが自分から投稿、いいね、フォローすることはありません。',
        'ko': 'X는 이 컴퓨터에 에이전트 하나를 추가합니다. 아무 게시물에나 답장하며 원하는 것을 봇에게 멘션하세요. 요약, 번역, 답글 초안 등입니다. 답은 X의 답글로 돌아옵니다. 에이전트가 스스로 게시하거나 좋아요를 누르거나 팔로우하는 일은 없습니다.',
        'pt-BR': 'O X adiciona um agente a este computador. Responda a qualquer publicação e mencione seu bot com o que você quer: resumir, traduzir, rascunhar uma resposta. A resposta volta como resposta no X; o agente nunca publica, curte ou segue por conta própria.',
        'ru': 'X добавляет на этот компьютер одного агента. Ответьте на любую публикацию и упомяните бота с тем, что нужно: пересказать, перевести, подготовить ответ. Ответ вернётся как ответ в X; агент никогда не публикует, не ставит лайки и не подписывается сам.',
        'zh-Hans': 'X 会在这台电脑上添加一个智能体。回复任意帖子并提及你的机器人说明你想要什么：总结、翻译、起草回复。回答会以 X 回复的形式返回；智能体绝不会自行发帖、点赞或关注。',
        'zh-Hant': 'X 會在這台電腦上新增一個智慧體。回覆任意貼文並提及你的機器人說明你想要什麼：摘要、翻譯、起草回覆。回答會以 X 回覆的形式返回；智慧體絕不會自行發文、按讚或追蹤。',
    }),
    ('Add a bot first.', {
        'ar': 'أضف روبوتًا أولًا.',
        'de': 'Füge zuerst einen Bot hinzu.',
        'es': 'Añade primero un bot.',
        'fr': "Ajoute d'abord un bot.",
        'it': 'Aggiungi prima un bot.',
        'ja': '先にボットを追加してください。',
        'ko': '먼저 봇을 추가하세요.',
        'pt-BR': 'Adicione um bot primeiro.',
        'ru': 'Сначала добавьте бота.',
        'zh-Hans': '请先添加一个机器人。',
        'zh-Hant': '請先新增一個機器人。',
    }),
    ("The X app's OAuth 2.0 client id", {
        'ar': 'معرّف عميل OAuth 2.0 لتطبيق X',
        'de': 'Die OAuth-2.0-Client-ID der X-App',
        'es': 'El id de cliente OAuth 2.0 de la app de X',
        'fr': "L'identifiant client OAuth 2.0 de l'app X",
        'it': "L'ID client OAuth 2.0 dell'app X",
        'ja': 'X アプリの OAuth 2.0 クライアント ID',
        'ko': 'X 앱의 OAuth 2.0 클라이언트 ID',
        'pt-BR': 'O id de cliente OAuth 2.0 do app do X',
        'ru': 'Идентификатор клиента OAuth 2.0 приложения X',
        'zh-Hans': 'X 应用的 OAuth 2.0 客户端 ID',
        'zh-Hant': 'X 應用程式的 OAuth 2.0 用戶端 ID',
    }),
    ('From the X developer portal. The app must allow the loopback address this computer opens.', {
        'ar': 'من بوابة مطوري X. يجب أن يسمح التطبيق بعنوان الاسترجاع الذي يفتحه هذا الكمبيوتر.',
        'de': 'Aus dem X-Entwicklerportal. Die App muss die Loopback-Adresse zulassen, die dieser Computer öffnet.',
        'es': 'Desde el portal de desarrolladores de X. La app debe permitir la dirección de bucle local que abre este ordenador.',
        'fr': "Depuis le portail développeur de X. L'app doit autoriser l'adresse de bouclage que cet ordinateur ouvre.",
        'it': "Dal portale sviluppatori di X. L'app deve consentire l'indirizzo di loopback che questo computer apre.",
        'ja': 'X 開発者ポータルから取得します。アプリは、このコンピューターが開くループバックアドレスを許可する必要があります。',
        'ko': 'X 개발자 포털에서 가져옵니다. 앱이 이 컴퓨터에서 여는 루프백 주소를 허용해야 합니다.',
        'pt-BR': 'Do portal de desenvolvedores do X. O app precisa permitir o endereço de loopback que este computador abre.',
        'ru': 'Из портала разработчиков X. Приложение должно разрешать петлевой адрес, который открывает этот компьютер.',
        'zh-Hans': '来自 X 开发者门户。应用必须允许这台电脑打开的环回地址。',
        'zh-Hant': '來自 X 開發者入口網站。應用程式必須允許這台電腦開啟的迴路位址。',
    }),
    ('Opening X…', {
        'ar': 'جارٍ فتح X…',
        'de': 'X wird geöffnet…',
        'es': 'Abriendo X…',
        'fr': 'Ouverture de X…',
        'it': 'Apertura di X…',
        'ja': 'X を開いています…',
        'ko': 'X를 여는 중…',
        'pt-BR': 'Abrindo o X…',
        'ru': 'Открываем X…',
        'zh-Hans': '正在打开 X…',
        'zh-Hant': '正在開啟 X…',
    }),
    ('Sign in to X', {
        'ar': 'تسجيل الدخول إلى X',
        'de': 'Bei X anmelden',
        'es': 'Iniciar sesión en X',
        'fr': 'Se connecter à X',
        'it': 'Accedi a X',
        'ja': 'X にサインイン',
        'ko': 'X에 로그인',
        'pt-BR': 'Entrar no X',
        'ru': 'Войти в X',
        'zh-Hans': '登录 X',
        'zh-Hant': '登入 X',
    }),
    ('Waiting for the browser…', {
        'ar': 'بانتظار المتصفح…',
        'de': 'Warten auf den Browser…',
        'es': 'Esperando al navegador…',
        'fr': 'En attente du navigateur…',
        'it': 'In attesa del browser…',
        'ja': 'ブラウザーを待っています…',
        'ko': '브라우저를 기다리는 중…',
        'pt-BR': 'Aguardando o navegador…',
        'ru': 'Ждём браузер…',
        'zh-Hans': '正在等待浏览器…',
        'zh-Hant': '正在等待瀏覽器…',
    }),
    ('The agent answers replies to your posts that mention it. It never posts, likes or follows on its own.', {
        'ar': 'يجيب الوكيل على الردود على منشوراتك التي تذكره. وهو لا ينشر ولا يعجب ولا يتابع من تلقاء نفسه.',
        'de': 'Der Agent antwortet auf Antworten zu deinen Beiträgen, die ihn nennen. Er veröffentlicht, liket oder folgt nie von selbst.',
        'es': 'El agente responde a las respuestas de tus publicaciones que lo mencionan. Nunca publica, da me gusta ni sigue por su cuenta.',
        'fr': "L'agent répond aux réponses à tes publications qui le mentionnent. Il ne publie, n'aime et ne suit jamais de lui-même.",
        'it': "L'agente risponde alle risposte ai tuoi post che lo menzionano. Non pubblica, non mette mi piace e non segue mai da solo.",
        'ja': 'エージェントは、自分をメンションしたあなたの投稿への返信に回答します。自分から投稿、いいね、フォローすることはありません。',
        'ko': '에이전트는 자신을 멘션한 당신의 게시물 답글에 답합니다. 스스로 게시하거나 좋아요를 누르거나 팔로우하는 일은 없습니다.',
        'pt-BR': 'O agente responde às respostas das suas publicações que o mencionam. Ele nunca publica, curte ou segue por conta própria.',
        'ru': 'Агент отвечает на ответы к вашим публикациям, где его упомянули. Он никогда не публикует, не ставит лайки и не подписывается сам.',
        'zh-Hans': '智能体会回复提及它的你的帖子下的回复。它绝不会自行发帖、点赞或关注。',
        'zh-Hant': '智慧體會回覆提及它的你的貼文下的回覆。它絕不會自行發文、按讚或追蹤。',
    }),
]


def quote(value: str) -> str:
    """A JSON string, inside the file's own escaping, so a value lands as it reads."""
    return json.dumps(value, ensure_ascii=False)


added = 0
for language in LANGUAGES:
    path = f'{ROOT}/{language}.json'
    with open(path, encoding='utf-8', newline='') as handle:
        text = handle.read()
    table = json.loads(text)
    # The closing brace is the last line; everything before it is kept byte for byte.
    closing = text.rstrip()
    assert closing.endswith('}'), path
    body = closing[:-1]
    separator = '\r\n' if '\r\n' in text else '\n'
    if not body.endswith(','):
        body = body.rstrip() + ','
    lines = []
    for key, translations in ENTRIES:
        if key in table:
            continue
        lines.append(f'  {quote(key)}: {quote(translations[language])}')
        added += 1
    if not lines:
        continue
    body = body.rstrip() + separator + (',' + separator).join(lines)
    with open(path, 'w', encoding='utf-8', newline='') as handle:
        handle.write(body + separator + '}' + ('' if text.endswith('}') else '\n'))
    print(f'{language}: +{len(lines)}')
print(f'{added} phrases added')
