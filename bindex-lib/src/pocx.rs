//! PoCX-specific block header and proof types.
//!
//! Bitcoin PoCX replaces Proof-of-Work with Proof-of-Capacity, which changes the
//! block header layout. bindex talks to bitcoind over the REST interface, so it must
//! parse/serialize headers in the exact PoCX consensus format (286 bytes) and compute
//! the PoCX block hash (double-SHA256 over the header with the signature zeroed).
//!
//! Ported from the PoCX `electrs` fork (`src/pocx/types.rs`) and kept byte-compatible
//! with the C++ definition in `bitcoin-pocx/src/primitives/block.h` (`ENABLE_POCX`).

use bitcoin::consensus::{Decodable, Encodable};
use bitcoin::hashes::{sha256d, Hash};
use bitcoin::io::{self, Read, Write};
use bitcoin::{BlockHash, TxMerkleNode};

/// PoCX proof-of-capacity mining data (72 bytes serialized).
///
/// Serialization order: `seed[32] | account_id[20] | compression(u32) | nonce(u64) | quality(u64)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct PoCXProof {
    /// 32-byte plot seed.
    pub seed: [u8; 32],
    /// 20-byte account identifier (HASH160 of the pubkey).
    pub account_id: [u8; 20],
    /// Compression level used (1-6).
    pub compression: u32,
    /// Mining nonce (which plot sector was used).
    pub nonce: u64,
    /// Claimed quality (PoC hash output).
    pub quality: u64,
}

impl PoCXProof {
    /// Serialized size in bytes: 32 + 20 + 4 + 8 + 8.
    pub const SIZE: usize = 72;
}

impl Encodable for PoCXProof {
    fn consensus_encode<W: Write + ?Sized>(&self, writer: &mut W) -> Result<usize, io::Error> {
        let mut len = 0;
        len += writer.write(&self.seed)?;
        len += writer.write(&self.account_id)?;
        len += self.compression.consensus_encode(writer)?;
        len += self.nonce.consensus_encode(writer)?;
        len += self.quality.consensus_encode(writer)?;
        Ok(len)
    }
}

impl Decodable for PoCXProof {
    fn consensus_decode<R: Read + ?Sized>(
        reader: &mut R,
    ) -> Result<Self, bitcoin::consensus::encode::Error> {
        let mut seed = [0u8; 32];
        let mut account_id = [0u8; 20];
        reader.read_exact(&mut seed)?;
        reader.read_exact(&mut account_id)?;
        Ok(PoCXProof {
            seed,
            account_id,
            compression: Decodable::consensus_decode(reader)?,
            nonce: Decodable::consensus_decode(reader)?,
            quality: Decodable::consensus_decode(reader)?,
        })
    }
}

/// PoCX extended block header (286 bytes serialized).
///
/// Layout:
/// - Standard fields (72): `version[4] prev_blockhash[32] merkle_root[32] time[4]`
/// - PoCX consensus (44): `height[4] generation_signature[32] base_target[8]`
/// - Proof (72): [`PoCXProof`]
/// - Signature fields (98): `public_key[33] signature[65]` (no length prefixes)
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PoCXBlockHeader {
    /// Block version (0x20000000 for PoCX).
    pub version: i32,
    /// Hash of previous block header.
    pub prev_blockhash: BlockHash,
    /// Merkle root of transactions.
    pub merkle_root: TxMerkleNode,
    /// Block timestamp.
    pub time: u32,
    /// Block height (for context-free validation).
    pub height: i32,
    /// Generation signature (deterministic, for scoop selection). Stored in normal byte order;
    /// serialized as a `uint256` (reversed) to match Bitcoin Core.
    pub generation_signature: [u8; 32],
    /// Base target (difficulty; replaces nBits).
    pub base_target: u64,
    /// Plot-specific mining data.
    pub pocx_proof: PoCXProof,
    /// Public key of the block generator (33 bytes compressed).
    pub public_key: [u8; 33],
    /// ECDSA signature (65 bytes compact). Excluded from the block hash.
    pub signature: [u8; 65],
}

impl PoCXBlockHeader {
    /// Serialized size in bytes: 4+32+32+4 + 4+32+8 + 72 + 33+65 = 286.
    pub const SIZE: usize = 286;

    /// Compute the PoCX block hash: double-SHA256 over the serialized header with the
    /// 65-byte signature zeroed (the signature is not committed to by the hash).
    pub fn block_hash(&self) -> BlockHash {
        let mut temp = self.clone();
        temp.signature.fill(0);

        let mut buffer = Vec::with_capacity(Self::SIZE);
        temp.consensus_encode(&mut buffer)
            .expect("in-memory writer never errors");

        let hash = sha256d::Hash::hash(&buffer);
        BlockHash::from_byte_array(hash.to_byte_array())
    }
}

impl Encodable for PoCXBlockHeader {
    fn consensus_encode<W: Write + ?Sized>(&self, writer: &mut W) -> Result<usize, io::Error> {
        let mut len = 0;
        len += self.version.consensus_encode(writer)?;
        len += self.prev_blockhash.consensus_encode(writer)?;
        len += self.merkle_root.consensus_encode(writer)?;
        len += self.time.consensus_encode(writer)?;
        len += self.height.consensus_encode(writer)?;

        // generation_signature is serialized as a uint256 (reversed byte order).
        let mut gen_sig_reversed = self.generation_signature;
        gen_sig_reversed.reverse();
        len += writer.write(&gen_sig_reversed)?;

        len += self.base_target.consensus_encode(writer)?;
        len += self.pocx_proof.consensus_encode(writer)?;

        // public_key / signature: fixed size, no length prefix.
        len += writer.write(&self.public_key)?;
        len += writer.write(&self.signature)?;
        Ok(len)
    }
}

impl Decodable for PoCXBlockHeader {
    fn consensus_decode<R: Read + ?Sized>(
        reader: &mut R,
    ) -> Result<Self, bitcoin::consensus::encode::Error> {
        let version = Decodable::consensus_decode(reader)?;
        let prev_blockhash = Decodable::consensus_decode(reader)?;
        let merkle_root = Decodable::consensus_decode(reader)?;
        let time = Decodable::consensus_decode(reader)?;
        let height: i32 = Decodable::consensus_decode(reader)?;

        let mut generation_signature = [0u8; 32];
        reader.read_exact(&mut generation_signature)?;
        generation_signature.reverse(); // uint256 -> normal byte order

        let base_target = Decodable::consensus_decode(reader)?;
        let pocx_proof = Decodable::consensus_decode(reader)?;

        let mut public_key = [0u8; 33];
        reader.read_exact(&mut public_key)?;
        let mut signature = [0u8; 65];
        reader.read_exact(&mut signature)?;

        Ok(PoCXBlockHeader {
            version,
            prev_blockhash,
            merkle_root,
            time,
            height,
            generation_signature,
            base_target,
            pocx_proof,
            public_key,
            signature,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bitcoin::consensus::{deserialize, serialize};

    #[test]
    fn proof_size_and_field_order() {
        let proof = PoCXProof {
            seed: [0x11; 32],
            account_id: [0x22; 20],
            compression: 0x3333_3333,
            nonce: 0x4444_4444_4444_4444,
            quality: 0x5555_5555_5555_5555,
        };
        let encoded = serialize(&proof);
        assert_eq!(encoded.len(), PoCXProof::SIZE);
        assert_eq!(&encoded[0..32], &[0x11; 32]);
        assert_eq!(&encoded[32..52], &[0x22; 20]);
        assert_eq!(&encoded[52..56], &[0x33, 0x33, 0x33, 0x33]);
        assert_eq!(&encoded[56..64], &[0x44; 8]);
        assert_eq!(&encoded[64..72], &[0x55; 8]);
        assert_eq!(deserialize::<PoCXProof>(&encoded).unwrap(), proof);
    }

    #[test]
    fn header_size_is_286() {
        let header = PoCXBlockHeader {
            version: 0,
            prev_blockhash: BlockHash::all_zeros(),
            merkle_root: TxMerkleNode::all_zeros(),
            time: 0,
            height: 0,
            generation_signature: [0; 32],
            base_target: 0,
            pocx_proof: PoCXProof::default(),
            public_key: [0; 33],
            signature: [0; 65],
        };
        assert_eq!(serialize(&header).len(), PoCXBlockHeader::SIZE);
    }

    #[test]
    fn header_roundtrip_and_signature_excluded_from_hash() {
        let base = PoCXBlockHeader {
            version: 0x2000_0000,
            prev_blockhash: BlockHash::all_zeros(),
            merkle_root: TxMerkleNode::all_zeros(),
            time: 1_504_224_000,
            height: 0,
            generation_signature: [0xAB; 32],
            base_target: 18_325_193_796,
            pocx_proof: PoCXProof {
                seed: [0x01; 32],
                account_id: [0x02; 20],
                compression: 3,
                nonce: 12345,
                quality: 67890,
            },
            public_key: [0xAA; 33],
            signature: [0xBB; 65],
        };
        let decoded: PoCXBlockHeader = deserialize(&serialize(&base)).unwrap();
        assert_eq!(decoded, base);

        // Zeroing the signature must not change the block hash.
        let mut zeroed = base.clone();
        zeroed.signature = [0; 65];
        assert_eq!(base.block_hash(), zeroed.block_hash());
    }
}
