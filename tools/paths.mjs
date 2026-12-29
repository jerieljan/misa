import { existsSync, readFileSync } from 'node:fs'
import { isAbsolute, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { parse, printParseErrorCode } from 'jsonc-parser'

export const ENGINE_ROOT = fileURLToPath(new URL('..', import.meta.url))
export const ARTWORK_FILES = ['church.jpg', 'chapel.jpg', 'products.jpg', 'poster.jpg']

export function readConfig() {
  const { XDG_CONFIG_HOME, APPDATA, HOME } = process.env
  const base = [XDG_CONFIG_HOME, APPDATA].find(path => path && isAbsolute(path))
    ?? (HOME && resolve(HOME, '.config'))
  if (!base) return {}
  const dir = resolve(base, 'misa')
  const file = resolve(dir, 'config.jsonc')
  let source
  try {
    source = readFileSync(file, 'utf8')
  } catch (error) {
    if (error.code === 'ENOENT') return {}
    throw error
  }
  const errors = []
  const config = parse(source, errors, { allowTrailingComma: true })
  if (errors.length) {
    const { error, offset } = errors[0]
    const line = source.slice(0, offset).split('\n').length
    throw Error(`${file}:${line}: ${printParseErrorCode(error)}`)
  }
  if (!config || typeof config !== 'object' || Array.isArray(config))
    throw Error(`${file} must contain a JSON object`)
  for (const key of ['data', 'out', 'artwork', 'desktop_theme']) {
    if (config[key] != null && (typeof config[key] !== 'string' || !config[key].trim()))
      throw Error(`${file}: "${key}" must be a non-empty string`)
  }
  for (const key of ['lan', 'remote_presenter']) {
    if (Object.hasOwn(config, key) && typeof config[key] !== 'boolean')
      throw Error(`${file}: "${key}" must be true or false`)
  }
  return {
    data: config.data && resolve(dir, config.data),
    out: config.out && resolve(dir, config.out),
    artwork: config.artwork && resolve(dir, config.artwork),
    lan: config.lan,
    remote_presenter: config.remote_presenter,
  }
}

export function resolveDataPaths(options = {}, userConfig) {
  const dataOverride = options.data ?? process.env.MISA_DATA
  const config = dataOverride === undefined ? (userConfig ?? readConfig()) : {}
  const rawData = dataOverride ?? config.data
  const defaultData = existsSync(resolve(ENGINE_ROOT, 'presentations'))
    ? ENGINE_ROOT
    : resolve(ENGINE_ROOT, 'examples/sample-library')
  const dataDir = rawData ? resolve(rawData) : defaultData
  const presentationsDir = resolve(dataDir, 'presentations')
  const rawOut = options.out ?? process.env.MISA_OUT ?? config.out
  const outDir = rawOut ? resolve(rawOut) : resolve(dataDir, 'dist')
  const libraryDir = resolve(dataDir, 'library')
  const rawArtwork = options.artwork ?? process.env.MISA_ARTWORK ?? config.artwork
  const artworkDir =
    [rawArtwork && resolve(rawArtwork), resolve(dataDir, 'artwork'), resolve(dataDir, 'themes/service')]
      .filter(Boolean)
      .find((dir) => existsSync(dir)) || null

  return {
    engineRoot: ENGINE_ROOT,
    dataDir,
    presentationsDir,
    outDir,
    libraryDir,
    artworkDir,
  }
}
