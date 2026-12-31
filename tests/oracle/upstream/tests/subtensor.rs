//! The `subtensor` crate against Subtensor's own definitions, encoded by `parity-scale-codec`.
//!
//! Weights: `weights::commit_hash` against `get_commit_hash` of
//! `pallets/subtensor/src/subnets/weights.rs`, the BLAKE2b-256 digest of the SCALE tuple
//! `(AccountId32, NetUidStorageIndex, &[u16], &[u16], &[u16], u64)`, under drawn hotkeys, indices,
//! version keys and collections of every length up to 80 and at the compact boundaries 63, 64,
//! 16,383 and 16,384. `weights::mechanism_storage_index` and its split against
//! `get_mechanism_storage_index` and `get_netuid` with `GLOBAL_MAX_SUBNET_COUNT` 4,096 over every
//! subnet below that count and every mechanism below 16, and the split over every `u16`.
//!
//! Versioned orders: `versioned_order::Order` over drawn `pallet_limit_orders::VersionedOrder`
//! values of both versions, encoded field by field with parity-scale-codec as the pallet's
//! `Encode` derive writes them. Each order binds, writes its raw payload as the encoding, its
//! wrapped payload as BLAKE2b-256 of it between `<Bytes>` and `</Bytes>`, and its readable payload
//! as the TAO.com text written here with addresses from bs58 under the Substrate checksum; its
//! message is the readable text, or its BLAKE2b-256 above 256 bytes; and an ed25519-dalek or
//! schnorrkel signature over the message encodes as the `MultiSignature` variant and the
//! signature. Out-of-range fields, the root subnet and a foreign signer are each refused.
//!
//! Call preimages: `call_preimage::count`, `relate` and `admit` over drawn `RuntimeCall` values
//! encoded with parity-scale-codec as the runtime's derived `Encode` writes them: each of the
//! six calls of `pallet_multisig` and `pallet_subtensor_proxy` that names another call by its
//! hash, alone or inside `Utility::batch` among unrelated calls, with drawn signatories,
//! timepoints, weights and `MultiAddress` forms. Each relation's containing call is the
//! upstream encoding of that call at its offset, its hash is the hash it names, and a
//! `System::remark` preimage admitted through its proof value hashes to the BLAKE2b-256 of its
//! upstream encoding.

use blake2::Digest as _;
use ed25519_dalek::{Signer as _, SigningKey};
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::wire::DigestFields;
use bittensor_metadata::registry::TypeId;
use parity_scale_codec::{Compact, Encode};
use schnorrkel::{ExpansionMode, MiniSecretKey};
use bittensor_subtensor::call_preimage::{self, RELATION_BYTES, Relation};
use bittensor_subtensor::versioned_order::{Order, OrderError, SigningForm};
use bittensor_subtensor::weights::{self, NetUid, NetUidStorageIndex};
use subtensor_metadata::METADATA;
use testing::SplitMix64;
use bittensor_weights::{Uid, Weight};

/// The seed of the drawn commit hashes; a disagreement replays from it.
const SEED: u64 = 0x5355_4254_454E_534F;
/// Drawn commit hashes.
const DRAWS: usize = 4000;
/// The longest drawn collection.
const MAX_DRAWN: u64 = 80;
/// Subtensor's `GLOBAL_MAX_SUBNET_COUNT`.
const GLOBAL_MAX_SUBNET_COUNT: u16 = 4096;
/// Mechanisms a subnet may have, `MaxMechanismCount` of the runtime.
const MECHANISMS: u8 = 16;

/// Subtensor's `get_commit_hash`.
fn upstream_commit_hash(
    who: [u8; 32],
    netuid_index: u16,
    uids: &[u16],
    values: &[u16],
    salt: &[u16],
    version_key: u64,
) -> [u8; 32] {
    let encoded = (who, netuid_index, uids, values, salt, version_key).encode();
    blake2::Blake2b256::digest(&encoded).into()
}

fn ours_commit_hash(
    who: &[u8; 32],
    netuid_index: u16,
    uids: &[u16],
    values: &[u16],
    salt: &[u16],
    version_key: u64,
) -> [u8; 32] {
    let uids: Vec<Uid> = uids.iter().map(|&value| Uid { value }).collect();
    let values: Vec<Weight> = values.iter().map(|&value| Weight { value }).collect();
    let index = NetUidStorageIndex::new(netuid_index);
    weights::commit_hash(who, index, &uids, &values, salt, version_key)
        .expect("equal counts below u32::MAX hash")
}

fn draw_words(random: &mut SplitMix64, len: usize) -> Vec<u16> {
    (0..len).map(|_| random.draw() as u16).collect()
}

#[test]
fn commit_hashes_are_subtensors_on_drawn_rows() {
    let mut random = SplitMix64::new(SEED);
    for _ in 0..DRAWS {
        let who: [u8; 32] = core::array::from_fn(|_| random.draw() as u8);
        let len = (random.draw() % (MAX_DRAWN + 1)) as usize;
        let uids = draw_words(&mut random, len);
        let values = draw_words(&mut random, len);
        let salt_len = (random.draw() % (MAX_DRAWN + 1)) as usize;
        let salt = draw_words(&mut random, salt_len);
        let index = random.draw() as u16;
        let version_key = random.draw() >> (random.draw() % 64);
        assert_eq!(
            ours_commit_hash(&who, index, &uids, &values, &salt, version_key),
            upstream_commit_hash(who, index, &uids, &values, &salt, version_key),
            "{who:02x?} {index} {uids:?} {values:?} {salt:?} {version_key}"
        );
    }
}

#[test]
fn commit_hashes_are_subtensors_at_compact_boundaries() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for len in [63, 64, 16_383, 16_384] {
        for salt_len in [0, 1, len] {
            let who: [u8; 32] = core::array::from_fn(|_| random.draw() as u8);
            let uids = draw_words(&mut random, len);
            let values = draw_words(&mut random, len);
            let salt = draw_words(&mut random, salt_len);
            assert_eq!(
                ours_commit_hash(&who, 8234, &uids, &values, &salt, u64::MAX),
                upstream_commit_hash(who, 8234, &uids, &values, &salt, u64::MAX),
                "length {len}, salt {salt_len}"
            );
        }
    }
}

#[test]
fn storage_indices_are_subtensors() {
    for netuid in 0..GLOBAL_MAX_SUBNET_COUNT {
        for mecid in 0..MECHANISMS {
            let index = weights::mechanism_storage_index(NetUid::new(netuid), mecid)
                .expect("a subnet and mechanism below the counts");
            let upstream =
                u16::from(mecid).saturating_mul(GLOBAL_MAX_SUBNET_COUNT).saturating_add(netuid);
            assert_eq!(index.get(), upstream, "{netuid} {mecid}");
        }
    }
    for index in 0..=u16::MAX {
        let (netuid, mecid) =
            weights::split_mechanism_storage_index(NetUidStorageIndex::new(index));
        assert_eq!(netuid.get(), index % GLOBAL_MAX_SUBNET_COUNT, "{index}");
        assert_eq!(u16::from(mecid), index / GLOBAL_MAX_SUBNET_COUNT, "{index}");
    }
}

/// The seed of the drawn orders.
const ORDER_SEED: u64 = 0x4F52_4445_5253_0001;
/// Drawn orders of each version.
const ORDER_DRAWS: usize = 160;
/// The SS58 prefix of the pinned runtime.
const PREFIX: u16 = 42;
/// One whole as a `Perbill`.
const ONE: u32 = 1_000_000_000;
/// The longest readable payload signed whole.
const MAX_LEDGER_SIGN_BYTES: usize = 256;

/// A `pallet_limit_orders::OrderAmount`, or the `u64` amount of a V1 order.
#[derive(Debug, Clone)]
enum UpstreamAmount {
    Fixed(u64),
    Linked { provider: [u8; 32], pct: u32 },
}

/// A `pallet_limit_orders::VersionedOrder` with the fields of `Order` and `OrderV2`.
#[derive(Debug, Clone)]
struct UpstreamOrder {
    v2: bool,
    signer: [u8; 32],
    hotkey: [u8; 32],
    netuid: u16,
    order_type: u8,
    amount: UpstreamAmount,
    limit_price: u64,
    expiry: u64,
    fee_rate: u32,
    fee_recipient: [u8; 32],
    relayer: Option<Vec<[u8; 32]>>,
    max_slippage: Option<u32>,
    chain_id: u64,
    partial_fills_enabled: bool,
    has_linked_order: bool,
}

impl UpstreamOrder {
    /// The encoding the pallet's derived `Encode` writes: the variant, then each field.
    fn encode(&self) -> Vec<u8> {
        let mut out = vec![u8::from(self.v2)];
        out.extend((self.signer, self.hotkey, self.netuid, self.order_type).encode());
        match (&self.amount, self.v2) {
            (UpstreamAmount::Fixed(amount), false) => out.extend(amount.encode()),
            (UpstreamAmount::Fixed(amount), true) => out.extend((0_u8, amount).encode()),
            (UpstreamAmount::Linked { provider, pct }, _) => {
                out.extend((1_u8, provider, pct).encode());
            }
        }
        out.extend(
            (
                self.limit_price,
                self.expiry,
                self.fee_rate,
                self.fee_recipient,
                &self.relayer,
                self.max_slippage,
                self.chain_id,
                self.partial_fills_enabled,
            )
                .encode(),
        );
        if self.v2 {
            out.extend(self.has_linked_order.encode());
        }
        out
    }

    /// The TAO.com readable payload of the order.
    fn readable(&self) -> Vec<u8> {
        let version = if self.v2 { "v2" } else { "v1" };
        let kind = ["Limit buy", "Take-profit", "Stop-loss"][usize::from(self.order_type)];
        let amount = match &self.amount {
            UpstreamAmount::Fixed(amount) => amount.to_string(),
            UpstreamAmount::Linked { provider, pct } => {
                let hex: String = provider.iter().map(|byte| format!("{byte:02x}")).collect();
                format!("{pct} ppb of order 0x{hex} output")
            }
        };
        let price = if self.order_type == 0 { "limit price" } else { "trigger price" };
        let relayer = match &self.relayer {
            None => "none".to_string(),
            Some(accounts) if accounts.is_empty() => "[]".to_string(),
            Some(accounts) => accounts.iter().map(ss58).collect::<Vec<_>>().join("+"),
        };
        let slippage = self.max_slippage.map_or("none".to_string(), |value| value.to_string());
        let mut text = format!(
            "<Bytes>TAO.com order {version}: {kind} {amount} on subnet {}, {price} {}, expiry {}, \
             hotkey {}, fee {} to {}, relayer {relayer}, max slippage {slippage}, chain {}, \
             partial fills {}, signer {}",
            self.netuid,
            self.limit_price,
            self.expiry,
            ss58(&self.hotkey),
            self.fee_rate,
            ss58(&self.fee_recipient),
            self.chain_id,
            self.partial_fills_enabled,
            ss58(&self.signer),
        );
        if self.v2 {
            text.push_str(&format!(", has-linked-order {}", self.has_linked_order));
        }
        text.push_str("</Bytes>");
        text.into_bytes()
    }
}

/// The SS58 address of `account` under the pinned runtime's one-byte prefix.
fn ss58(account: &[u8; 32]) -> String {
    let mut body = vec![PREFIX as u8];
    body.extend_from_slice(account);
    let digest = blake2::Blake2b512::new().chain_update(b"SS58PRE").chain_update(&body).finalize();
    body.extend_from_slice(&digest[..2]);
    bs58::encode(body).into_string()
}

fn blake2_256(bytes: &[u8]) -> [u8; 32] {
    blake2::Blake2b256::digest(bytes).into()
}

fn draw_bytes(random: &mut SplitMix64) -> [u8; 32] {
    core::array::from_fn(|_| random.draw() as u8)
}

/// A value drawn from the edges and the middle of `0..=max`.
fn draw_bounded(random: &mut SplitMix64, max: u64) -> u64 {
    match random.draw() % 4 {
        0 => 0,
        1 => max,
        _ => random.draw() % (max + 1),
    }
}

/// A drawn order of `signer`, valid for the pallet.
fn draw_order(random: &mut SplitMix64, v2: bool, signer: [u8; 32]) -> UpstreamOrder {
    let amount = if v2 && random.draw() % 2 == 1 {
        UpstreamAmount::Linked {
            provider: draw_bytes(random),
            pct: draw_bounded(random, u64::from(ONE)) as u32,
        }
    } else {
        UpstreamAmount::Fixed(random.draw() >> (random.draw() % 64))
    };
    let relayer = match random.draw() % 3 {
        0 => None,
        _ => Some((0..random.draw() % 11).map(|_| draw_bytes(random)).collect()),
    };
    UpstreamOrder {
        v2,
        signer,
        hotkey: draw_bytes(random),
        netuid: 1 + (random.draw() % u64::from(u16::MAX)) as u16,
        order_type: (random.draw() % 3) as u8,
        amount,
        limit_price: random.draw() >> (random.draw() % 64),
        expiry: random.draw() >> (random.draw() % 64),
        fee_rate: draw_bounded(random, u64::from(ONE)) as u32,
        fee_recipient: draw_bytes(random),
        relayer,
        max_slippage: (random.draw() % 2 == 1).then(|| draw_bounded(random, u64::from(ONE)) as u32),
        chain_id: random.draw() >> (random.draw() % 64),
        partial_fills_enabled: random.draw() % 2 == 1,
        has_linked_order: random.draw() % 2 == 1,
    }
}

/// The pinned metadata, opened.
struct Pinned {
    work: Vec<u8>,
}

impl Pinned {
    fn new() -> Self {
        Self { work: vec![0_u8; census::workspace_len(METADATA).unwrap()] }
    }

    /// Runs `check` on the proven value of `encoded`.
    fn proven(&mut self, encoded: &[u8], check: impl FnOnce(&ProofValueCursor<'_>)) {
        let metadata = Metadata::init(METADATA, &mut self.work).unwrap();
        let info = DigestFields {
            spec_version: metadata.spec_version(),
            spec_name: metadata.spec_name(),
            base58_prefix: metadata.ss58_prefix(),
            decimals: 9,
            token_symbol: b"TAO",
        };
        let order_ty = (0..metadata.type_count())
            .map(TypeId::new)
            .find(|&id| {
                metadata
                    .path(id)
                    .map(|p| {
                        let mut segs = p.iter();
                        matches!(
                            (segs.next(), segs.next(), segs.next()),
                            (
                                Some(Ok(b"pallet_limit_orders")),
                                Some(Ok(b"VersionedOrder")),
                                None
                            )
                        )
                    })
                    .unwrap_or(false)
            })
            .expect("pinned metadata contains pallet_limit_orders::VersionedOrder");
        let generator = Generator::value(&metadata, order_ty, encoded, &info).unwrap();
        let mut scratch = vec![0_u8; generator.scratch_len()];
        let mut envelope = vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut envelope).unwrap();
        envelope.truncate(written.len);
        let mut value_scratch = vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let value = ProofValueCursor::open(&envelope, encoded, &mut value_scratch).unwrap();
        check(&value);
    }
}

fn payload(order: &Order, value: &ProofValueCursor<'_>) -> Vec<u8> {
    let mut out = vec![0_u8; order.payload_len()];
    order.signing_payload(value, &mut out).unwrap();
    out
}

fn message(order: &Order, value: &ProofValueCursor<'_>) -> Vec<u8> {
    let mut out = vec![0_u8; order.message_len()];
    order.signing_message(value, &mut out).unwrap();
    out
}

/// Checks every signing form of `upstream`, signed by the ed25519 `key` or the sr25519 `pair`.
fn agrees(
    pinned: &mut Pinned,
    upstream: &UpstreamOrder,
    key: Option<&SigningKey>,
    pair: Option<&schnorrkel::Keypair>,
) {
    let encoded = upstream.encode();
    let readable = upstream.readable();
    let wrapped = [b"<Bytes>".as_slice(), &blake2_256(&encoded), b"</Bytes>"].concat();
    let readable_message = if readable.len() > MAX_LEDGER_SIGN_BYTES {
        blake2_256(&readable).to_vec()
    } else {
        readable.clone()
    };
    let forms = [
        (SigningForm::Raw, encoded.clone(), encoded.clone()),
        (SigningForm::Wrapped, wrapped.clone(), wrapped),
        (SigningForm::Readable, readable, readable_message),
    ];
    pinned.proven(&encoded, |value| {
        for (form, expected_payload, expected_message) in forms {
            let order = Order::try_new(value, &upstream.signer, form).unwrap();
            assert_eq!(payload(&order, value), expected_payload, "{form:?} {upstream:?}");
            assert_eq!(message(&order, value), expected_message, "{form:?} {upstream:?}");
            if let Some(key) = key {
                let signature = key.sign(&expected_message).to_bytes();
                let mut multi = vec![0_u8];
                multi.extend_from_slice(&signature);
                let ours = order
                    .multi_signature_ed25519(
                        value,
                        &bittensor_crypto::ed25519::Signature { bytes: signature },
                    )
                    .unwrap();
                assert_eq!(ours.to_vec(), multi, "{form:?}");
            }
            if let Some(pair) = pair {
                let context = schnorrkel::signing_context(b"substrate");
                let signature = pair.sign(context.bytes(&expected_message)).to_bytes();
                let mut multi = vec![1_u8];
                multi.extend_from_slice(&signature);
                let ours = order
                    .multi_signature_sr25519(
                        value,
                        &bittensor_crypto::sr25519::Signature { bytes: signature },
                    )
                    .unwrap();
                assert_eq!(ours.to_vec(), multi, "{form:?}");
            }
        }
        let mut foreign = upstream.signer;
        foreign[31] ^= 0x80;
        assert_eq!(Order::try_new(value, &foreign, SigningForm::Raw), Err(OrderError::SignerMismatch));
    });
}

/// Checks that `upstream` is refused with `expected`.
fn refused(pinned: &mut Pinned, upstream: &UpstreamOrder, expected: OrderError) {
    pinned.proven(&upstream.encode(), |value| {
        assert_eq!(
            Order::try_new(value, &upstream.signer, SigningForm::Raw),
            Err(expected),
            "{upstream:?}"
        );
    });
}

#[test]
fn drawn_orders_sign_in_every_form_as_the_pallet_encodes_them() {
    let mut random = SplitMix64::new(ORDER_SEED);
    let mut pinned = Pinned::new();
    for draw in 0..ORDER_DRAWS {
        for v2 in [false, true] {
            let secret = draw_bytes(&mut random);
            if draw % 2 == 0 {
                let key = SigningKey::from_bytes(&secret);
                let upstream = draw_order(&mut random, v2, key.verifying_key().to_bytes());
                agrees(&mut pinned, &upstream, Some(&key), None);
            } else {
                let pair = MiniSecretKey::from_bytes(&secret)
                    .unwrap()
                    .expand_to_keypair(ExpansionMode::Ed25519);
                let upstream = draw_order(&mut random, v2, pair.public.to_bytes());
                agrees(&mut pinned, &upstream, None, Some(&pair));
            }
        }
    }
}

#[test]
fn out_of_range_fields_the_root_subnet_and_long_relayer_lists_are_refused() {
    let mut random = SplitMix64::new(ORDER_SEED ^ 1);
    let mut pinned = Pinned::new();
    for v2 in [false, true] {
        let signer = draw_bytes(&mut random);
        let base = draw_order(&mut random, v2, signer);
        let mut root = base.clone();
        root.netuid = 0;
        refused(&mut pinned, &root, OrderError::RootNetUidNotAllowed);
        let mut fee = base.clone();
        fee.fee_rate = ONE + 1;
        refused(&mut pinned, &fee, OrderError::Malformed);
        let mut slippage = base.clone();
        slippage.max_slippage = Some(u32::MAX);
        refused(&mut pinned, &slippage, OrderError::Malformed);
        let mut relayers = base.clone();
        relayers.relayer = Some((0..11).map(|_| draw_bytes(&mut random)).collect());
        refused(&mut pinned, &relayers, OrderError::Malformed);
        let mut whole = base.clone();
        whole.fee_rate = ONE;
        whole.max_slippage = Some(ONE);
        whole.relayer = Some((0..10).map(|_| draw_bytes(&mut random)).collect());
        agrees(&mut pinned, &whole, None, None);
    }
    let signer = draw_bytes(&mut random);
    let mut linked = draw_order(&mut random, true, signer);
    linked.amount = UpstreamAmount::Linked { provider: draw_bytes(&mut random), pct: ONE + 1 };
    refused(&mut pinned, &linked, OrderError::Malformed);
}

const PREIMAGE_SEED: u64 = 0x5052_4549_4D41_4745;

const PREIMAGE_DRAWS: usize = 96;

/// `RuntimeCall` indices of the pinned runtime.
const SYSTEM: u8 = 0;
const UTILITY: u8 = 11;
const MULTISIG: u8 = 13;
const PROXY: u8 = 16;

/// The offset of `CheckMetadataHash`'s `Option` in the header vector's implicit values.
const METADATA_HASH_OFFSET: usize = 72;

/// A `sp_runtime::MultiAddress<AccountId32, ()>`.
#[derive(Debug, Clone)]
enum UpstreamAddress {
    Id([u8; 32]),
    Raw(Vec<u8>),
    Address32([u8; 32]),
    Address20([u8; 20]),
}

impl Encode for UpstreamAddress {
    fn encode(&self) -> Vec<u8> {
        match self {
            Self::Id(account) => (0_u8, account).encode(),
            Self::Raw(bytes) => (2_u8, bytes).encode(),
            Self::Address32(bytes) => (3_u8, bytes).encode(),
            Self::Address20(bytes) => (4_u8, bytes).encode(),
        }
    }
}

/// A `RuntimeCall` that names another call by its hash, or one that does not.
#[derive(Debug, Clone)]
enum UpstreamCall {
    ApproveAsMulti {
        threshold: u16,
        others: Vec<[u8; 32]>,
        timepoint: Option<(u32, u32)>,
        call_hash: [u8; 32],
        max_weight: (u64, u64),
    },
    CancelAsMulti {
        threshold: u16,
        others: Vec<[u8; 32]>,
        timepoint: (u32, u32),
        call_hash: [u8; 32],
    },
    PokeDeposit {
        threshold: u16,
        others: Vec<[u8; 32]>,
        call_hash: [u8; 32],
    },
    Announce {
        real: UpstreamAddress,
        call_hash: [u8; 32],
    },
    RemoveAnnouncement {
        real: UpstreamAddress,
        call_hash: [u8; 32],
    },
    RejectAnnouncement {
        delegate: UpstreamAddress,
        call_hash: [u8; 32],
    },
    Remark(Vec<u8>),
    Batch(Vec<UpstreamCall>),
}

impl Encode for UpstreamCall {
    /// The encoding the runtime's derived `Encode` writes: the pallet's variant, the call's, then
    /// each field.
    fn encode(&self) -> Vec<u8> {
        match self {
            Self::ApproveAsMulti { threshold, others, timepoint, call_hash, max_weight } => (
                (MULTISIG, 2_u8, threshold, others, timepoint, call_hash),
                (Compact(max_weight.0), Compact(max_weight.1)),
            )
                .encode(),
            Self::CancelAsMulti { threshold, others, timepoint, call_hash } => {
                (MULTISIG, 3_u8, threshold, others, timepoint, call_hash).encode()
            }
            Self::PokeDeposit { threshold, others, call_hash } => {
                (MULTISIG, 4_u8, threshold, others, call_hash).encode()
            }
            Self::Announce { real, call_hash } => (PROXY, 6_u8, real, call_hash).encode(),
            Self::RemoveAnnouncement { real, call_hash } => (PROXY, 7_u8, real, call_hash).encode(),
            Self::RejectAnnouncement { delegate, call_hash } => {
                (PROXY, 8_u8, delegate, call_hash).encode()
            }
            Self::Remark(remark) => (SYSTEM, 0_u8, remark).encode(),
            Self::Batch(calls) => (UTILITY, 0_u8, calls).encode(),
        }
    }
}

impl UpstreamCall {
    /// Whether the call names another by its hash.
    const fn relates(&self) -> bool {
        !matches!(self, Self::Remark(_) | Self::Batch(_))
    }
}

fn draw_address(random: &mut SplitMix64) -> UpstreamAddress {
    match random.draw() % 4 {
        0 => UpstreamAddress::Id(draw_bytes(random)),
        1 => UpstreamAddress::Raw(draw_remark(random)),
        2 => UpstreamAddress::Address32(draw_bytes(random)),
        _ => UpstreamAddress::Address20(draw_bytes(random)[..20].try_into().unwrap()),
    }
}

fn draw_remark(random: &mut SplitMix64) -> Vec<u8> {
    let len = random.draw() % 72;
    (0..len).map(|_| random.draw() as u8).collect()
}

fn draw_others(random: &mut SplitMix64) -> Vec<[u8; 32]> {
    (0..random.draw() % 4).map(|_| draw_bytes(random)).collect()
}

/// A call of `kind` that names `call_hash`, with drawn fields.
fn draw_relating(random: &mut SplitMix64, kind: u64, call_hash: [u8; 32]) -> UpstreamCall {
    let threshold = random.draw() as u16;
    match kind {
        0 => UpstreamCall::ApproveAsMulti {
            threshold,
            others: draw_others(random),
            timepoint: (random.draw() % 2 == 1)
                .then(|| (random.draw() as u32, random.draw() as u32)),
            call_hash,
            max_weight: (
                random.draw() >> (random.draw() % 64),
                random.draw() >> (random.draw() % 64),
            ),
        },
        1 => UpstreamCall::CancelAsMulti {
            threshold,
            others: draw_others(random),
            timepoint: (random.draw() as u32, random.draw() as u32),
            call_hash,
        },
        2 => UpstreamCall::PokeDeposit { threshold, others: draw_others(random), call_hash },
        3 => UpstreamCall::Announce { real: draw_address(random), call_hash },
        4 => UpstreamCall::RemoveAnnouncement { real: draw_address(random), call_hash },
        _ => UpstreamCall::RejectAnnouncement { delegate: draw_address(random), call_hash },
    }
}

/// The relations `call_preimage` finds in `call`, each with its containing call and the hash it
/// names, and the preimage `remark` admitted through its proof value, with its hash.
struct Related {
    relations: Vec<(Vec<u8>, usize, [u8; 32])>,
    preimage_hash: [u8; 32],
}

impl Pinned {
    /// The relations of `call` in a transaction with the header vector's extension values, and
    /// `preimage` admitted against it.
    fn related(&mut self, call: &[u8], preimage: &[u8]) -> Related {
        let metadata = Metadata::init(METADATA, &mut self.work).unwrap();
        let info = DigestFields {
            spec_version: metadata.spec_version(),
            spec_name: metadata.spec_name(),
            base58_prefix: metadata.ss58_prefix(),
            decimals: 9,
            token_symbol: b"TAO",
        };
        let row = vectors::signing::TRANSACTION.rows().next().unwrap();
        let extension = cell_bytes(&row, "extension");
        let mut implicit = cell_bytes(&row, "implicit");
        implicit[..4].copy_from_slice(&metadata.spec_version().to_le_bytes());
        implicit[4..8].copy_from_slice(&metadata.transaction_version().to_le_bytes());
        let parts = TransactionParts { call, extension: &extension, implicit: &implicit };
        let generator = Generator::transaction(&metadata, &parts, None, &info).unwrap();
        let mut scratch = vec![0_u8; generator.scratch_len()];
        let mut proof = vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut proof).unwrap();
        proof.truncate(written.len);
        assert_eq!(implicit[METADATA_HASH_OFFSET], 1);
        implicit[METADATA_HASH_OFFSET + 1..].copy_from_slice(&written.digest);
        let call_ty = metadata.extrinsic().unwrap().header.call_ty;
        let preimage_generator = Generator::value(&metadata, call_ty, preimage, &info).unwrap();
        let mut value_scratch = vec![0_u8; preimage_generator.scratch_len()];
        let mut envelope = vec![0_u8; preimage_generator.output_len().unwrap()];
        let enveloped = preimage_generator.write(&mut value_scratch, &mut envelope).unwrap();
        envelope.truncate(enveloped.len);

        let mut workspace = vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
        let transaction =
            Transaction::open(&proof, call, &extension, &implicit, &mut workspace).unwrap();
        let count = call_preimage::count(&transaction).unwrap();
        let mut records = vec![[0_u8; RELATION_BYTES]; count];
        assert_eq!(call_preimage::relate(&transaction, &mut records).unwrap(), count);
        let relations = records
            .iter()
            .map(|record| {
                let relation = Relation::try_from_record(record).unwrap();
                assert_eq!(relation.preimage_index, None);
                let containing = relation.containing_call(call).unwrap().to_vec();
                (containing, relation.call_start as usize, *relation.call_hash(call).unwrap())
            })
            .collect();
        let mut cursor_scratch = vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let value = ProofValueCursor::open(&envelope, preimage, &mut cursor_scratch).unwrap();
        let admitted = call_preimage::admit(&transaction, &value).unwrap();
        assert_eq!(admitted.call, preimage);
        Related { relations, preimage_hash: admitted.hash }
    }
}

fn cell_bytes(row: &vectors::table::Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).unwrap();
    let mut bytes = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut bytes).unwrap();
    bytes
}

/// Checks that the relations of `root` are its relating calls in order, at their offsets, each
/// naming `hash`, and that `preimage` hashes to its upstream BLAKE2b-256.
fn relates_as_upstream(
    pinned: &mut Pinned,
    root: &UpstreamCall,
    preimage: &UpstreamCall,
    hash: [u8; 32],
) {
    let call = root.encode();
    let preimage_bytes = preimage.encode();
    let related = pinned.related(&call, &preimage_bytes);
    assert_eq!(related.preimage_hash, blake2_256(&preimage_bytes), "{preimage:?}");
    let expected: Vec<(Vec<u8>, usize, [u8; 32])> = match root {
        UpstreamCall::Batch(calls) => {
            let mut offset = 2 + Compact(calls.len() as u32).encode().len();
            let mut expected = Vec::new();
            for inner in calls {
                let encoded = inner.encode();
                if inner.relates() {
                    expected.push((encoded.clone(), offset, hash));
                }
                offset += encoded.len();
            }
            expected
        }
        relating if relating.relates() => vec![(call.clone(), 0, hash)],
        _ => Vec::new(),
    };
    assert_eq!(related.relations, expected, "{root:?}");
}

#[test]
fn call_preimage_vectors_are_the_upstream_encodings() {
    let row = vectors::call_preimage::PREIMAGE.rows().next().unwrap();
    let preimage = UpstreamCall::Remark(vec![1, 2, 3]);
    assert_eq!(preimage.encode(), cell_bytes(&row, "preimage"));
    let hash = blake2_256(&preimage.encode());
    assert_eq!(hash.to_vec(), cell_bytes(&row, "call_hash"));
    let real = UpstreamAddress::Id(
        cell_bytes(&vectors::call_preimage::ROOTS.rows().nth(3).unwrap(), "call")[3..35]
            .try_into()
            .unwrap(),
    );
    let roots = [
        UpstreamCall::ApproveAsMulti {
            threshold: 2,
            others: Vec::new(),
            timepoint: None,
            call_hash: hash,
            max_weight: (0, 0),
        },
        UpstreamCall::CancelAsMulti {
            threshold: 2,
            others: Vec::new(),
            timepoint: (1, 2),
            call_hash: hash,
        },
        UpstreamCall::PokeDeposit { threshold: 2, others: Vec::new(), call_hash: hash },
        UpstreamCall::Announce { real: real.clone(), call_hash: hash },
        UpstreamCall::RemoveAnnouncement { real: real.clone(), call_hash: hash },
        UpstreamCall::RejectAnnouncement { delegate: real, call_hash: hash },
    ];
    let mut pinned = Pinned::new();
    for (root, row) in roots.iter().zip(vectors::call_preimage::ROOTS.rows()) {
        assert_eq!(root.encode(), cell_bytes(&row, "call"), "{root:?}");
        relates_as_upstream(&mut pinned, root, &preimage, hash);
    }
    let nested = UpstreamCall::Batch(vec![roots[2].clone(), roots[3].clone()]);
    assert_eq!(nested.encode(), cell_bytes(&row, "nested"));
    relates_as_upstream(&mut pinned, &nested, &preimage, hash);
}

#[test]
fn drawn_relating_calls_relate_as_the_runtime_encodes_them() {
    let mut random = SplitMix64::new(PREIMAGE_SEED);
    let mut pinned = Pinned::new();
    for draw in 0..PREIMAGE_DRAWS {
        let preimage = UpstreamCall::Remark(draw_remark(&mut random));
        let hash = blake2_256(&preimage.encode());
        let root = if draw % 3 == 0 {
            let calls = (0..1 + random.draw() % 4)
                .map(|_| {
                    if random.draw() % 4 == 0 {
                        UpstreamCall::Remark(draw_remark(&mut random))
                    } else {
                        let kind = random.draw() % 6;
                        draw_relating(&mut random, kind, hash)
                    }
                })
                .collect();
            UpstreamCall::Batch(calls)
        } else {
            draw_relating(&mut random, draw as u64 % 6, hash)
        };
        relates_as_upstream(&mut pinned, &root, &preimage, hash);
    }
    let unrelated = UpstreamCall::Remark(draw_remark(&mut random));
    let preimage = UpstreamCall::Remark(draw_remark(&mut random));
    relates_as_upstream(&mut pinned, &unrelated, &preimage, [0; 32]);
}
