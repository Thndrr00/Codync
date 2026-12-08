"""The Skills library's phrases, in every language the apps ship.

Run once from the repository root: `python tools/add-skill-library-phrases.py`. Each key is added to
every language file that lacks it, and a key already there keeps its translation, so running this
again after a wording change adds only what is new.

The two lines with `{name}` and `{count}` are templates: the terminal fills the slots after
translating the whole key, so each language keeps its own word order.
"""

import json

LANGUAGES = ['ar', 'de', 'es', 'fr', 'it', 'ja', 'ko', 'pt-BR', 'ru', 'zh-Hans', 'zh-Hant']
ROOT = 'apps/ios/Kit/Sources/CodyncKit/Resources/Languages'

ENTRIES = [
    ('No agent has this skill. It is removed from this computer.', {
        'ar': 'لا يوجد وكيل يملك هذه المهارة. ستُزال من هذا الكمبيوتر.',
        'de': 'Kein Agent hat diese Fähigkeit. Sie wird von diesem Computer entfernt.',
        'es': 'Ningún agente tiene esta habilidad. Se quitará de este ordenador.',
        'fr': "Aucun agent n'a cette compétence. Elle est retirée de cet ordinateur.",
        'it': 'Nessun agente ha questa skill. Viene rimossa da questo computer.',
        'ja': 'このスキルを持つエージェントはありません。このコンピューターから削除されます。',
        'ko': '이 스킬을 가진 에이전트가 없습니다. 이 컴퓨터에서 제거됩니다.',
        'pt-BR': 'Nenhum agente tem esta habilidade. Ela será removida deste computador.',
        'ru': 'Ни у одного агента нет этого навыка. Он будет удалён с этого компьютера.',
        'zh-Hans': '没有智能体拥有这个技能。它将从这台电脑移除。',
        'zh-Hant': '沒有智慧體擁有這個技能。它將從這台電腦移除。',
    }),
    ('{name} stops using this skill.', {
        'ar': 'سيتوقف {name} عن استخدام هذه المهارة.',
        'de': '{name} verwendet diese Fähigkeit nicht mehr.',
        'es': '{name} deja de usar esta habilidad.',
        'fr': "{name} arrête d'utiliser cette compétence.",
        'it': '{name} smette di usare questa skill.',
        'ja': '{name} はこのスキルの使用を停止します。',
        'ko': '{name}이(가) 이 스킬 사용을 중단합니다.',
        'pt-BR': '{name} para de usar esta habilidade.',
        'ru': '{name} перестанет использовать этот навык.',
        'zh-Hans': '{name} 将不再使用这个技能。',
        'zh-Hant': '{name} 將不再使用這個技能。',
    }),
    ('{name} and {count} more stop using this skill.', {
        'ar': 'سيتوقف {name} و{count} غيره عن استخدام هذه المهارة.',
        'de': '{name} und {count} weitere verwenden diese Fähigkeit nicht mehr.',
        'es': '{name} y {count} más dejan de usar esta habilidad.',
        'fr': "{name} et {count} autres arrêtent d'utiliser cette compétence.",
        'it': '{name} e altri {count} smettono di usare questa skill.',
        'ja': '{name} ともう {count} 体がこのスキルの使用を停止します。',
        'ko': '{name} 외 {count}개가 이 스킬 사용을 중단합니다.',
        'pt-BR': '{name} e mais {count} param de usar esta habilidade.',
        'ru': '{name} и ещё {count} перестанут использовать этот навык.',
        'zh-Hans': '{name} 和另外 {count} 个将不再使用这个技能。',
        'zh-Hant': '{name} 和另外 {count} 個將不再使用這個技能。',
    }),
    ('Not on any agent', {
        'ar': 'ليس على أي وكيل',
        'de': 'Bei keinem Agenten',
        'es': 'En ningún agente',
        'fr': 'Sur aucun agent',
        'it': 'Su nessun agente',
        'ja': 'どのエージェントにもなし',
        'ko': '에이전트 없음',
        'pt-BR': 'Em nenhum agente',
        'ru': 'Ни у одного агента',
        'zh-Hans': '未在任何智能体上',
        'zh-Hant': '未在任何智慧體上',
    }),
    ('not on any agent', {
        'ar': 'ليس على أي وكيل',
        'de': 'bei keinem Agenten',
        'es': 'en ningún agente',
        'fr': 'sur aucun agent',
        'it': 'su nessun agente',
        'ja': 'どのエージェントにもなし',
        'ko': '에이전트 없음',
        'pt-BR': 'em nenhum agente',
        'ru': 'ни у одного агента',
        'zh-Hans': '未在任何智能体上',
        'zh-Hant': '未在任何智慧體上',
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
