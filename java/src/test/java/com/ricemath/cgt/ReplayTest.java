package com.ricemath.cgt;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;

/** Replays exact ABI slots emitted from the repository's generated test tables. */
public final class ReplayTest {
    private ReplayTest() { }

    private static int number(long bits) { return (int) Double.longBitsToDouble(bits); }
    private static long numeric(long value) { return Double.doubleToRawLongBits(value); }
    private static Cgt.Dyadic dyadic(long[] a, int offset) {
        return new Cgt.Dyadic(a[offset], number(a[offset + 1]));
    }
    private static Cgt.U128 wide(long[] a, int offset) { return new Cgt.U128(a[offset], a[offset + 1]); }
    private static int[] ints(long[] a, int offset) {
        return Arrays.stream(a).skip(offset).mapToInt(ReplayTest::number).toArray();
    }
    private static byte[] bytes(long[] a) {
        byte[] out = new byte[a.length];
        for (int i = 0; i < a.length; i++) out[i] = (byte) number(a[i]);
        return out;
    }
    private static String text(long[] a) {
        var out = new StringBuilder();
        for (int i = 1; i < a.length; i++) out.append((char) number(a[i]));
        return out.toString();
    }
    private static long[] numeric(int[] a) { return Arrays.stream(a).mapToLong(ReplayTest::numeric).toArray(); }
    private static long[] slots(Cgt.Dyadic d) { return new long[]{d.num(), numeric(d.exp())}; }
    private static long[] slots(Cgt.NimMove m) { return new long[]{numeric(m.found() ? 1 : 0), numeric(m.heap()), m.size()}; }
    private static long[] slots(Cgt.U128 n) { return new long[]{n.lo(), n.hi()}; }
    private static long[] slots(Cgt.Period p) { return new long[]{numeric(p.start()), numeric(p.period())}; }
    private static long[] concat(long[]... arrays) {
        return Arrays.stream(arrays).flatMapToLong(Arrays::stream).toArray();
    }

    private static long[] call(String name, long[] a) {
        return switch (name) {
            case "nim_product" -> new long[]{Cgt.nimProduct(a[0], a[1])};
            case "nim_square" -> new long[]{Cgt.nimSquare(a[0])};
            case "nim_power" -> new long[]{Cgt.nimPower(a[0], a[1])};
            case "nim_inverse" -> new long[]{Cgt.nimInverse(a[0])};
            case "nim_sqrt" -> new long[]{Cgt.nimSqrt(a[0])};
            case "nim_trace" -> new long[]{Cgt.nimTrace(a[0])};
            case "nim_order" -> new long[]{Cgt.nimOrder(a[0])};
            case "nim_discrete_log" -> new long[]{Cgt.nimDiscreteLog(a[0], a[1])};
            case "nim_is_primitive" -> new long[]{numeric(Cgt.nimIsPrimitive(a[0]) ? 1 : 0)};
            case "nim_product_128" -> slots(Cgt.nimProduct128(wide(a, 0), wide(a, 2)));
            case "nim_square_128" -> slots(Cgt.nimSquare128(wide(a, 0)));
            case "nim_power_128" -> slots(Cgt.nimPower128(wide(a, 0), wide(a, 2)));
            case "nim_inverse_128" -> slots(Cgt.nimInverse128(wide(a, 0)));
            case "nim_winning_move" -> slots(Cgt.nimWinningMove(a));
            case "staircase_nim_winning_move" -> slots(Cgt.staircaseNimWinningMove(a));
            case "lasker_nim_grundy" -> new long[]{Cgt.laskerNimGrundy(a[0])};
            case "lasker_nim_is_p_position" -> new long[]{numeric(Cgt.laskerNimIsPPosition(a) ? 1 : 0)};
            case "misere_nim_is_p_position" -> new long[]{numeric(Cgt.misereNimIsPPosition(a) ? 1 : 0)};
            case "moore_nim_is_p_position" -> new long[]{numeric(Cgt.mooreNimIsPPosition(Arrays.copyOfRange(a, 1, a.length), number(a[0])) ? 1 : 0)};
            case "green_tree_value" -> new long[]{Cgt.greenTreeValue(ints(a, 0))};
            case "green_graph_value" -> new long[]{Cgt.greenGraphValue(ints(a, 0))};
            case "blue_red_string_value" -> slots(Cgt.blueRedStringValue(bytes(a)));
            case "from_sign_expansion" -> slots(Cgt.fromSignExpansion(bytes(a)));
            case "birthday" -> new long[]{Cgt.birthday(dyadic(a, 0))};
            case "simplest_between" -> slots(Cgt.simplestBetween(number(a[0]) == 0 ? null : dyadic(a, 1), number(a[3]) == 0 ? null : dyadic(a, 4)));
            case "subtraction_period" -> slots(Cgt.subtractionPeriod(ints(a, 0)));
            case "octal_grundy", "hex_grundy", "subtraction_grundy", "octal_period" -> {
                int[] out = new int[number(a[0])];
                if (name.equals("octal_period")) {
                    var p = Cgt.octalPeriod(text(a), out);
                    yield concat(new long[]{numeric(p.found() ? 1 : 0)}, slots(p), numeric(out));
                }
                if (name.equals("subtraction_grundy")) Cgt.subtractionGrundy(ints(a, 1), out);
                else if (name.equals("octal_grundy")) Cgt.octalGrundy(text(a), out);
                else Cgt.hexGrundy(text(a), out);
                yield numeric(out);
            }
            case "sign_expansion" -> {
                byte[] out = new byte[number(a[2])];
                int length = Cgt.signExpansion(dyadic(a, 0), out);
                long[] result = new long[length];
                for (int i = 0; i < length; i++) result[i] = numeric(out[i]);
                yield result;
            }
            case "canonical_options" -> {
                var o = Cgt.canonicalOptions(dyadic(a, 0));
                yield concat(new long[]{numeric(o.hasLeft() ? 1 : 0), numeric(o.hasRight() ? 1 : 0)}, slots(o.left()), slots(o.right()));
            }
            case "thermograph_of_number" -> {
                var graph = Cgt.thermographOfNumber(dyadic(a, 0));
                var data = new ArrayList<long[]>();
                data.add(slots(graph.mast())); data.add(slots(graph.temperature()));
                data.add(new long[]{numeric(graph.left().size()), numeric(graph.right().size())});
                for (var wall : List.of(graph.left(), graph.right())) {
                    for (var point : wall) { data.add(slots(point.temperature())); data.add(slots(point.value())); }
                }
                yield concat(data.toArray(long[][]::new));
            }
            case "wythoff_pair", "wythoff_winning_move" -> {
                var pair = name.equals("wythoff_pair") ? Cgt.wythoffPair(a[0]) : Cgt.wythoffWinningMove(a[0], a[1]);
                yield name.equals("wythoff_pair") ? new long[]{pair.a(), pair.b()}
                    : new long[]{numeric(pair.found() ? 1 : 0), pair.a(), pair.b()};
            }
            case "is_wythoff_p_position" -> new long[]{numeric(Cgt.isWythoffPPosition(a[0], a[1]) ? 1 : 0)};
            default -> throw new AssertionError("Unmapped function: " + name);
        };
    }
    private static long[] parse(String text) {
        if (text.equals("-")) return new long[0];
        return Arrays.stream(text.split(",")).mapToLong(x -> Long.parseUnsignedLong(x, 16)).toArray();
    }
    private static void replay(String[] fields) {
        long[] actual = new long[0];
        int status = 0;
        String field = "-";
        try { actual = call(fields[2], parse(fields[4])); }
        catch (CgtException e) { status = e.code(); field = e.field().isEmpty() ? "-" : e.field(); }
        BindingTest.check(status == Integer.parseInt(fields[6]) && field.equals(fields[7])
            && Arrays.equals(actual, parse(fields[5])), fields[2] + " " + fields[3]
            + ": status=" + status + ", field=" + field + ", result=" + Arrays.toString(actual));
    }
    /** Run every bound row and check stream completeness.
     * @param args native stream path
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        var lines = Files.readAllLines(Path.of(args[0]));
        int count = 0, skipped = 0;
        var functions = new HashSet<String>();
        String[] good = null;
        for (String line : lines.subList(0, lines.size() - 1)) {
            String[] fields = line.split("\t", -1);
            BindingTest.check(fields.length == 8 && fields[0].equals("R"), "Malformed stream row");
            count++;
            if (fields[2].equals("thermograph")) { skipped++; continue; }
            functions.add(fields[2]);
            replay(fields);
            if (fields[6].equals("0") && !fields[5].equals("-")) good = fields;
        }
        BindingTest.check(lines.getLast().equals("END " + count), "Stream row count");
        BindingTest.check(functions.size() == 36 && skipped == 30, "Missing function coverage");
        // Prove the comparator catches a corrupted expected result.
        BindingTest.check(good != null, "No successful row");
        String[] changed = good.clone();
        long[] wrong = parse(changed[5]); wrong[0] ^= 1;
        changed[5] = Arrays.stream(wrong).mapToObj(x -> String.format("%016x", x)).collect(java.util.stream.Collectors.joining(","));
        boolean rejected = false;
        try { replay(changed); } catch (AssertionError e) { rejected = true; }
        BindingTest.check(rejected, "Comparator accepted a wrong result");
        System.out.println("Java exact replay: PASS (" + (count - skipped) + " rows, " + functions.size() + " functions)");
    }
}
