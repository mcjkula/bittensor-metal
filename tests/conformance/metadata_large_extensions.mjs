import { readFileSync } from "node:fs"
import { metadata } from "../../references/polkadot-api/packages/substrate-bindings/dist/index.js"

const decoded = metadata.dec(new Uint8Array(readFileSync(process.argv[2])))
if (decoded.metadata.tag !== "v16") throw new Error("expected V16 source")
const source = decoded.metadata.value
const units = source.lookup.filter(
  (type) => type.def.tag === "tuple" && type.def.value.length === 0,
)
if (units.length !== 1) throw new Error("ambiguous unit type")
const extensions = source.extrinsic.signedExtensions
const versions = source.extrinsic.signedExtensionsByVersion
if (versions.length !== 1 || versions[0][0] !== 0)
  throw new Error("unexpected transaction extension version")
for (let index = 0; index < 2048; index++) {
  versions[0][1].push(extensions.length)
  extensions.push({
    identifier: `Extension${index}`,
    type: units[0].id,
    additionalSigned: units[0].id,
  })
}
process.stdout.write(metadata.enc(decoded))
