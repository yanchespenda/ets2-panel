package io.github.yanchespenda.ets2panel

import java.io.IOException
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.NetworkInterface
import java.net.SocketTimeoutException

/** Asks the local network which PCs run ets2-panel. Without Android classes. */
object Discovery {
    private const val PORT = 25800
    private const val QUESTION = "ets2-panel?"
    private val ANSWER = Regex("ets2-panel ([0-9]{1,5})(?: (.*))?", RegexOption.DOT_MATCHES_ALL)

    /**
     * Blocks for about two seconds. Calls [found] once for every PC, with its
     * address ("192.168.1.5:25800") and its name, which may be empty.
     */
    @Throws(IOException::class)
    fun search(found: (address: String, name: String) -> Unit) {
        val seen = mutableSetOf<String>()
        val question = QUESTION.toByteArray()
        DatagramSocket().use { socket ->
            socket.broadcast = true
            // Asked more than once, because Wi-Fi loses broadcasts easily.
            repeat(4) {
                for (address in broadcastAddresses()) {
                    try {
                        socket.send(DatagramPacket(question, question.size, address, PORT))
                    } catch (_: IOException) {
                        // This network does not allow it; another one may.
                    }
                }
                val end = System.nanoTime() + 500_000_000
                while (true) {
                    val left = (end - System.nanoTime()) / 1_000_000
                    if (left <= 0) break
                    socket.soTimeout = left.toInt()
                    val packet = DatagramPacket(ByteArray(128), 128)
                    try {
                        socket.receive(packet)
                    } catch (_: SocketTimeoutException) {
                        break
                    }
                    val answer = ANSWER.matchEntire(String(packet.data, 0, packet.length)) ?: continue
                    val (port, name) = answer.destructured
                    val address = "${packet.address.hostAddress}:$port"
                    if (seen.add(address)) found(address, name.trim())
                }
            }
        }
    }

    private fun broadcastAddresses(): Set<InetAddress> {
        val networks = NetworkInterface.getNetworkInterfaces().toList().filter { it.isUp && !it.isLoopback }
        return networks.flatMap { it.interfaceAddresses }.mapNotNull { it.broadcast }.toSet() +
            InetAddress.getByName("255.255.255.255")
    }
}
