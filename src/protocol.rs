use std::error::Error;
use std::fmt;

// Protocol constants
pub const PROTOCOL_VERSION: u8 = 1;
pub const HEADER_SIZE: usize = 4;
pub const CHECKSUM_SIZE: usize = 4;
pub const MAX_PAYLOAD_SIZE: usize = u16::MAX as usize;

// Packet structure
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    version: u8,
    pub payload_type: PayloadType,
    pub payload: Vec<u8>,
}

// Supported payload types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PayloadType {
    Xpub = 0x01,
    Address = 0x02,
    OutputDescriptor = 0x03,
    Psbt = 0x04,
    SilentPaymentAddress = 0x05,
}

// Protocol error types
#[derive(Debug, PartialEq, Eq)]
pub enum ProtocolError {
    PayloadTooLarge,
    PacketTooShort,
    UnsupportedVersion(u8),
    UnknownPayloadType(u8),
    InvalidPayloadLength,
    InvalidChecksum,
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLarge => write!(f, "Payload exceeds maximum size"),

            Self::PacketTooShort => write!(f, "Packet is too short"),

            Self::UnsupportedVersion(version) => {
                write!(f, "Unsupported protocol version: {}", version)
            }

            Self::UnknownPayloadType(payload_type) => {
                write!(f, "Unknown payload type: {}", payload_type)
            }

            Self::InvalidPayloadLength => write!(f, "Invalid payload length"),

            Self::InvalidChecksum => write!(f, "Invalid packet checksum"),
        }
    }
}

impl Error for ProtocolError {}

// Convert a byte into a payload type
impl TryFrom<u8> for PayloadType {
    type Error = ProtocolError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x01 => Ok(Self::Xpub),
            0x02 => Ok(Self::Address),
            0x03 => Ok(Self::OutputDescriptor),
            0x04 => Ok(Self::Psbt),
            0x05 => Ok(Self::SilentPaymentAddress),
            _ => Err(ProtocolError::UnknownPayloadType(value)),
        }
    }
}

// Packet implementation
impl Packet {
    pub fn new(payload_type: PayloadType, payload: Vec<u8>) -> Self {
        Self {
            version: PROTOCOL_VERSION,
            payload_type,
            payload,
        }
    }

    pub fn get_version(&self) -> u8 {
        self.version
    }

    pub fn encode(&self) -> Result<Vec<u8>, ProtocolError> {
        if self.version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(self.version));
        }

        if self.payload.len() > MAX_PAYLOAD_SIZE {
            return Err(ProtocolError::PayloadTooLarge);
        }

        let mut bytes = Vec::with_capacity(HEADER_SIZE + self.payload.len() + CHECKSUM_SIZE);

        // Version
        bytes.push(self.version);

        // Payload type
        bytes.push(self.payload_type as u8);

        // Payload length
        let length = self.payload.len() as u16;
        bytes.extend_from_slice(&length.to_be_bytes());

        // Payload
        bytes.extend_from_slice(&self.payload);

        // Checksum
        let checksum = crc32fast::hash(&bytes);
        bytes.extend_from_slice(&checksum.to_be_bytes());

        Ok(bytes)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, ProtocolError> {
        // Verify minimum packet size
        if bytes.len() < HEADER_SIZE + CHECKSUM_SIZE {
            return Err(ProtocolError::PacketTooShort);
        }

        // Read protocol version
        let version = bytes[0];

        if version != PROTOCOL_VERSION {
            return Err(ProtocolError::UnsupportedVersion(version));
        }

        // Read payload type
        let payload_type = PayloadType::try_from(bytes[1])?;

        // Read payload length
        let payload_length = u16::from_be_bytes([bytes[2], bytes[3]]) as usize;

        // Verify packet length
        let expected_length = HEADER_SIZE + payload_length + CHECKSUM_SIZE;

        if bytes.len() != expected_length {
            return Err(ProtocolError::InvalidPayloadLength);
        }

        // Determine where the payload ends
        let payload_end = HEADER_SIZE + payload_length;

        // Read transmitted checksum
        let received_checksum = u32::from_be_bytes([
            bytes[payload_end],
            bytes[payload_end + 1],
            bytes[payload_end + 2],
            bytes[payload_end + 3],
        ]);

        // Calculate checksum independently
        let calculated_checksum = crc32fast::hash(&bytes[..payload_end]);

        if received_checksum != calculated_checksum {
            return Err(ProtocolError::InvalidChecksum);
        }

        // Extract payload
        let payload = bytes[HEADER_SIZE..payload_end].to_vec();

        Ok(Self {
            version,
            payload_type,
            payload,
        })
    }
}
