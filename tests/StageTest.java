package app.kabewe.engine;

import java.io.*;
import java.net.*;
import java.nio.file.*;
import java.security.MessageDigest;
import java.util.*;
import java.util.concurrent.CancellationException;

public class StageTest {
    static class Response extends HttpURLConnection {
        final byte[] data;
        boolean closed;
        Response(byte[] bytes) { super(null); data=bytes; }
        public long getContentLengthLong() { return 50000; }
        public String getHeaderField(String name) { return null; }
        public InputStream getInputStream() { return new ByteArrayInputStream(data); }
        public void connect() {}
        public void disconnect() { closed=true; }
        public boolean usingProxy() { return false; }
    }
    static void check(boolean ok) { if (!ok) throw new AssertionError(); }
    public static void main(String[] args) throws Exception {
        File dir = Files.createTempDirectory("kw-stage").toFile();
        byte[] bytes = new byte[50000];
        new Random(3).nextBytes(bytes);
        Response[] attempts = {new Response(new byte[18000]), new Response(bytes)};
        int[] n = {0};
        try(StagedImage image=StagedImage.download(dir,()->false,()->new HttpBody(attempts[n[0]++]))) {
            check(n[0]==2 && attempts[0].closed && attempts[1].closed);
            check(Arrays.equals(bytes,Files.readAllBytes(image.file.toPath())));
            check(Arrays.equals(image.digest(),MessageDigest.getInstance("SHA-256").digest(bytes)));
            check(dir.list().length==1);
        }
        check(dir.list().length==0);
        int[] reads={0};
        try {
            StagedImage.download(dir,()->++reads[0]>2,()->new ByteArrayInputStream(bytes));
            throw new AssertionError();
        } catch (CancellationException expected) { check(dir.list().length==0); }
        int[] opened={0};
        try {
            StagedImage.download(dir,()->false,()->{
                opened[0]++;
                return new ByteArrayInputStream(new byte[StagedImage.MAX_BYTES+1]);
            });
            throw new AssertionError();
        } catch (IOException e) { check("limit".equals(e.getMessage()) && opened[0]==1); }
        try (StagedImage local=StagedImage.local(dir,new ByteArrayInputStream(bytes))) {
            check(local.file.length()==bytes.length);
        }
        check(dir.delete());
        System.out.println("PASS truncated HTTP recovery, SHA-256, stream close, cancellation, size cap, cleanup");
    }
}
