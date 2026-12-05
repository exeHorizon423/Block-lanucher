package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.HexFormat;
import org.junit.jupiter.api.Test;

/** The Java codec must match the client's Rust codec bit for bit (vectors made by the client's own tests). */
class AdpcmTest {
    private static short[] tone(int frame) {
        short[] pcm = new short[Adpcm.FRAME_SAMPLES];
        for (int i = 0; i < pcm.length; i++) {
            float n = frame * Adpcm.FRAME_SAMPLES + i;
            pcm[i] = (short) (float) ((float) Math.sin((float) (n * 0.1f)) * 8000.0f + (i % 7) * 30);
        }
        return pcm;
    }

    private static final String[] HEX = {
        "00000070777777170000088088a8a9aabcbccbcbcabaaaab9c99089032353553433423253343312322820198cbafbbccdbbbcbbbadbaaabb9a990038443534444343323433334322220880b9fcbabcbcbdbbbcdbaabaaa9c89888132354532354333343432322412018098bbcfcabbdcbabbbcacabbbca99881838635323353434423333243223121898c9fbcbbbbdbcaccbcaaaabaaab990801534453424343234343",
        "0f2433223332021100a9afbbbddcabacacacaabaca9a99881932442444344342333422243222100088ebbaccbcadbbbcdbbababbbbaa99a032543463434333343433423232021188a9afcbbcccbbbccbacbaabcba999081942532444433353332423332412108198fabadbcbbccbbbccbabababb9a899832454442343424433343313332821190babfbcccdbbaaccbbbbbcbbaaa990829534433454343323433332433"
    };
    // sum of (i+1)*sample, first and last decoded sample, from the Rust decoder.
    private static final long[][] DECODED = {{-16935995L, 0L, 3876L}, {-6182915L, 4477L, 7192L}};

    @Test
    void encoderMatchesTheClientByteForByte() {
        Adpcm.Encoder enc = new Adpcm.Encoder();
        for (int f = 0; f < 2; f++) {
            byte[] out = enc.encode(tone(f));
            assertEquals(Adpcm.FRAME_BYTES, out.length);
            assertEquals(HEX[f], HexFormat.of().formatHex(out), "frame " + f);
        }
    }

    @Test
    void decoderMatchesTheClientSampleForSample() {
        short[] out = new short[Adpcm.FRAME_SAMPLES];
        for (int f = 0; f < 2; f++) {
            Adpcm.decode(HexFormat.of().parseHex(HEX[f]), out);
            long sum = 0;
            for (int i = 0; i < out.length; i++) {
                sum += (long) (i + 1) * out[i];
            }
            assertEquals(DECODED[f][0], sum, "frame " + f);
            assertEquals(DECODED[f][1], out[0]);
            assertEquals(DECODED[f][2], out[out.length - 1]);
        }
    }

    @Test
    void onlyWholeFramesCount() {
        assertTrue(Adpcm.isFrame(new byte[Adpcm.FRAME_BYTES]));
        assertFalse(Adpcm.isFrame(new byte[Adpcm.FRAME_BYTES - 1]));
        assertFalse(Adpcm.isFrame(null));
    }
}
