package app.kabewe.engine;

import java.io.*;
import java.net.*;
import java.util.concurrent.CancellationException;
import javax.net.ssl.SSLException;

public class RetryTest {
    private static void check(Exception failure, int expected) throws Exception {
        int[] tries = {0};
        try {
            NetworkRetry.read(() -> false, () -> { tries[0]++; throw failure; });
            throw new AssertionError();
        } catch (Exception e) {
            if (e != failure || tries[0] != expected) throw new AssertionError(e);
        }
        System.out.println(failure + " calls=" + tries[0]);
    }
    public static void main(String[] args) throws Exception {
        int[] n = {0};
        int result = NetworkRetry.read(() -> false, () -> {
            if (++n[0] == 1) throw new EOFException();
            return 42;
        });
        if (n[0] != 2 || result != 42) throw new AssertionError();
        check(new SocketTimeoutException(), 2);
        check(new UnknownHostException(), 2);
        check(new SocketException(), 2);
        check(new IOException("HTTP 429"), 1);
        check(new IOException("HTTP 403"), 1);
        check(new SSLException("TLS"), 1);
        check(new IOException("limit"), 1);
        check(new IOException("full"), 1);
        int[] checks = {0};
        try {
            NetworkRetry.read(() -> ++checks[0] >= 3, () -> {
                if (checks[0] != 1) throw new AssertionError();
                throw new EOFException();
            });
            throw new AssertionError();
        } catch (CancellationException expected) {}
        System.out.println("PASS recovery, bounded retries, permanent errors and cancellation");
    }
}
