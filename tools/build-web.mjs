import { execFileSync } from 'node:child_process'
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { gzipSync } from 'node:zlib'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const cwd = fileURLToPath(new URL('../native/', import.meta.url))
const run = (cmd, args, env) => execFileSync(cmd, args, { cwd, stdio: 'inherit', env })
const lock = readFileSync(new URL('../native/Cargo.lock', import.meta.url), 'utf8')
const version = lock.match(/name = "wasm-bindgen"\nversion = "([^"]+)"/)[1]
try {
  if (execFileSync('wasm-bindgen', ['--version'], { cwd, encoding: 'utf8' }).trim() !== 'wasm-bindgen ' + version)
    throw Error()
} catch {
  throw Error('Run cargo install wasm-bindgen-cli --locked --version ' + version + ' from native/')
}
const rustflags = [process.env.RUSTFLAGS, '-C target-feature=+simd128'].filter(Boolean).join(' ')
run('cargo', ['build', '--release', '--locked', '--target', 'wasm32-unknown-unknown'], {
  ...process.env,
  RUSTFLAGS: rustflags,
})
const out = new URL('../dist/web/', import.meta.url)
rmSync(out, { recursive: true, force: true })
mkdirSync(out, { recursive: true })
// Function names are only needed for debugging. Omit this large section from the browser bundle.
run('wasm-bindgen', ['--target', 'web', '--no-typescript', '--remove-name-section', '--out-dir', fileURLToPath(out),
  'target/wasm32-unknown-unknown/release/misa.wasm'])
cpSync(new URL('../web/', import.meta.url), out, { recursive: true })

// Rune has no public CPU resolution setting. Adapt only its two wasm-bindgen
// reads so the browser's own screen and resize APIs retain native values.
const bindings = new URL('misa.js', out)
let glue = readFileSync(bindings, 'utf8')
for (const [read, replacement] of [
  ['arg0.devicePixelRatio', 'window.misa.pixelRatio()'],
  ['arg0.devicePixelContentBoxSize', 'window.misa.pixelBoxes(arg0)'],
]) {
  if (glue.split(read).length !== 2) throw Error(`Check Rune's generated binding for ${read}`)
  glue = glue.replace(read, replacement)
}
writeFileSync(new URL('misa-cpu.js', out), glue)

// Use the complete Inter faces that match Rune's embedded first-frame subsets.
const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--format-version', '1', '--locked',
  '--filter-platform', 'wasm32-unknown-unknown'], { cwd, encoding: 'utf8', maxBuffer: 16 << 20 }))
const rune = metadata.packages.find(pkg => pkg.name === 'rune')
for (const face of ['Inter-Regular.ttf', 'Inter-Medium.ttf', 'Inter-SemiBold.ttf']) {
  cpSync(join(dirname(rune.manifest_path), 'assets/web', face), new URL(face, out))
}
const fonts = ['SourceSerif4.ttf', 'AlloVariable.ttf', 'Bitter.ttf', 'LexendDeca.ttf']
for (const file of [...fonts, 'Allo-OFL.txt', 'SourceSerif4-OFL.txt', 'Bitter-OFL.txt', 'LexendDeca-OFL.txt', 'Inter-LICENSE.txt']) {
  cpSync(new URL('../themes/' + file, import.meta.url), new URL(file, out))
}
for (const name of ['misa_bg.wasm', 'misa.js', 'misa-cpu.js', ...fonts]) {
  writeFileSync(new URL(name + '.gz', out), gzipSync(readFileSync(new URL(name, out))))
}
