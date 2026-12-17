package io.github.yanchespenda.ets2panel;

import java.io.IOException;
import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.InetAddress;
import java.net.InterfaceAddress;
import java.net.NetworkInterface;
import java.net.SocketTimeoutException;
import java.nio.charset.StandardCharsets;
import java.util.Collections;
import java.util.HashSet;
import java.util.Set;
import java.util.function.BiConsumer;

/** Asks the local network which PCs run ets2-panel. Plain Java, without Android. */
final class Discovery {
    private static final int PORT = 25800;
    private static final byte[] QUESTION = "ets2-panel?".getBytes(StandardCharsets.US_ASCII);
    private static final String ANSWER = "ets2-panel ";

    private Discovery() {}

    /**
     * Blocks for about two seconds. Calls {@code found} once for every PC, with
     * its address ("192.168.1.5:25800") and its name, which may be empty.
     */
    static void search(BiConsumer<String, String> found) throws IOException {
        Set<String> seen = new HashSet<>();
        try (DatagramSocket socket = new DatagramSocket()) {
            socket.setBroadcast(true);
            // Asked more than once, because Wi-Fi loses broadcasts easily.
            for (int round = 0; round < 4; round++) {
                for (InetAddress address : broadcastAddresses()) {
                    try {
                        socket.send(new DatagramPacket(QUESTION, QUESTION.length, address, PORT));
                    } catch (IOException e) {
                        // This network does not allow it; another one may.
                    }
                }
                long end = System.nanoTime() + 500_000_000L;
                long left;
                while ((left = (end - System.nanoTime()) / 1_000_000) > 0) {
                    socket.setSoTimeout((int) left);
                    DatagramPacket packet = new DatagramPacket(new byte[128], 128);
                    try {
                        socket.receive(packet);
                    } catch (SocketTimeoutException e) {
                        break;
                    }
                    String[] answer = parse(new String(packet.getData(), 0, packet.getLength(), StandardCharsets.UTF_8));
                    if (answer != null) {
                        String address = packet.getAddress().getHostAddress() + ":" + answer[0];
                        if (seen.add(address)) {
                            found.accept(address, answer[1]);
                        }
                    }
                }
            }
        }
    }

    /** Port and name, or null if this is not an answer. */
    static String[] parse(String text) {
        if (!text.startsWith(ANSWER)) {
            return null;
        }
        String[] parts = text.substring(ANSWER.length()).split(" ", 2);
        if (!parts[0].matches("[0-9]{1,5}")) {
            return null;
        }
        return new String[] {parts[0], parts.length > 1 ? parts[1].trim() : ""};
    }

    private static Set<InetAddress> broadcastAddresses() throws IOException {
        Set<InetAddress> addresses = new HashSet<>();
        addresses.add(InetAddress.getByName("255.255.255.255"));
        for (NetworkInterface network : Collections.list(NetworkInterface.getNetworkInterfaces())) {
            if (network.isUp() && !network.isLoopback()) {
                for (InterfaceAddress address : network.getInterfaceAddresses()) {
                    if (address.getBroadcast() != null) {
                        addresses.add(address.getBroadcast());
                    }
                }
            }
        }
        return addresses;
    }
}
