import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

export const ENGINE_ROOT = fileURLToPath(new URL('..', import.meta.url))
export const ARTWORK_FILES = ['church.jpg', 'chapel.jpg', 'products.jpg', 'poster.jpg']

export function resolveDataPaths(options = {}) {
  const rawData = options.data ?? process.env.MISA_DATA
  const defaultData = existsSync(resolve(ENGINE_ROOT, 'presentations'))
    ? ENGINE_ROOT
    : resolve(ENGINE_ROOT, 'examples/sample-library')
  const dataDir = rawData ? resolve(rawData) : defaultData
  const presentationsDir = resolve(dataDir, 'presentations')
  const rawOut = options.out ?? process.env.MISA_OUT
  const outDir = rawOut ? resolve(rawOut) : resolve(dataDir, 'dist')
  const libraryDir = resolve(dataDir, 'library')
  const rawArtwork = options.artwork ?? process.env.MISA_ARTWORK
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
