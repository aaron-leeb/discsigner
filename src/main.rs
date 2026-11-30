use bitcoin::Network;
use bitcoin::bip32::Xpub;
use discsigner::audio;
use discsigner::protocol::{Packet, PayloadType};
use discsigner::wallet;
use std::env;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let network = Network::Signet;
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(String::as_str) {
        Some("help") | None => print_help(),
        Some("network") => {
            println!("Network: {}", network);
        }
        Some("inspect-xpub") => match args.get(2) {
            Some(key) => inspect_xpub(key),
            None => eprintln!("Usage: inspect-xpub <key>"),
        },
        Some("encode") => match (args.get(2), args.get(3)) {
            (Some(data), Some(path)) => encode_audio(data, path)?,
            _ => eprintln!("Usage: encode <data> <output.wav>"),
        },
        Some("decode") => match args.get(2) {
            Some(path) => decode_audio(path)?,
            None => eprintln!("Usage: decode <input.wav>"),
        },
        Some(command) => {
            eprintln!("Unknown command: {}", command);
            print_help();
        }
    }
    Ok(())
}

fn print_help() {
    println!("DiscSigner v0.1.0");
    println!("\nAvailable commands:");
    println!("  help                        Display available commands");
    println!("  network                     Display the current network");
    println!("  inspect-xpub <key>          Inspect an extended public key");
    println!("  encode <xpub> <output.wav>  Encode an extended public key into audio");
    println!("  decode <input.wav>          Decode a DiscSigner audio packet");
}

fn inspect_xpub(input: &str) {
    match wallet::parse_xpub(input) {
        Ok(xpub) => {
            println!("Network: {:?}", xpub.network);
            println!("Depth: {}", xpub.depth);
            println!("Parent Fingerprint: {:?}", xpub.parent_fingerprint);
            println!("Child Number: {}", xpub.child_number);
            println!("Chain Code: {:?}", xpub.chain_code);
            println!("Public Key: {:?}", xpub.public_key);
        }
        Err(error) => eprintln!("Invalid extended public key: {}", error),
    }
}

fn encode_audio(data: &str, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let xpub = Xpub::from_str(data)?;
    let packet = Packet::new(PayloadType::Xpub, xpub.encode().to_vec());
    let packet_bytes = packet.encode()?;
    let samples = audio::encode(&packet_bytes);

    audio::write_wav(path, &samples)?;

    println!("Payload size: {} bytes", packet.payload.len());
    println!("Packet size: {} bytes", packet_bytes.len());
    println!("Generated {} samples", samples.len());

    println!(
        "Duration: {:.2} seconds",
        samples.len() as f64 / audio::SAMPLE_RATE as f64
    );

    println!("Audio exported to {}", path);

    Ok(())
}

fn decode_audio(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let samples = audio::read_wav(path)?;
    let packet_bytes = audio::decode(&samples)?;
    let packet = Packet::decode(&packet_bytes)?;

    println!("Packet size: {} bytes", packet_bytes.len());
    println!("Protocol version: {}", packet.get_version());
    println!("Payload type: {:?}", packet.payload_type);
    println!("Payload size: {} bytes", packet.payload.len());
    println!("Checksum validation passed");

    match packet.payload_type {
        PayloadType::Xpub => {
            let xpub = Xpub::decode(&packet.payload)?;
            println!("Decoded xpub: {}", xpub);
        }
        _ => {
            return Err("Unsupported payload type".into());
        }
    }

    Ok(())
}
