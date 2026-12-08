"""Insert the three phrases the 0.86 port added as English-only chrome.

`This video did not load.` (a clip that failed to read or decode), `Loading video` (the stand-in
while its bytes arrive) and `Updating.` (a workflow re-read that outran its spinner) all ship in
`translate()` calls, so a catalogue without them renders English. Appends each missing key before
the closing brace in the order listed, leaving every existing line's bytes alone; a key already
present is skipped, so re-running after a wording change adds only what is new.
"""

import json

LANGUAGES = ['ar', 'de', 'es', 'fr', 'it', 'ja', 'ko', 'pt-BR', 'ru', 'zh-Hans', 'zh-Hant']
ROOT = 'apps/ios/Kit/Sources/CodyncKit/Resources/Languages'

ENTRIES = [
    ('This video did not load.', {
        'ar': 'لم يتم تحميل هذا الفيديو.',
        'de': 'Dieses Video wurde nicht geladen.',
        'es': 'Este vídeo no se cargó.',
        'fr': "Cette vidéo n'a pas pu se charger.",
        'it': 'Questo video non è stato caricato.',
        'ja': 'この動画を読み込めませんでした。',
        'ko': '이 동영상을 불러오지 못했습니다.',
        'pt-BR': 'Este vídeo não carregou.',
        'ru': 'Это видео не загрузилось.',
        'zh-Hans': '此视频未能加载。',
        'zh-Hant': '此影片未能載入。',
    }),
    ('Loading video', {
        'ar': 'جارٍ تحميل الفيديو',
        'de': 'Video wird geladen',
        'es': 'Cargando vídeo',
        'fr': 'Chargement de la vidéo',
        'it': 'Caricamento del video',
        'ja': '動画を読み込み中',
        'ko': '동영상 불러오는 중',
        'pt-BR': 'Carregando vídeo',
        'ru': 'Загрузка видео',
        'zh-Hans': '正在加载视频',
        'zh-Hant': '正在載入影片',
    }),
    ('Updating.', {
        'ar': 'جارٍ التحديث.',
        'de': 'Wird aktualisiert.',
        'es': 'Actualizando.',
        'fr': 'Mise à jour.',
        'it': 'Aggiornamento in corso.',
        'ja': '更新中。',
        'ko': '업데이트 중입니다.',
        'pt-BR': 'Atualizando.',
        'ru': 'Обновление.',
        'zh-Hans': '正在更新。',
        'zh-Hant': '正在更新。',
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
