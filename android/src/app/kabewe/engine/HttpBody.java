package app.kabewe.engine;

import java.io.*;
import java.net.HttpURLConnection;
import java.net.ProtocolException;

final class HttpBody extends FilterInputStream {
    private final HttpURLConnection connection;
    private long remaining;

    HttpBody(HttpURLConnection connection) throws IOException {
        super(connection.getInputStream());
        this.connection = connection;
        // Encoded/chunked responses may expose a wire length, not the decoded length.
        remaining = connection.getContentEncoding() == null
                && connection.getHeaderField("Transfer-Encoding") == null
                ? connection.getContentLengthLong() : -1;
    }

    private void record(long count) throws EOFException {
        long next=Policy.body(remaining,count);
        if(next==-2) throw new EOFException("truncated");
        if(next==-3) throw new EOFException("excess data");
        remaining=next;
    }

    @Override public int read() throws IOException {
        int value = in.read();
        record(value < 0 ? -1 : 1);
        return value;
    }

    @Override public int read(byte[] bytes, int offset, int length) throws IOException {
        int n;
        try {
            n = in.read(bytes, offset, length);
        } catch (ProtocolException e) {
            if (!"unexpected end of stream".equals(e.getMessage())) throw e;
            throw (EOFException) new EOFException("truncated").initCause(e);
        }
        record(n);
        return n;
    }

    @Override public long skip(long n) throws IOException {
        long count = in.skip(n);
        record(count);
        return count;
    }

    @Override public void close() throws IOException {
        try {
            super.close();
        } finally {
            connection.disconnect();
        }
    }
}
