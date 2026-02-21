// Framing layer for ZMK Studio BLE communication.
//
// Sits between BLE transport (raw bytes) and protobuf decoding.
// BLE indications may deliver partial frames or multiple frames,
// so the decoder is stateful.
//
// Wire format: SOF | escaped_payload | EOF
// Any payload byte matching SOF, ESC, or EOF is preceded by ESC.

const SOF: u8 = 0xAB; // Start of Frame
const ESC: u8 = 0xAC; // Escape byte
const EOF: u8 = 0xAD; // End of Frame

/// Encode a payload into a framed message: SOF + escaped data + EOF.
///
/// Any byte in the payload matching SOF, ESC, or EOF is preceded by an ESC byte.
pub fn encode_frame(payload: &[u8]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(payload.len() + 2);
    frame.push(SOF);
    for &b in payload {
        if b == SOF || b == ESC || b == EOF {
            frame.push(ESC);
        }
        frame.push(b);
    }
    frame.push(EOF);
    frame
}

/// States for the streaming frame decoder state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecoderState {
    /// Waiting for a SOF byte to begin a new frame.
    Idle,
    /// Inside a frame, accumulating data bytes.
    InFrame,
    /// Just saw an ESC byte; the next byte is literal data.
    Escaped,
}

/// Streaming frame decoder that reassembles frames from arbitrary byte chunks.
///
/// BLE indications may split a single frame across multiple chunks, or deliver
/// multiple frames in one chunk. `FrameDecoder` handles both cases.
pub struct FrameDecoder {
    state: DecoderState,
    buffer: Vec<u8>,
}

impl FrameDecoder {
    /// Create a new decoder in idle state.
    pub fn new() -> Self {
        Self {
            state: DecoderState::Idle,
            buffer: Vec::new(),
        }
    }

    /// Feed raw bytes into the decoder, returning any complete frames.
    ///
    /// May return zero, one, or multiple complete frames depending on the input.
    pub fn feed(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        let mut frames = Vec::new();

        for &b in data {
            match self.state {
                DecoderState::Idle => {
                    if b == SOF {
                        self.buffer.clear();
                        self.state = DecoderState::InFrame;
                    }
                    // Non-SOF bytes in idle state are discarded
                }
                DecoderState::InFrame => match b {
                    SOF => {
                        // Unescaped SOF mid-data is an error.
                        // Per the ZMK reference, transition to error state.
                        // We discard the current buffer and wait for the next
                        // SOF or EOF. We model the error state inline: discard
                        // current buffer, but treat this SOF as starting a new frame.
                        //
                        // Looking at the reference more carefully: SOF mid-data
                        // goes to ERR state which discards until SOF (starts new
                        // frame) or EOF (goes idle). Since we already have the SOF,
                        // we start fresh.
                        log::warn!("Unescaped SOF mid-data, discarding partial frame");
                        self.buffer.clear();
                        // Stay in InFrame — this SOF starts a new frame
                    }
                    ESC => {
                        self.state = DecoderState::Escaped;
                    }
                    EOF => {
                        // Frame complete
                        frames.push(std::mem::take(&mut self.buffer));
                        self.state = DecoderState::Idle;
                    }
                    _ => {
                        self.buffer.push(b);
                    }
                },
                DecoderState::Escaped => {
                    // After ESC, the next byte is always taken as data
                    self.buffer.push(b);
                    self.state = DecoderState::InFrame;
                }
            }
        }

        frames
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---------------------------------------------------------------
    // encode_frame tests
    // ---------------------------------------------------------------

    #[test]
    fn encode_simple_payload() {
        let payload = &[0x01, 0x02, 0x03];
        let frame = encode_frame(payload);
        assert_eq!(frame, vec![SOF, 0x01, 0x02, 0x03, EOF]);
    }

    #[test]
    fn encode_empty_payload() {
        let frame = encode_frame(&[]);
        assert_eq!(frame, vec![SOF, EOF]);
    }

    #[test]
    fn encode_escapes_sof_in_payload() {
        let payload = &[SOF];
        let frame = encode_frame(payload);
        assert_eq!(frame, vec![SOF, ESC, SOF, EOF]);
    }

    #[test]
    fn encode_escapes_esc_in_payload() {
        let payload = &[ESC];
        let frame = encode_frame(payload);
        assert_eq!(frame, vec![SOF, ESC, ESC, EOF]);
    }

    #[test]
    fn encode_escapes_eof_in_payload() {
        let payload = &[EOF];
        let frame = encode_frame(payload);
        assert_eq!(frame, vec![SOF, ESC, EOF, EOF]);
    }

    #[test]
    fn encode_escapes_all_control_bytes() {
        let payload = &[SOF, ESC, EOF];
        let frame = encode_frame(payload);
        assert_eq!(
            frame,
            vec![SOF, ESC, SOF, ESC, ESC, ESC, EOF, EOF]
        );
    }

    #[test]
    fn encode_mixed_data_and_control_bytes() {
        let payload = &[0x01, SOF, 0x02, ESC, 0x03, EOF, 0x04];
        let frame = encode_frame(payload);
        assert_eq!(
            frame,
            vec![SOF, 0x01, ESC, SOF, 0x02, ESC, ESC, 0x03, ESC, EOF, 0x04, EOF]
        );
    }

    // ---------------------------------------------------------------
    // FrameDecoder tests
    // ---------------------------------------------------------------

    #[test]
    fn decode_simple_frame() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, 0x01, 0x02, 0x03, EOF]);
        assert_eq!(frames, vec![vec![0x01, 0x02, 0x03]]);
    }

    #[test]
    fn decode_empty_frame() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, EOF]);
        assert_eq!(frames, vec![vec![] as Vec<u8>]);
    }

    #[test]
    fn decode_escaped_sof() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, ESC, SOF, EOF]);
        assert_eq!(frames, vec![vec![SOF]]);
    }

    #[test]
    fn decode_escaped_esc() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, ESC, ESC, EOF]);
        assert_eq!(frames, vec![vec![ESC]]);
    }

    #[test]
    fn decode_escaped_eof() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, ESC, EOF, EOF]);
        assert_eq!(frames, vec![vec![EOF]]);
    }

    #[test]
    fn decode_multiple_escaped_control_bytes() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, ESC, SOF, ESC, ESC, ESC, EOF, EOF]);
        assert_eq!(frames, vec![vec![SOF, ESC, EOF]]);
    }

    // ---------------------------------------------------------------
    // Split frame across multiple feed() calls
    // ---------------------------------------------------------------

    #[test]
    fn decode_split_across_two_feeds() {
        let mut decoder = FrameDecoder::new();

        let frames1 = decoder.feed(&[SOF, 0x01, 0x02]);
        assert!(frames1.is_empty(), "no complete frame yet");

        let frames2 = decoder.feed(&[0x03, EOF]);
        assert_eq!(frames2, vec![vec![0x01, 0x02, 0x03]]);
    }

    #[test]
    fn decode_split_at_every_byte() {
        let mut decoder = FrameDecoder::new();
        let wire = [SOF, 0x0A, ESC, SOF, 0x0B, EOF];

        for &b in &wire[..wire.len() - 1] {
            let frames = decoder.feed(&[b]);
            assert!(frames.is_empty(), "no complete frame until EOF");
        }
        let frames = decoder.feed(&[wire[wire.len() - 1]]);
        assert_eq!(frames, vec![vec![0x0A, SOF, 0x0B]]);
    }

    #[test]
    fn decode_split_in_middle_of_escape_sequence() {
        let mut decoder = FrameDecoder::new();

        // Feed SOF + data + ESC (but not the escaped byte yet)
        let frames1 = decoder.feed(&[SOF, 0x01, ESC]);
        assert!(frames1.is_empty());

        // Feed the escaped byte + more data + EOF
        let frames2 = decoder.feed(&[SOF, 0x02, EOF]);
        assert_eq!(frames2, vec![vec![0x01, SOF, 0x02]]);
    }

    // ---------------------------------------------------------------
    // Multiple frames in single feed()
    // ---------------------------------------------------------------

    #[test]
    fn decode_two_frames_in_one_feed() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[SOF, 0x01, EOF, SOF, 0x02, EOF]);
        assert_eq!(frames, vec![vec![0x01], vec![0x02]]);
    }

    #[test]
    fn decode_three_frames_in_one_feed() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[
            SOF, 0x0A, 0x0B, EOF,
            SOF, EOF,
            SOF, 0x0C, EOF,
        ]);
        assert_eq!(
            frames,
            vec![vec![0x0A, 0x0B], vec![], vec![0x0C]]
        );
    }

    // ---------------------------------------------------------------
    // Round-trip tests
    // ---------------------------------------------------------------

    #[test]
    fn round_trip_simple() {
        let original = vec![0x01, 0x02, 0x03];
        let encoded = encode_frame(&original);
        let mut decoder = FrameDecoder::new();
        let decoded = decoder.feed(&encoded);
        assert_eq!(decoded, vec![original]);
    }

    #[test]
    fn round_trip_with_control_bytes() {
        let original = vec![SOF, ESC, EOF, 0x00, 0xFF];
        let encoded = encode_frame(&original);
        let mut decoder = FrameDecoder::new();
        let decoded = decoder.feed(&encoded);
        assert_eq!(decoded, vec![original]);
    }

    #[test]
    fn round_trip_empty_payload() {
        let original: Vec<u8> = vec![];
        let encoded = encode_frame(&original);
        let mut decoder = FrameDecoder::new();
        let decoded = decoder.feed(&encoded);
        assert_eq!(decoded, vec![original]);
    }

    #[test]
    fn round_trip_all_control_bytes_payload() {
        let original = vec![SOF, SOF, ESC, ESC, EOF, EOF];
        let encoded = encode_frame(&original);
        let mut decoder = FrameDecoder::new();
        let decoded = decoder.feed(&encoded);
        assert_eq!(decoded, vec![original]);
    }

    #[test]
    fn round_trip_split_across_feeds() {
        let original = vec![0x01, SOF, 0x02, ESC, 0x03, EOF, 0x04];
        let encoded = encode_frame(&original);
        let mut decoder = FrameDecoder::new();

        // Split the encoded frame in half
        let mid = encoded.len() / 2;
        let frames1 = decoder.feed(&encoded[..mid]);
        assert!(frames1.is_empty());
        let frames2 = decoder.feed(&encoded[mid..]);
        assert_eq!(frames2, vec![original]);
    }

    // ---------------------------------------------------------------
    // Edge cases / malformed input
    // ---------------------------------------------------------------

    #[test]
    fn garbage_before_sof_is_discarded() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[0x01, 0x02, 0xFF, SOF, 0x0A, EOF]);
        assert_eq!(frames, vec![vec![0x0A]]);
    }

    #[test]
    fn unescaped_sof_mid_frame_resets() {
        let mut decoder = FrameDecoder::new();
        // SOF starts frame, then unescaped SOF mid-data resets, new frame follows
        let frames = decoder.feed(&[SOF, 0x01, SOF, 0x02, EOF]);
        // The first partial frame (0x01) is discarded; second frame (0x02) is kept
        assert_eq!(frames, vec![vec![0x02]]);
    }

    #[test]
    fn eof_without_sof_is_ignored() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[EOF, 0x01, 0x02]);
        assert!(frames.is_empty());
    }

    #[test]
    fn decoder_reusable_after_frame() {
        let mut decoder = FrameDecoder::new();

        let frames1 = decoder.feed(&[SOF, 0x01, EOF]);
        assert_eq!(frames1, vec![vec![0x01]]);

        let frames2 = decoder.feed(&[SOF, 0x02, EOF]);
        assert_eq!(frames2, vec![vec![0x02]]);
    }

    #[test]
    fn large_payload_round_trip() {
        let original: Vec<u8> = (0..256).map(|i| i as u8).collect();
        let encoded = encode_frame(&original);
        let mut decoder = FrameDecoder::new();
        let decoded = decoder.feed(&encoded);
        assert_eq!(decoded, vec![original]);
    }

    #[test]
    fn feed_empty_slice() {
        let mut decoder = FrameDecoder::new();
        let frames = decoder.feed(&[]);
        assert!(frames.is_empty());
    }

    #[test]
    fn feed_empty_slice_mid_frame() {
        let mut decoder = FrameDecoder::new();
        decoder.feed(&[SOF, 0x01]);
        let frames = decoder.feed(&[]);
        assert!(frames.is_empty());
        let frames = decoder.feed(&[0x02, EOF]);
        assert_eq!(frames, vec![vec![0x01, 0x02]]);
    }
}
