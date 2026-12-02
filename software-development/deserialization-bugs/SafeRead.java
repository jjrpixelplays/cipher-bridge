// SafeRead.java - allowlist what ObjectInputStream may create (JEP 290)
import java.io.*;
public class SafeRead {
    record Order(String id, int qty) implements Serializable {}
    static final ObjectInputFilter ONLY_ORDERS = ObjectInputFilter.Config
        .createFilter("SafeRead$Order;java.lang.String;maxdepth=5;!*");
    static Object readTrusted(byte[] data) throws Exception {
        var raw = new ByteArrayInputStream(data);
        try (var in = new ObjectInputStream(raw)) {
            in.setObjectInputFilter(ONLY_ORDERS);  // BEFORE readObject
            return in.readObject();       // anything else is rejected
        }
    }
    public static void main(String[] args) throws Exception {
        var out = new ByteArrayOutputStream();
        new ObjectOutputStream(out).writeObject(new Order("A1", 2));
        System.out.println(readTrusted(out.toByteArray()));  // Order[...]
    }
}
