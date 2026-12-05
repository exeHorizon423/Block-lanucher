package dev.volt.voice.core;

/**
 * IMA ADPCM exactly as the VOLT client speaks it: 16 kHz mono, 320 samples per 20 ms frame,
 * each frame {@code i16 predictor (big endian), u8 step index, 160 bytes of 4-bit codes}
 * (low nibble first). A frame carries its own decoder state, so frames can be dropped.
 */
public final class Adpcm {
    private Adpcm() {}

    public static final int FRAME_SAMPLES = 320;
    public static final int FRAME_BYTES = 3 + FRAME_SAMPLES / 2;

    private static final int[] STEPS = {
        7, 8, 9, 10, 11, 12, 13, 14, 16, 17, 19, 21, 23, 25, 28, 31, 34, 37, 41, 45, 50, 55, 60, 66,
        73, 80, 88, 97, 107, 118, 130, 143, 157, 173, 190, 209, 230, 253, 279, 307, 337, 371, 408,
        449, 494, 544, 598, 658, 724, 796, 876, 963, 1060, 1166, 1282, 1411, 1552, 1707, 1878, 2066,
        2272, 2499, 2749, 3024, 3327, 3660, 4026, 4428, 4871, 5358, 5894, 6484, 7132, 7845, 8630,
        9493, 10442, 11487, 12635, 13899, 15289, 16818, 18500, 20350, 22385, 24623, 27086, 29794,
        32767
    };
    private static final int[] INDEX_ADJUST = {-1, -1, -1, -1, 2, 4, 6, 8, -1, -1, -1, -1, 2, 4, 6, 8};

    /** True when {@code frame} is a whole 20 ms frame (anything else is relayed untouched). */
    public static boolean isFrame(byte[] frame) {
        return frame != null && frame.length == FRAME_BYTES;
    }

    /** Decodes a whole frame into {@code out} (length {@link #FRAME_SAMPLES}). */
    public static void decode(byte[] frame, short[] out) {
        int pred = (short) (((frame[0] & 0xFF) << 8) | (frame[1] & 0xFF));
        int index = Math.min(88, frame[2] & 0xFF);
        int n = 0;
        for (int i = 3; i < frame.length && n < FRAME_SAMPLES; i++) {
            int b = frame[i] & 0xFF;
            for (int half = 0; half < 2 && n < FRAME_SAMPLES; half++) {
                int code = half == 0 ? (b & 15) : (b >> 4);
                int step = STEPS[index];
                int diffq = step >> 3;
                if ((code & 4) != 0) {
                    diffq += step;
                }
                if ((code & 2) != 0) {
                    diffq += step >> 1;
                }
                if ((code & 1) != 0) {
                    diffq += step >> 2;
                }
                pred = clamp16(pred + ((code & 8) != 0 ? -diffq : diffq));
                index = Math.max(0, Math.min(88, index + INDEX_ADJUST[code]));
                out[n++] = (short) pred;
            }
        }
    }

    /** One speaker's encoder; its state runs on from frame to frame like the client's. */
    public static final class Encoder {
        private int pred;
        private int index;

        public byte[] encode(short[] pcm) {
            byte[] out = new byte[FRAME_BYTES];
            out[0] = (byte) (pred >> 8);
            out[1] = (byte) pred;
            out[2] = (byte) index;
            int o = 3;
            int pending = -1;
            for (int i = 0; i < FRAME_SAMPLES; i++) {
                int code = encodeOne(pcm[i]);
                if (pending < 0) {
                    pending = code;
                } else {
                    out[o++] = (byte) (pending | (code << 4));
                    pending = -1;
                }
            }
            return out;
        }

        private int encodeOne(int sample) {
            int diff = sample - pred;
            int code = 0;
            if (diff < 0) {
                code = 8;
                diff = -diff;
            }
            int step = STEPS[index];
            int diffq = step >> 3;
            if (diff >= step) {
                code |= 4;
                diff -= step;
                diffq += step;
            }
            step >>= 1;
            if (diff >= step) {
                code |= 2;
                diff -= step;
                diffq += step;
            }
            step >>= 1;
            if (diff >= step) {
                code |= 1;
                diffq += step;
            }
            pred = clamp16(pred + ((code & 8) != 0 ? -diffq : diffq));
            index = Math.max(0, Math.min(88, index + INDEX_ADJUST[code]));
            return code;
        }
    }

    private static int clamp16(int v) {
        return Math.max(-32768, Math.min(32767, v));
    }
}
