package app.kabewe.engine;

import java.io.*;
import java.security.DigestOutputStream;
import java.security.MessageDigest;
import java.util.concurrent.Callable;
import java.util.concurrent.CancellationException;
import java.util.function.BooleanSupplier;

// Each attempt owns its scratch file. Only a complete download can reach the library.
final class StagedImage implements AutoCloseable {
    static final int MAX_BYTES = 16 * 1024 * 1024;
    final File file;
    private byte[] hash;

    private StagedImage(File dir) throws IOException {
        file = File.createTempFile("incoming", ".tmp", dir);
    }

    byte[] digest() { return hash.clone(); }

    static StagedImage download(File dir, BooleanSupplier cancelled,
                                Callable<InputStream> open) throws Exception {
        return NetworkRetry.read(cancelled, () -> {
            StagedImage image = new StagedImage(dir);
            boolean complete = false;
            try {
                try (InputStream in = open.call()) {
                    image.copy(in, cancelled);
                }
                complete = true;
                return image;
            } finally {
                if (!complete) image.close();
            }
        });
    }

    // The caller retains ownership of a local import stream.
    static StagedImage local(File dir, InputStream in) throws Exception {
        StagedImage image = new StagedImage(dir);
        try {
            image.copy(in, () -> false);
            return image;
        } catch (Throwable e) {
            image.close();
            throw e;
        }
    }

    private void copy(InputStream in, BooleanSupplier cancelled) throws Exception {
        if (in == null) throw new IOException("empty");
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        long started = System.nanoTime();
        int remaining = MAX_BYTES;
        byte[] buf = new byte[32768];
        try (OutputStream out = new DigestOutputStream(new FileOutputStream(file), digest)) {
            while (true) {
                if (cancelled.getAsBoolean()) throw new CancellationException();
                int n = in.read(buf);
                remaining = Policy.chunk(remaining,n,System.nanoTime()-started);
                if (remaining==-1) throw new IOException("deadline");
                if (remaining==-2) throw new IOException("limit");
                if (remaining==-3) throw new EOFException("empty");
                if (n<0) break;
                out.write(buf,0,n);
            }
        }
        hash = digest.digest();
    }

    @Override public void close() { file.delete(); }
}
