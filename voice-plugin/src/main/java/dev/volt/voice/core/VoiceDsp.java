package dev.volt.voice.core;

/**
 * One speaker's voice clean-up, run once when the audio arrives (before it is relayed to the
 * listeners) so the cost does not grow with the number of listeners. Each speaker has their own
 * instance and so their own noise floor and loudness.
 *
 * <p>Chain per 20 ms frame: ADPCM decode, high-pass (rumble, wind), level measurement against a
 * slowly adapting noise floor and against the main speaker's own level, a soft downward expander
 * (never total silence, so no robotic gating), loudness normalisation with a transparent limiter,
 * ADPCM encode. Frames are only dropped after the gate stayed shut beyond the hang time.
 *
 * <p>This runs after the client's own RNNoise stage. It deliberately does not try to be a second
 * neural denoiser: it removes what is left (low-frequency rumble, steady hiss between words,
 * quiet voices behind the microphone) and evens out loudness for old and new clients alike.
 */
public final class VoiceDsp {
    private static final int FRAME = Adpcm.FRAME_SAMPLES;
    private static final double SAMPLE_RATE = 16_000.0;
    private static final double FRAME_MS = 20.0;
    /** Never treat anything below this RMS as speech. */
    private static final double MIN_SPEECH = 60.0;
    /** Loudness normalisation only learns from frames at least this loud. */
    private static final double AGC_FLOOR = 250.0;
    private static final double KNEE = 0.8;

    private final Adpcm.Encoder encoder = new Adpcm.Encoder();
    private final short[] pcm = new short[FRAME];
    private final float[] x = new float[FRAME];

    // High-pass biquad state and coefficients (recomputed when the corner changes).
    private int hpHz = -1;
    private double b0, b1, b2, a1, a2;
    private double z1, z2;

    private double floor = -1;
    private double speechLevel;
    private int hang;
    private int closedFrames;
    private double gate = 1.0;
    private double agc = 1.0;

    /**
     * Cleans one frame.
     *
     * @return the frame to relay: the same array when processing is off or the frame is not a
     *     whole ADPCM frame, a new one when processed, or {@code null} to drop it
     */
    public synchronized byte[] process(byte[] frame, DspSettings s) {
        if (!s.enabled() || !Adpcm.isFrame(frame)) {
            return frame;
        }
        Adpcm.decode(frame, pcm);
        highPass(s.highPassHz());

        double sum = 0;
        for (int i = 0; i < FRAME; i++) {
            sum += (double) x[i] * x[i];
        }
        double level = Math.sqrt(sum / FRAME);

        trackFloor(level);
        double snr = Math.pow(10, s.snrDb() / 20.0);
        double thrNoise = s.gateEnabled() ? Math.max(floor * snr, MIN_SPEECH) : 0;
        double thrDom = s.backgroundEnabled() && speechLevel > 0
                ? Math.max(speechLevel * Math.pow(10, -s.dominanceDb() / 20.0), MIN_SPEECH)
                : 0;
        double thr = Math.max(thrNoise, thrDom);
        boolean speech = thr <= 0 ? level >= MIN_SPEECH : level >= thr;

        int hangFrames = Math.max(0, (int) Math.round(s.hangoverMs() / FRAME_MS));
        double target;
        if (speech) {
            hang = hangFrames;
            closedFrames = 0;
            speechLevel += (level - speechLevel) * (level > speechLevel ? 0.4 : 0.004);
            target = 1.0;
        } else {
            speechLevel *= 0.998;
            if (hang > 0) {
                hang--;
                target = 1.0;
            } else {
                closedFrames++;
                double minGain = Math.pow(10, -s.maxReductionDb() / 20.0);
                // Expander, ratio 2 (in dB): a frame at half the threshold is turned down to a quarter.
                double r = Math.min(1.0, level / thr);
                target = thr <= 0 ? 1.0 : Math.max(minGain, r * r);
            }
        }
        // The next frame decides again; the one after hang time and silence is not worth sending.
        if (s.dropSilence() && !speech && hang == 0 && closedFrames > 10 && thr > 0) {
            return null;
        }

        // Open at once, close gradually (about -2.5 dB per frame): no clicks, no chopped word ends.
        double next = target > gate ? target : Math.max(target, gate * 0.75);

        if (s.normalizeEnabled() && speech && level >= AGC_FLOOR) {
            double boost = Math.pow(10, s.maxBoostDb() / 20.0);
            double cut = Math.pow(10, -s.maxCutDb() / 20.0);
            double want = Math.max(cut, Math.min(boost, s.targetRms() / level));
            agc += (want - agc) * (want < agc ? 0.3 : 0.05);
        }

        double from = gate;
        for (int i = 0; i < FRAME; i++) {
            double g = from + (next - from) * ((i + 1) / (double) FRAME);
            double y = softLimit(x[i] * g * agc / 32768.0) * 32767.0;
            pcm[i] = (short) Math.round(y);
        }
        gate = next;
        return encoder.encode(pcm);
    }

    /**
     * Minimum-follower noise floor: falls to quiet frames quickly, creeps up slowly (faster while
     * the level is near the floor, i.e. steady noise), so a long speech never becomes "the noise".
     * It starts low, so a quiet speaker at the very start is not mistaken for noise.
     */
    private void trackFloor(double level) {
        if (floor < 0) {
            floor = Math.max(4, Math.min(100, level));
            return;
        }
        if (level < floor) {
            floor += (level - floor) * 0.15;
        } else if (level < floor * 3) {
            floor += (level - floor) * 0.02;
        } else {
            floor *= 1.002;
        }
        floor = Math.max(4, Math.min(800, floor));
    }

    private void highPass(int hz) {
        if (hz != hpHz) {
            hpHz = hz;
            z1 = 0;
            z2 = 0;
            if (hz > 0) {
                // 2nd-order Butterworth high-pass (RBJ cookbook).
                double w0 = 2 * Math.PI * Math.min(hz, SAMPLE_RATE / 2 - 100) / SAMPLE_RATE;
                double alpha = Math.sin(w0) / (2 * Math.sqrt(0.5));
                double cos = Math.cos(w0);
                double a0 = 1 + alpha;
                b0 = (1 + cos) / 2 / a0;
                b1 = -(1 + cos) / a0;
                b2 = (1 + cos) / 2 / a0;
                a1 = -2 * cos / a0;
                a2 = (1 - alpha) / a0;
            }
        }
        if (hz <= 0) {
            for (int i = 0; i < FRAME; i++) {
                x[i] = pcm[i];
            }
            return;
        }
        for (int i = 0; i < FRAME; i++) {
            double in = pcm[i];
            double out = b0 * in + z1;
            z1 = b1 * in - a1 * out + z2;
            z2 = b2 * in - a2 * out;
            x[i] = (float) out;
        }
    }

    /** Samples below the knee pass unchanged; louder ones fold smoothly toward full scale. */
    static double softLimit(double v) {
        double a = Math.abs(v);
        if (a <= KNEE) {
            return v;
        }
        double room = 1.0 - KNEE;
        return Math.signum(v) * (KNEE + room * Math.tanh((a - KNEE) / room));
    }
}
