package io.github.juanluci.starling;

import android.content.Context;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.LinkedHashMap;
import java.util.Map;

/**
 * Doge Client 0.7.1: whoever updates gets the graphics settings of a first start once, those that
 * run best (graphics/starling.rs `apply_mobile_defaults`), in every profile, before the game reads
 * them. What the player had lighter stays, and so does all that isn't about speed: the field of
 * view, the sensitivity, the frame cap, the controls, packs and mods. The files as they were are
 * kept beside, as `options.txt.before-0.7.1` and `sunrise-graphics.txt.before-0.7.1`.
 */
final class FastStart {
    private static final String MARKER = "doge-fast-start-0.7.1";
    private static final String BEFORE = ".before-0.7.1";
    static final int LOW = 0, MID = 1, HIGH = 2;

    private FastStart() {}

    /** `home`: the folder of the first profile, the others in `profiles/`. */
    static void once(Context context, File home) {
        File marker = new File(context.getFilesDir(), MARKER);
        if (marker.exists()) {
            return;
        }
        try {
            int tier = tier();
            everyProfile(home, tier);
            if (!home.equals(context.getFilesDir())) {
                everyProfile(context.getFilesDir(), tier);
            }
        } catch (Exception e) {
            // The settings stay as they were, and the game starts.
            android.util.Log.w("starling", "fast start", e);
        }
        try {
            new FileOutputStream(marker).close();
        } catch (IOException e) {
            android.util.Log.w("starling", "fast start", e);
        }
    }

    static void everyProfile(File home, int tier) throws IOException {
        profile(home, tier);
        File[] profiles = new File(home, "profiles").listFiles();
        if (profiles != null) {
            for (File folder : profiles) {
                profile(folder, tier);
            }
        }
    }

    private static void profile(File folder, int tier) throws IOException {
        File options = new File(folder, "options.txt");
        if (!options.isFile()) {
            // Not played yet: its first start picks them.
            return;
        }
        edit(options, options(tier));
        edit(new File(folder, "sunrise-graphics.txt"), graphics(tier));
    }

    /** From the memory and the fastest core, as system_stats.rs `Tier::of`. */
    static int tier() throws IOException {
        long kib = 0;
        for (String line : read(new File("/proc/meminfo")).split("\n")) {
            if (line.startsWith("MemTotal:")) {
                kib = Long.parseLong(line.replaceAll("[^0-9]", ""));
            }
        }
        return tier(kib / 1048576.0, clocks()[1] / 1000);
    }

    static int tier(double gib, long mhz) {
        if (mhz >= 2900 && gib >= 7) {
            return HIGH;
        }
        return mhz >= 2350 && gib >= 5 ? MID : LOW;
    }

    /** The slowest and the fastest core's highest clock, in kHz; zeros where the phone won't say. */
    private static long[] clocks() {
        long least = Long.MAX_VALUE, most = 0;
        for (int i = 0; i < 64; i++) {
            File cpu = new File("/sys/devices/system/cpu/cpu" + i);
            if (!cpu.isDirectory()) {
                break;
            }
            try {
                long khz = Long.parseLong(
                        read(new File(cpu, "cpufreq/cpuinfo_max_freq")).trim());
                least = Math.min(least, khz);
                most = Math.max(most, khz);
            } catch (IOException | NumberFormatException e) {
                // A core that is off.
            }
        }
        return new long[] {most == 0 ? 0 : least, most};
    }

    /** What a key becomes: a rule over what the player had, or null for "missing". */
    interface Rule {
        String next(String had);
    }

    private static Rule to(final String value) {
        return new Rule() {
            @Override
            public String next(String had) {
                return value;
            }
        };
    }

    /** `most`, or less where the player had less. */
    private static Rule atMost(final double most, final boolean whole) {
        return new Rule() {
            @Override
            public String next(String had) {
                double value = most;
                try {
                    value = Math.min(most, Double.parseDouble(had));
                } catch (NumberFormatException | NullPointerException e) {
                    // Missing or odd: the preset's.
                }
                return whole ? Long.toString(Math.round(value)) : Double.toString(value);
            }
        };
    }

    /** `value`, unless the player had `lighter`. */
    private static Rule unless(final String lighter, final String value) {
        return new Rule() {
            @Override
            public String next(String had) {
                return lighter.equals(had) ? had : value;
            }
        };
    }

    static Map<String, Rule> options(int tier) {
        final int fewest = tier == HIGH ? 1 : 2;
        Map<String, Rule> rules = new LinkedHashMap<>();
        rules.put("renderDistance", atMost(tier == HIGH ? 10 : tier == MID ? 8 : 6, true));
        rules.put("simulationDistance", atMost(tier == HIGH ? 8 : 6, true));
        rules.put("renderClouds", tier == HIGH ? unless("\"false\"", "\"fast\"") : to("\"false\""));
        // More is fewer particles.
        rules.put("particles", new Rule() {
            @Override
            public String next(String had) {
                return "2".equals(had) ? had : Integer.toString(fewest);
            }
        });
        rules.put("entityShadows", unless("false", tier == HIGH ? "true" : "false"));
        rules.put("biomeBlendRadius", atMost(tier == HIGH ? 1 : 0, true));
        rules.put("mipmapLevels", atMost(tier == HIGH ? 4 : 2, true));
        rules.put("entityDistanceScaling", atMost(tier == HIGH ? 1 : tier == MID ? 0.75 : 0.5, false));
        rules.put("cutoutLeaves", unless("false", tier == HIGH ? "true" : "false"));
        rules.put("weatherRadius", atMost(tier == HIGH ? 5 : 3, true));
        rules.put("graphicsPreset", to("\"custom\""));
        return rules;
    }

    static Map<String, Rule> graphics(int tier) {
        Map<String, Rule> rules = new LinkedHashMap<>();
        rules.put("preset", to("custom"));
        rules.put("resolutionScale", atMost(100, true));
        rules.put("animatedTextures", unless("false", tier == LOW ? "false" : "true"));
        rules.put("dogeTurbo", tier == LOW ? to("extreme") : unless("extreme", "smooth"));
        rules.put("lodDistance", to("0"));
        rules.put("farDetail", to("mobile"));
        rules.put("leafCulling", unless("hidden", "solid"));
        // Doge Render and Doge Logic.
        rules.put("entityCulling", to("async"));
        rules.put("particleCulling", to("async"));
        for (String models : new String[] {"ShulkerBoxes", "Signs", "DecoratedPots", "Bells",
                "Chests", "Banners", "CopperGolemStatues"}) {
            rules.put("blockEntityCache" + models, to("true"));
        }
        rules.put("parallelTick", to("auto"));
        // 0.7.0 had it on for everyone; players saw fewer FPS.
        rules.put("dogeHandFirst", to("false"));
        long[] clocks = clocks();
        if (clocks[0] < clocks[1]) {
            rules.put("dogeSmartCores", to("true"));
        }
        return rules;
    }

    /** `text` with `rules` applied: `key:value` lines, the others and their order kept. */
    static String apply(String text, Map<String, Rule> rules) {
        // Every line of a key: the game takes the last one.
        Map<String, Rule> missing = new LinkedHashMap<>(rules);
        StringBuilder out = new StringBuilder();
        for (String line : text.split("\n", -1)) {
            int colon = line.indexOf(':');
            Rule rule = colon < 0 ? null : rules.get(line.substring(0, colon));
            if (rule != null) {
                missing.remove(line.substring(0, colon));
                String had = line.substring(colon + 1).trim();
                line = line.substring(0, colon + 1) + rule.next(had);
            }
            out.append(line).append('\n');
        }
        out.setLength(out.length() - 1);
        if (out.length() > 0 && out.charAt(out.length() - 1) != '\n') {
            out.append('\n');
        }
        for (Map.Entry<String, Rule> entry : missing.entrySet()) {
            out.append(entry.getKey()).append(':').append(entry.getValue().next(null)).append('\n');
        }
        return out.toString();
    }

    private static void edit(File file, Map<String, Rule> rules) throws IOException {
        String had = file.isFile() ? read(file) : "";
        String text = apply(had, rules);
        if (text.equals(had)) {
            return;
        }
        if (!had.isEmpty()) {
            write(new File(file.getPath() + BEFORE), had);
        }
        File part = new File(file.getPath() + ".part");
        write(part, text);
        // In one step: a phone that dies here keeps the file it had.
        if (!part.renameTo(file)) {
            part.delete();
            throw new IOException("cannot replace " + file);
        }
    }

    private static String read(File file) throws IOException {
        return new String(Files.readAllBytes(file.toPath()), StandardCharsets.UTF_8);
    }

    private static void write(File file, String text) throws IOException {
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(text.getBytes(StandardCharsets.UTF_8));
            out.getFD().sync();
        }
    }
}
