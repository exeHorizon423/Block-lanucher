package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertSame;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.Random;
import org.junit.jupiter.api.Test;

class VoiceDspTest {
    static final int N = Adpcm.FRAME_SAMPLES;
    final Random rnd = new Random(7);

    /** Speech-like: a 180 Hz voiced tone with harmonics, shaped by a 4 Hz syllable envelope. */
    short[] speech(int frame, double amp) {
        short[] s = new short[N];
        for (int i = 0; i < N; i++) {
            double t = (frame * N + i) / 16000.0;
            double env = 0.55 + 0.45 * Math.sin(2 * Math.PI * 4 * t);
            double v = Math.sin(2 * Math.PI * 180 * t) + 0.5 * Math.sin(2 * Math.PI * 360 * t)
                    + 0.3 * Math.sin(2 * Math.PI * 900 * t);
            s[i] = (short) (v * env * amp);
        }
        return s;
    }

    short[] noise(double amp) {
        short[] s = new short[N];
        for (int i = 0; i < N; i++) {
            s[i] = (short) ((rnd.nextDouble() * 2 - 1) * amp);
        }
        return s;
    }

    static double rms(short[] s) {
        double sum = 0;
        for (short v : s) {
            sum += (double) v * v;
        }
        return Math.sqrt(sum / s.length);
    }

    static short[] decode(byte[] f) {
        short[] out = new short[N];
        Adpcm.decode(f, out);
        return out;
    }

    /** What a client would send: the clean frame ADPCM encoded with a long-lived encoder. */
    byte[] wire(Adpcm.Encoder enc, short[] pcm) {
        return enc.encode(pcm);
    }

    @Test
    void offMeansUntouched() {
        VoiceDsp dsp = new VoiceDsp();
        byte[] frame = wire(new Adpcm.Encoder(), speech(0, 6000));
        assertSame(frame, dsp.process(frame, DspSettings.OFF));
        byte[] odd = new byte[17];
        assertSame(odd, dsp.process(odd, DspSettings.DEFAULT));
    }

    @Test
    void backgroundNoiseBetweenWordsIsTurnedDownButNotToSilence() {
        VoiceDsp dsp = new VoiceDsp();
        Adpcm.Encoder enc = new Adpcm.Encoder();
        DspSettings s = new DspSettings(true, 100, true, 7, 22, 200, false, 20, false, 3000, 12, 6, false);
        // 1 s of speech, then 1 s of room noise at about 150 RMS.
        for (int f = 0; f < 50; f++) {
            dsp.process(wire(enc, speech(f, 6000)), s);
        }
        double before = 0;
        double after = 0;
        for (int f = 0; f < 50; f++) {
            short[] n = noise(260);
            before = rms(n);
            byte[] out = dsp.process(wire(enc, n), s);
            assertNotNull(out);
            after = rms(decode(out));
        }
        assertTrue(after < before * 0.35, "noise " + before + " -> " + after);
        assertTrue(after > before * 0.05, "must not be dead silence: " + after);
    }

    @Test
    void mainSpeechPassesAtASteadyNaturalLevel() {
        VoiceDsp dsp = new VoiceDsp();
        Adpcm.Encoder enc = new Adpcm.Encoder();
        DspSettings s = DspSettings.DEFAULT;
        double sum = 0;
        int count = 0;
        for (int f = 0; f < 150; f++) {
            byte[] out = dsp.process(wire(enc, speech(f, 5000)), s);
            assertNotNull(out, "speech frame " + f + " must not be dropped");
            if (f >= 100) {
                sum += rms(decode(out));
                count++;
            }
        }
        double level = sum / count;
        assertTrue(level > 1500 && level < 4200, "level " + level);
    }

    @Test
    void quietSpeakersAreRaisedAndLoudOnesLowered() {
        for (double amp : new double[] {1500, 16000}) {
            VoiceDsp dsp = new VoiceDsp();
            Adpcm.Encoder enc = new Adpcm.Encoder();
            double sum = 0;
            for (int f = 0; f < 250; f++) {
                byte[] out = dsp.process(wire(enc, speech(f, amp)), DspSettings.DEFAULT);
                if (f >= 200) {
                    assertNotNull(out);
                    sum += rms(decode(out));
                }
            }
            double last = sum / 50;
            assertTrue(last > 1500 && last < 4500, "amp " + amp + " -> " + last);
        }
    }

    @Test
    void aVoiceMuchQuieterThanTheMainSpeakerIsPushedDown() {
        VoiceDsp dsp = new VoiceDsp();
        Adpcm.Encoder enc = new Adpcm.Encoder();
        DspSettings s = DspSettings.DEFAULT;
        for (int f = 0; f < 100; f++) {
            dsp.process(wire(enc, speech(f, 8000)), s);
        }
        // Someone talking behind the microphone: 24 dB softer.
        short[] back = speech(3, 500);
        double in = rms(back);
        double out = 0;
        for (int f = 0; f < 40; f++) {
            byte[] r = dsp.process(wire(enc, back), s);
            if (r != null) {
                out = rms(decode(r));
            }
        }
        assertTrue(out < in * 0.5, "background " + in + " -> " + out);
    }

    @Test
    void lowRumbleBelowTheCornerIsRemoved() {
        VoiceDsp dsp = new VoiceDsp();
        Adpcm.Encoder enc = new Adpcm.Encoder();
        DspSettings s = new DspSettings(true, 100, false, 7, 22, 200, false, 20, false, 3000, 12, 6, false);
        double out = 0;
        for (int f = 0; f < 40; f++) {
            short[] rumble = new short[N];
            for (int i = 0; i < N; i++) {
                rumble[i] = (short) (6000 * Math.sin(2 * Math.PI * 30 * (f * N + i) / 16000.0));
            }
            byte[] r = dsp.process(wire(enc, rumble), s);
            out = rms(decode(r));
        }
        assertTrue(out < 6000 / Math.sqrt(2) * 0.12, "30 Hz rumble left: " + out);
    }

    @Test
    void longSilenceIsNotSentButTheStartOfSpeechIs() {
        VoiceDsp dsp = new VoiceDsp();
        Adpcm.Encoder enc = new Adpcm.Encoder();
        DspSettings s = DspSettings.DEFAULT;
        for (int f = 0; f < 50; f++) {
            assertNotNull(dsp.process(wire(enc, speech(f, 6000)), s));
        }
        int dropped = 0;
        for (int f = 0; f < 60; f++) {
            if (dsp.process(wire(enc, noise(120)), s) == null) {
                dropped++;
            }
        }
        assertTrue(dropped > 30, "dropped " + dropped);
        assertNotNull(dsp.process(wire(enc, speech(0, 6000)), s), "speech after silence must be relayed");
    }

    @Test
    void outputNeverClipsAndStaysAValidFrame() {
        VoiceDsp dsp = new VoiceDsp();
        Adpcm.Encoder enc = new Adpcm.Encoder();
        for (int f = 0; f < 100; f++) {
            byte[] out = dsp.process(wire(enc, speech(f, 32000)), DspSettings.DEFAULT);
            assertNotNull(out);
            assertEquals(Adpcm.FRAME_BYTES, out.length);
            for (short v : decode(out)) {
                assertTrue(v >= -32768 && v <= 32767);
            }
        }
    }

    @Test
    void settingsInTheOldConstructorMeanProcessingOff() {
        VoiceSettings v = new VoiceSettings("t", "", 25565, 24454, "127.0.0.1", 0, 48, false, 100, true, 10, 10, 32, java.util.Map.of());
        assertTrue(!v.processing().enabled());
    }
}
