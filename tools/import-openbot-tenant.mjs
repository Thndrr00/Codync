#!/usr/bin/env node
// Imports an OpenBot tenant package's agents as Codync ready-made bot profiles. Run it from the
// repository root with the package directory as the argument:
//
//   node tools/import-openbot-tenant.mjs ../customer
//
// It reads `agents.yaml` (or `agents.yml`) and every `.yaml`/`.yml` file in `agents/`, the format
// `CopilotKit/OpenBot` documents for tenant packages, and writes
// `host/src/market/openbot/tenant.json`, which is committed. Only the YAML those files use is
// understood: mappings, lists, plain and quoted scalars, comments, folded (`>-`) and literal (`|`)
// block scalars, and `${NAME}`/`${NAME:-fallback}` placeholders. Anything else fails with its file
// and line. The environment is never read: a placeholder without a fallback is an error, and a
// remote agent whose endpoint expands to nothing is left out, as OpenBot's own loader does. One
// agent that fails is reported and skipped; the others are written.
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { isIP } from 'node:net'
import { basename, join, relative, resolve } from 'node:path'

const argument = process.argv[2]
if (!argument) {
    console.error('usage: node tools/import-openbot-tenant.mjs <tenant package directory>')
    process.exit(1)
}
const root = resolve(argument)
let rootInfo
try {
    rootInfo = statSync(root)
} catch {
    console.error(`${argument} does not exist`)
    process.exit(1)
}
if (!rootInfo.isDirectory()) {
    console.error(`${argument} is not a directory`)
    process.exit(1)
}
const output = resolve('host/src/market/openbot/tenant.json')

/** Codync avatar colors, in the order a hue runs through them. */
const COLORS = [
    [20, 'red'],
    [45, 'orange'],
    [70, 'yellow'],
    [160, 'green'],
    [195, 'cyan'],
    [240, 'blue'],
    [280, 'violet'],
    [330, 'magenta'],
    [360, 'red'],
]
const SHAPES = ['blob', 'pebble', 'squircle', 'tablet', 'wedge', 'hex', 'cloud', 'teardrop']
/** OpenBot's agent types and the label Codync keeps for each one. */
const FRAMEWORKS = { 'built-in': null, 'remote-ag-ui': 'AG-UI', 'remote-mastra': 'Mastra' }

const colorFor = (hue) => COLORS.find(([end]) => hue < end)?.[1] ?? 'gray'
const hashOf = (text) => {
    let hash = 0
    for (const char of text) hash = (hash * 31 + char.charCodeAt(0)) >>> 0
    return hash
}

/** A safe id part: lowercase letters, digits and single dashes. */
const slug = (text) =>
    text
        .normalize('NFKD')
        .replace(/[\u0300-\u036f]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/^-+|-+$/g, '') || 'item'

/** Whether `text` is already a slug: lowercase letters and digits in single-dash groups. */
const isSlug = (text) => text.length > 0 && text.length <= 64 && text.split('-').every((part) => /^[a-z0-9]+$/.test(part))

class ImportError extends Error {
    constructor(file, line, message) {
        super(message)
        this.file = file
        this.line = line
    }
}

/** Trims a comment that starts outside a quoted string; `#` inside a value stays. */
function withoutComment(text) {
    let quote = null
    for (let index = 0; index < text.length; index += 1) {
        const char = text[index]
        if (quote === "'") {
            if (char === "'" && text[index + 1] === "'") index += 1
            else if (char === "'") quote = null
        } else if (quote === '"') {
            if (char === '\\') index += 1
            else if (char === '"') quote = null
        } else if (char === "'" || char === '"') {
            quote = char
        } else if (char === '#' && (index === 0 || /\s/.test(text[index - 1]))) {
            return text.slice(0, index)
        }
    }
    return text
}

/** The YAML subset's parser: one document, block mappings and sequences, and block scalars. */
class Parser {
    constructor(text, file) {
        this.file = file
        this.lines = text
            .replace(/^\uFEFF/, '')
            .replace(/\r\n?/g, '\n')
            .split('\n')
            .map((raw, index) => ({ raw, number: index + 1 }))
        this.at = 0
        /** The line each parsed mapping or sequence came from, for per-agent errors. */
        this.lineOf = new WeakMap()
    }

    fail(line, message) {
        throw new ImportError(this.file, line, message)
    }

    /** The next line with real content (blank lines and whole-line comments are skipped). */
    peek() {
        while (this.at < this.lines.length) {
            const { raw, number } = this.lines[this.at]
            const indent = raw.length - raw.trimStart().length
            if (raw.slice(0, indent).includes('\t')) this.fail(number, 'tabs are not allowed in indentation')
            const content = withoutComment(raw.slice(indent)).trimEnd()
            if (content.trim() === '') {
                this.at += 1
                continue
            }
            return { number, indent, text: content.trimStart(), raw }
        }
        return null
    }

    take() {
        const line = this.peek()
        if (line) this.at += 1
        return line
    }

    parse() {
        let line = this.peek()
        if (!line) return null
        if (line.text.startsWith('%')) this.fail(line.number, 'YAML directives are not supported')
        if (line.text === '---') {
            this.take()
            line = this.peek()
            if (!line) return null
        }
        if (line.text === '...') this.fail(line.number, 'document end markers are not supported')
        if (line.indent !== 0) this.fail(line.number, 'the document must start at column 1')
        const value = this.parseBlock(0)
        const rest = this.peek()
        if (rest) {
            if (rest.text === '---') this.fail(rest.number, 'multiple YAML documents are not supported')
            this.fail(rest.number, 'unexpected content after the document')
        }
        return value
    }

    parseBlock(indent) {
        const line = this.peek()
        if (!line) return null
        if (line.indent !== indent) this.fail(line.number, `expected ${indent} spaces of indentation`)
        return line.text === '-' || line.text.startsWith('- ') ? this.parseSequence(indent) : this.parseMapping(indent)
    }

    parseSequence(indent) {
        const items = []
        this.lineOf.set(items, this.peek()?.number ?? 1)
        while (true) {
            const line = this.peek()
            if (!line || line.indent < indent) break
            if (line.indent > indent) this.fail(line.number, 'a list item is indented too far')
            if (line.text !== '-' && !line.text.startsWith('- ')) break
            this.take()
            const rest = line.text.slice(1).trimStart()
            if (rest === '') {
                const next = this.peek()
                items.push(next && next.indent > indent ? this.parseBlock(next.indent) : null)
            } else if (this.isMappingStart(rest)) {
                const keyIndent = indent + (line.text.length - rest.length)
                const entry = {}
                this.lineOf.set(entry, line.number)
                this.parsePair(entry, rest, line.number, keyIndent)
                this.parseMappingInto(entry, keyIndent)
                items.push(entry)
            } else {
                items.push(this.parseValue(rest, line.number, indent))
            }
        }
        return items
    }

    parseMapping(indent) {
        const mapping = {}
        this.lineOf.set(mapping, this.peek()?.number ?? 1)
        this.parseMappingInto(mapping, indent)
        return mapping
    }

    parseMappingInto(mapping, indent) {
        while (true) {
            const line = this.peek()
            if (!line || line.indent < indent) break
            if (line.indent > indent) this.fail(line.number, 'a mapping key is indented too far')
            if (line.text === '-' || line.text.startsWith('- ')) this.fail(line.number, 'a list item is not allowed here')
            this.take()
            this.parsePair(mapping, line.text, line.number, indent)
        }
    }

    parsePair(mapping, text, number, indent) {
        const split = this.splitKey(text, number)
        if (Object.prototype.hasOwnProperty.call(mapping, split.key)) this.fail(number, `duplicate key "${split.key}"`)
        mapping[split.key] = this.parseValue(split.value, number, indent)
    }

    splitKey(text, number) {
        let quote = null
        for (let index = 0; index < text.length; index += 1) {
            const char = text[index]
            if (quote === "'") {
                if (char === "'" && text[index + 1] === "'") index += 1
                else if (char === "'") quote = null
            } else if (quote === '"') {
                if (char === '\\') index += 1
                else if (char === '"') quote = null
            } else if (char === "'" || char === '"') {
                quote = char
            } else if (char === ':' && (index + 1 === text.length || /\s/.test(text[index + 1]))) {
                const key = this.unquote(text.slice(0, index).trim(), number)
                if (key === '') this.fail(number, 'a key is empty')
                return { key, value: text.slice(index + 1).trimStart() }
            }
        }
        this.fail(number, 'expected "key: value"')
    }

    parseValue(value, number, indent) {
        if (value === '') {
            const next = this.peek()
            return next && next.indent > indent ? this.parseBlock(next.indent) : null
        }
        if (value[0] === '>' || value[0] === '|') return this.parseBlockScalar(value, number, indent)
        if (value[0] === "'" || value[0] === '"') return this.parseQuoted(value, number)
        if (/^[&*![{]>%@`]/.test(value) || value.startsWith('? ') || value === '?' || value.startsWith('- ')) {
            this.fail(number, `unsupported YAML construct: ${value[0]}`)
        }
        return this.parseScalar(value, number)
    }

    parseScalar(text, number) {
        const value = text.trim()
        if (value === 'null' || value === '~' || value === 'Null' || value === 'NULL') return null
        if (/^[&*![{]>%@`]/.test(value) || value.startsWith('? ') || value === '?' || value.startsWith('- ')) {
            this.fail(number, `unsupported YAML construct: ${value[0]}`)
        }
        if (value.endsWith(':') || value.includes(': ')) {
            this.fail(number, 'a plain value cannot contain a mapping')
        }
        return value
    }

    parseQuoted(text, number) {
        const quote = text[0]
        let out = ''
        for (let index = 1; index < text.length; index += 1) {
            const char = text[index]
            if (quote === "'") {
                if (char === "'" && text[index + 1] === "'") {
                    out += "'"
                    index += 1
                } else if (char === "'") {
                    if (text.slice(index + 1).trim() !== '') this.fail(number, 'unexpected text after a quoted value')
                    return out
                } else {
                    out += char
                }
                continue
            }
            if (char === '"') {
                if (text.slice(index + 1).trim() !== '') this.fail(number, 'unexpected text after a quoted value')
                return out
            }
            if (char !== '\\') {
                out += char
                continue
            }
            index += 1
            const escaped = text[index]
            const simple = { n: '\n', t: '\t', r: '\r', '"': '"', '\\': '\\', '/': '/', b: '\b', f: '\f', 0: '\0' }
            if (escaped in simple) {
                out += simple[escaped]
            } else if (escaped === 'u' || escaped === 'x') {
                const size = escaped === 'u' ? 4 : 2
                const digits = text.slice(index + 1, index + 1 + size)
                if (!new RegExp(`^[0-9a-fA-F]{${size}}$`).test(digits)) this.fail(number, 'a bad escape')
                out += String.fromCodePoint(Number.parseInt(digits, 16))
                index += size
            } else {
                this.fail(number, `unsupported escape "\\${escaped ?? ''}"`)
            }
        }
        this.fail(number, 'a quoted value does not close')
    }

    parseBlockScalar(header, number, indent) {
        const match = /^([>|])([-+]?)$/.exec(header)
        if (!match) this.fail(number, `unsupported block scalar header "${header}"`)
        const [, style, chomp] = match
        if (chomp === '+') this.fail(number, 'block scalars with "+" are not supported')
        const body = []
        let contentIndent = null
        while (this.at < this.lines.length) {
            const { raw, number: lineNumber } = this.lines[this.at]
            if (raw.trim() === '') {
                body.push('')
                this.at += 1
                continue
            }
            const lineIndent = raw.length - raw.trimStart().length
            if (raw.slice(0, lineIndent).includes('\t')) this.fail(lineNumber, 'tabs are not allowed in indentation')
            if (lineIndent <= indent) break
            contentIndent ??= lineIndent
            if (lineIndent < contentIndent) this.fail(lineNumber, 'a block scalar line is indented too far left')
            if (lineIndent > contentIndent) {
                this.fail(lineNumber, 'a more-indented line in a block scalar is not supported')
            }
            body.push(raw.slice(contentIndent))
            this.at += 1
        }
        while (body.length && body[body.length - 1] === '') body.pop()
        let text = style === '|' ? body.join('\n') : this.fold(body)
        text = chomp === '-' ? text.replace(/\n+$/, '') : `${text.replace(/\n+$/, '')}\n`
        return text
    }

    fold(lines) {
        let out = ''
        for (const line of lines) {
            if (line === '') {
                out += '\n'
            } else {
                if (out !== '' && !out.endsWith('\n')) out += ' '
                out += line
            }
        }
        return out
    }

    isMappingStart(text) {
        try {
            this.splitKey(text, 0)
            return true
        } catch {
            return false
        }
    }

    unquote(text, number) {
        if (text[0] === '"' || text[0] === "'") return this.parseQuoted(text, number)
        return text
    }
}

/** Resolves `${NAME}` and `${NAME:-fallback}` from the file alone; it never reads the environment. */
function interpolate(value, file, line) {
    const unresolved = []
    const out = value.replace(/\$\{([A-Za-z_][A-Za-z0-9_]*)(?::-([^}]*))?\}/g, (_, name, fallback) => {
        if (fallback !== undefined) return fallback
        unresolved.push(name)
        return ''
    })
    if (/\$\{/.test(out)) throw new ImportError(file, line, 'a placeholder is not closed or nests')
    if (unresolved.length) {
        throw new ImportError(file, line, `"${unresolved.join('", "')}" has no value or fallback; the environment is not read`)
    }
    return out
}

/** An endpoint as Codync will accept it: HTTPS anywhere, HTTP only on this computer. */
function checkedEndpoint(value, file, line) {
    let url
    try {
        url = new URL(value)
    } catch {
        throw new ImportError(file, line, `an endpoint is not an absolute URL: ${value}`)
    }
    if (url.username || url.password || url.search || url.hash) {
        throw new ImportError(file, line, `an endpoint cannot contain credentials, a query or a fragment: ${value}`)
    }
    const host = url.hostname.replace(/^\[|\]$/g, '')
    const loopback = host === 'localhost' || (isIP(host) === 4 && host.startsWith('127.')) || host === '::1'
    if (!(url.protocol === 'https:' || (url.protocol === 'http:' && loopback))) {
        throw new ImportError(file, line, `an endpoint requires HTTPS, except HTTP on localhost or a loopback IP: ${value}`)
    }
    return value
}

function oneLine(text, label, max, file, line) {
    const value = text.trim()
    if (value === '' || value.length > max || /[\u0000-\u001f\u007f]/.test(value)) {
        throw new ImportError(file, line, `a profile needs a ${label} of at most ${max} characters on one line`)
    }
    return value
}

const REQUIRED = ['id', 'name', 'title', 'type']
const KNOWN = new Set([
    ...REQUIRED,
    'description',
    'role_description',
    'avatar_seed',
    'system_prompt',
    'skills',
    'endpoint',
    'remote_agent_id',
])

/** One agent's YAML mapping as the host's imported profile, or a thrown `ImportError`. */
function profile(agent, file, line, packageName) {
    if (agent === null || typeof agent !== 'object' || Array.isArray(agent)) {
        throw new ImportError(file, line, 'an agent must be a mapping')
    }
    const unknown = Object.keys(agent).filter((key) => !KNOWN.has(key))
    if (unknown.length) throw new ImportError(file, line, `unsupported agent field ${unknown.join(', ')}`)
    for (const key of REQUIRED) {
        if (typeof agent[key] !== 'string' || agent[key].trim() === '') {
            throw new ImportError(file, line, `an agent needs a non-empty ${key}`)
        }
    }
    const type = interpolate(agent.type, file, line).trim()
    if (!Object.prototype.hasOwnProperty.call(FRAMEWORKS, type)) {
        throw new ImportError(file, line, `an agent's type is "${type}", which is not built-in, remote-ag-ui or remote-mastra`)
    }
    const kind = type
    const id = interpolate(agent.id, file, line).trim()
    if (!isSlug(id)) throw new ImportError(file, line, `an agent id must be lowercase letters, digits and single dashes: ${id}`)
    if (typeof (agent.role_description ?? agent.description) !== 'string') {
        throw new ImportError(file, line, 'an agent needs a role_description or description')
    }
    const role = oneLine(
        interpolate(agent.role_description ?? agent.description, file, line),
        'role_description or description',
        2000,
        file,
        line,
    )
    const name = oneLine(interpolate(agent.name, file, line), 'name', 120, file, line)
    const title = oneLine(interpolate(agent.title, file, line), 'title', 120, file, line)
    if (agent.endpoint != null && typeof agent.endpoint !== 'string') {
        throw new ImportError(file, line, 'an endpoint must be a string')
    }
    if (agent.avatar_seed != null && typeof agent.avatar_seed !== 'string') {
        throw new ImportError(file, line, 'an avatar_seed must be a string')
    }
    if (agent.remote_agent_id != null && typeof agent.remote_agent_id !== 'string') {
        throw new ImportError(file, line, 'a remote_agent_id must be a string')
    }
    const endpoint = agent.endpoint == null ? '' : interpolate(agent.endpoint, file, line).trim()
    let instructions = null
    if (kind === 'built-in') {
        if (endpoint !== '') throw new ImportError(file, line, 'a built-in agent has no endpoint')
        if (typeof agent.system_prompt !== 'string' || agent.system_prompt.trim() === '') {
            throw new ImportError(file, line, 'a built-in agent needs a system_prompt')
        }
        instructions = interpolate(agent.system_prompt, file, line).replace(/\n+$/, '').trim()
        if (instructions.length > 8000) throw new ImportError(file, line, 'a system_prompt is at most 8000 characters')
    } else {
        if (agent.system_prompt != null) {
            throw new ImportError(file, line, 'a remote agent has no system_prompt; its role_description is its brief')
        }
        if (endpoint === '') return null // OpenBot leaves an unconfigured remote agent out.
        checkedEndpoint(endpoint, file, line)
    }
    let skills = []
    if (agent.skills != null) {
        if (!Array.isArray(agent.skills) || agent.skills.length > 40) {
            throw new ImportError(file, line, 'skills must be a list of at most 40 names')
        }
        skills = agent.skills.map((skill) => {
            if (typeof skill !== 'string') throw new ImportError(file, line, 'skills must be a list of names')
            const value = interpolate(skill, file, line).trim()
            if (!isSlug(value)) throw new ImportError(file, line, `a skill must be a slug: ${value}`)
            return value
        })
        if (new Set(skills).size !== skills.length) throw new ImportError(file, line, 'an agent lists a skill twice')
    }
    if (kind !== 'remote-mastra' && agent.remote_agent_id != null) {
        throw new ImportError(file, line, 'remote_agent_id is for a remote-mastra agent')
    }
    const remoteAgentId =
        kind === 'remote-mastra' && agent.remote_agent_id != null
            ? interpolate(agent.remote_agent_id, file, line).trim()
            : ''
    if (remoteAgentId.length > 120 || /[\u0000-\u001f\u007f]/.test(remoteAgentId)) {
        throw new ImportError(file, line, 'a remote_agent_id is at most 120 characters on one line')
    }
    const seed = interpolate(agent.avatar_seed ?? id, file, line).trim() || id
    const hue = hashOf(seed) % 360
    const stableId = `tenant-${packageName}-${id}`
    if (stableId.length > 120) {
        throw new ImportError(file, line, 'the package and agent ids make a profile id longer than 120 characters')
    }
    const packagePath = argument.replace(/\\/g, '/').replace(/\/+$/, '') || '.'
    return {
        id: stableId,
        name,
        title,
        roleDescription: role,
        kind,
        instructions,
        endpoint: endpoint || null,
        framework: FRAMEWORKS[kind],
        remoteAgentId: remoteAgentId || null,
        skills,
        requiredPermissions: { shell: false, connectors: false, routines: false },
        source: { package: packageName, path: packagePath, file: relative(root, file).split('\\').join('/') },
        avatarColor: colorFor(hue),
        avatarShape: SHAPES[hashOf(seed) % SHAPES.length],
    }
}

/** Every agent a package file declares: a list under `agents:` or one agent mapping at the root. */
function agentsIn(document, file, line) {
    if (!document || typeof document !== 'object' || Array.isArray(document)) {
        throw new ImportError(file, line, 'the root must be a mapping')
    }
    if (!Object.prototype.hasOwnProperty.call(document, 'agents')) return [document]
    const rest = Object.keys(document).filter((key) => key !== 'agents')
    if (rest.length) throw new ImportError(file, line, `unsupported top-level key ${rest.join(', ')}`)
    if (!Array.isArray(document.agents)) throw new ImportError(file, line, 'agents must be a list')
    return document.agents
}

function existingFile(path) {
    try {
        return statSync(path).isFile()
    } catch {
        return false
    }
}

const packageFiles = []
for (const name of ['agents.yaml', 'agents.yml']) {
    const path = join(root, name)
    if (existingFile(path)) {
        packageFiles.push(path)
        break
    }
}
const agentsDir = join(root, 'agents')
try {
    if (statSync(agentsDir).isDirectory()) {
        for (const name of readdirSync(agentsDir).sort()) {
            const path = join(agentsDir, name)
            if ((name.endsWith('.yaml') || name.endsWith('.yml')) && existingFile(path)) packageFiles.push(path)
        }
    }
} catch {
    // No agents/ directory.
}
if (packageFiles.length === 0) {
    console.error(`${relative(process.cwd(), root)} has no agents.yaml or agents/ directory`)
    process.exit(1)
}

const packageName = slug(basename(root))
if (!isSlug(packageName) || packageName.length > 64) {
    console.error('the package directory name must be a slug of at most 64 characters')
    process.exit(1)
}
const seen = new Map()
const profiles = []
const errors = []
let found = 0
for (const file of packageFiles) {
    let parser
    let document
    try {
        parser = new Parser(readFileSync(file, 'utf8'), file)
        document = parser.parse()
    } catch (error) {
        errors.push(error instanceof ImportError ? error : new ImportError(file, 1, String(error.message)))
        continue
    }
    let agents
    try {
        agents = agentsIn(document, file, parser.lineOf.get(document) ?? 1)
    } catch (error) {
        errors.push(error)
        continue
    }
    for (const agent of agents) {
        found += 1
        const line = parser.lineOf.get(agent) ?? 1
        try {
            const imported = profile(agent, file, line, packageName)
            if (imported === null) {
                console.warn(`${relative(process.cwd(), file)}:${line}: skipped a remote agent with no endpoint`)
                continue
            }
            if (seen.has(imported.id)) {
                throw new ImportError(
                    file,
                    line,
                    `agent "${imported.id}" is already declared in ${relative(process.cwd(), seen.get(imported.id))}`,
                )
            }
            seen.set(imported.id, file)
            profiles.push(imported)
        } catch (error) {
            errors.push(error instanceof ImportError ? error : new ImportError(file, line, String(error.message)))
        }
    }
}

for (const error of errors) {
    console.error(`${relative(process.cwd(), error.file)}:${error.line}: ${error.message}`)
}
if (found === 0) {
    console.error(`no agents found in ${relative(process.cwd(), root)}`)
    process.exit(1)
}
writeFileSync(output, `${JSON.stringify({ package: packageName, profiles }, null, 2)}\n`)
console.log(`imported ${profiles.length} of ${found} agents from ${relative(process.cwd(), root)} into ${relative(process.cwd(), output)}`)
if (errors.length) {
    console.error(`${errors.length} agent(s) or file(s) failed`)
    process.exit(1)
}
