package dev.volt.voice.core;

/**
 * The server-side voice clean-up ("V21 Advanced Clear Voice"). Every stage can be switched off;
 * with {@code enabled == false} audio is relayed byte for byte as in earlier versions.
 *
 * @param highPassHz        rumble / wind filter corner (0 = off)
 * @param gateEnabled       attenuate frames that do not rise clearly above the speaker's noise floor
 * @param snrDb             how far above the noise floor speech must be to open the gate
 * @param maxReductionDb    the most the gate ever turns a frame down (a floor, never total silence)
 * @param hangoverMs        keep the gate open this long after the last speech frame
 * @param backgroundEnabled attenuate voices much quieter than the main speaker (people behind the mic)
 * @param dominanceDb       how far below the main speaker's level counts as "background"
 * @param normalizeEnabled  steady loudness
 * @param targetRms         the speech level aimed for (RMS of 16-bit samples)
 * @param maxBoostDb        most the loudness stage raises quiet speech
 * @param maxCutDb          most it lowers loud speech
 * @param dropSilence       do not relay frames that stayed gated shut after the hang time (saves bandwidth)
 */
public record DspSettings(
        boolean enabled,
        int highPassHz,
        boolean gateEnabled,
        double snrDb,
        double maxReductionDb,
        int hangoverMs,
        boolean backgroundEnabled,
        double dominanceDb,
        boolean normalizeEnabled,
        int targetRms,
        double maxBoostDb,
        double maxCutDb,
        boolean dropSilence) {

    /** The defaults of config.yml: clear, natural, conservative. */
    public static final DspSettings DEFAULT =
            new DspSettings(true, 100, true, 7.0, 22.0, 200, true, 15.0, true, 3000, 12.0, 6.0, true);

    /** Everything off: audio is relayed untouched. */
    public static final DspSettings OFF =
            new DspSettings(false, 0, false, 7.0, 22.0, 200, false, 20.0, false, 3000, 12.0, 6.0, false);
}
