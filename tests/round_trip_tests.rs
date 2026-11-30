use bitcoin::bip32::Xpub;
use discsigner::protocol::{Packet, PayloadType};
use discsigner::{audio, wallet};

const TEST_XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";

#[test]
fn test_xpub_audio_round_trip() {
    let original = wallet::parse_xpub(TEST_XPUB).unwrap();

    let serialized = wallet::serialize_xpub(&original);

    let samples = audio::encode(&serialized);

    let recovered_bytes = audio::decode(&samples).unwrap();

    let recovered = wallet::deserialize_xpub(&recovered_bytes).unwrap();

    assert_eq!(serialized, recovered_bytes);
    assert_eq!(original, recovered);
}

#[test]
fn test_xpub_packet_audio_round_trip() {
    let original = wallet::parse_xpub(TEST_XPUB).unwrap();

    // Serialize the xpub into a protocol packet
    let packet = Packet::new(PayloadType::Xpub, original.encode().to_vec());

    let encoded = packet.encode().unwrap();

    // Convert the packet into audio samples
    let samples = audio::encode(&encoded);

    // Recover the packet bytes from the audio
    let recovered_bytes = audio::decode(&samples).unwrap();

    assert_eq!(encoded, recovered_bytes);

    // Validate and deserialize the packet
    let recovered_packet = Packet::decode(&recovered_bytes).unwrap();

    assert_eq!(packet, recovered_packet);

    // Reconstruct the original xpub
    let recovered_xpub = Xpub::decode(&recovered_packet.payload).unwrap();

    assert_eq!(original, recovered_xpub);
}
