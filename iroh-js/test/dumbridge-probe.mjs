// dumbridge fork smoke probe. Run against a locally-present iroh.<abi>.node:
//   node test/dumbridge-probe.mjs
//
// Asserts the artifact loads, that the fork's proxy/CA API surface exists
// (a stock @number0/iroh binding reports `undefined` for these), and that a
// real FFI roundtrip works. This is the release gate for every platform
// artifact — a binary that builds but cannot load or lacks the patch fails
// here, not on a user's machine.
import assert from 'node:assert'
import { createRequire } from 'node:module'

const require = createRequire(import.meta.url)

const manifest = require('../package.json')
assert.equal(manifest.name, 'dumbridge-iroh', `package.json name is ${manifest.name}`)

const binding = require('../index.js')
const { Endpoint, SecretKey } = binding

// Stock FFI roundtrip: allocate in Rust, cross the boundary both ways.
const secret = SecretKey.generate()
assert.equal(secret.toBytes().length, 32)
assert.equal(secret.public().toBytes().length, 32)

// Fork surface: these methods only exist on the patched binding.
const builder = Endpoint.builder()
for (const method of ['proxyUrl', 'proxyFromEnv', 'caExtraRootsPem']) {
  assert.equal(typeof builder[method], 'function', `EndpointBuilder.${method} missing — stock binding?`)
}

// Exercise the Rust paths, not just the JS surface.
builder.proxyUrl('http://127.0.0.1:8080')
assert.throws(() => Endpoint.builder().proxyUrl('::not a url::'))

const PROBE_CA_PEM = `-----BEGIN CERTIFICATE-----
MIIBjjCCATWgAwIBAgIUArFVFDVWNAGPtfcuoNJk97VbdHYwCgYIKoZIzj0EAwIw
HTEbMBkGA1UEAwwSZHVtYnJpZGdlLXByb2JlLWNhMB4XDTI2MDcxOTAwMDgzNFoX
DTM2MDcxNjAwMDgzNFowHTEbMBkGA1UEAwwSZHVtYnJpZGdlLXByb2JlLWNhMFkw
EwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEkmfTfkY/xX0iv3To6lG2qCdq2Xp9JNor
Cgpci5VVV4suc0JT2/4dr2NX1wvuM4tfOFg8gVH+35CF+0YyhslqRKNTMFEwHQYD
VR0OBBYEFKfo+QWQbbw/x5CCn0B5L+KbZ15CMB8GA1UdIwQYMBaAFKfo+QWQbbw/
x5CCn0B5L+KbZ15CMA8GA1UdEwEB/wQFMAMBAf8wCgYIKoZIzj0EAwIDRwAwRAIg
HZC0xLNsCGR4HNOqO9TCil5unVc8NELpkHD52l9lPooCIH4rFH34f8BYdNzVNLa9
4IrL8hrlpe8hi/nWa4Kxy69A
-----END CERTIFICATE-----`
builder.caExtraRootsPem(PROBE_CA_PEM)
assert.throws(() => Endpoint.builder().caExtraRootsPem('not a pem'))

console.log('dumbridge-probe: OK (binding loads, proxyUrl + caExtraRootsPem live)')
