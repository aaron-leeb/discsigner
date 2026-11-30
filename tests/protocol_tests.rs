use bitcoin::bip32::Xpub;
use std::str::FromStr;

use discsigner::protocol::{
    CHECKSUM_SIZE, HEADER_SIZE, MAX_PAYLOAD_SIZE, Packet, PayloadType, ProtocolError,
};

#[test]
fn packet_roundtrip() {
    let payload = vec![0x01, 0x02, 0x03];

    let packet = Packet::new(PayloadType::Xpub, payload.clone());

    let encoded = packet.encode().unwrap();
    let decoded = Packet::decode(&encoded).unwrap();

    assert_eq!(packet, decoded);
    assert_eq!(decoded.payload, payload);
}

#[test]
fn packet_header_is_correct() {
    let packet = Packet::new(PayloadType::Xpub, vec![0; 78]);

    let encoded = packet.encode().unwrap();

    assert_eq!(encoded.len(), 86);
    assert_eq!(&encoded[..4], &[0x01, 0x01, 0x00, 0x4E]);
}

#[test]
fn rejects_corrupted_payload() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);
    let mut encoded = packet.encode().unwrap();

    // Flip one bit in the first payload byte
    encoded[4] ^= 0b00000001;

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::InvalidChecksum)
    );
}

#[test]
fn rejects_truncated_packet() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    encoded.pop();

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::InvalidPayloadLength)
    );
}

#[test]
fn rejects_unsupported_version() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    encoded[0] = 2;

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::UnsupportedVersion(2))
    );
}

#[test]
fn rejects_unknown_payload_type() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    encoded[1] = 0xFF;

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::UnknownPayloadType(0xFF))
    );
}

#[test]
fn rejects_oversized_payload() {
    let packet = Packet::new(PayloadType::Xpub, vec![0; MAX_PAYLOAD_SIZE + 1]);

    assert_eq!(packet.encode(), Err(ProtocolError::PayloadTooLarge));
}

#[test]
fn rejects_empty_input() {
    assert_eq!(Packet::decode(&[]), Err(ProtocolError::PacketTooShort));
}

#[test]
fn rejects_trailing_bytes() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    encoded.push(0xFF);

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::InvalidPayloadLength)
    );
}

#[test]
fn rejects_corrupted_checksum() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    // Flip one bit in the last checksum byte
    let last_index = encoded.len() - 1;
    encoded[last_index] ^= 0b00000001;

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::InvalidChecksum)
    );
}

#[test]
fn maximum_payload_roundtrip() {
    let packet = Packet::new(PayloadType::Psbt, vec![0xAB; MAX_PAYLOAD_SIZE]);

    let encoded = packet.encode().unwrap();

    assert_eq!(
        encoded.len(),
        HEADER_SIZE + MAX_PAYLOAD_SIZE + CHECKSUM_SIZE
    );

    assert_eq!(&encoded[2..4], &[0xFF, 0xFF]);

    let decoded = Packet::decode(&encoded).unwrap();

    assert_eq!(packet, decoded);
}

#[test]
fn rejects_corrupted_header() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    // Change the payload type to another valid type
    encoded[1] = PayloadType::Address as u8;

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::InvalidChecksum)
    );
}

#[test]
fn rejects_incorrect_payload_length() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let mut encoded = packet.encode().unwrap();

    // Change the declared payload length from 3 to 4
    encoded[3] = 4;

    assert_eq!(
        Packet::decode(&encoded),
        Err(ProtocolError::InvalidPayloadLength)
    );
}

#[test]
fn empty_payload_roundtrip() {
    let packet = Packet::new(PayloadType::Xpub, Vec::new());

    let encoded = packet.encode().unwrap();

    assert_eq!(encoded.len(), HEADER_SIZE + CHECKSUM_SIZE);
    assert_eq!(&encoded[2..4], &[0x00, 0x00]);

    let decoded = Packet::decode(&encoded).unwrap();

    assert_eq!(packet, decoded);
    assert!(decoded.payload.is_empty());
}

#[test]
fn packet_checksum_matches_known_value() {
    let packet = Packet::new(PayloadType::Xpub, vec![1, 2, 3]);

    let encoded = packet.encode().unwrap();

    let checksum_start = encoded.len() - CHECKSUM_SIZE;

    assert_eq!(&encoded[checksum_start..], &[0x48, 0x0F, 0xF1, 0x8E]);
}

#[test]
fn xpub_roundtrip() {
    // BIP32 Test Vector 1
    let original = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

    let xpub = Xpub::from_str(original).unwrap();

    let packet = Packet::new(PayloadType::Xpub, xpub.encode().to_vec());

    let encoded = packet.encode().unwrap();

    assert_eq!(encoded.len(), 86);

    let decoded = Packet::decode(&encoded).unwrap();

    assert_eq!(decoded.payload_type, PayloadType::Xpub);
    assert_eq!(decoded.payload.len(), 78);

    let recovered_xpub = Xpub::decode(&decoded.payload).unwrap();

    assert_eq!(xpub, recovered_xpub);
    assert_eq!(original, recovered_xpub.to_string());
}
