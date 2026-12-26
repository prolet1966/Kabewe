package app.kabewe.engine;

import java.io.*;
import java.net.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
import javax.net.ssl.HttpsURLConnection;
import java.security.cert.Certificate;

// This process exits immediately after the test. No system settings or
// installed-app handlers are changed. All test responses come from memory.
public final class Utf8Probe {
    static final String TITLE="雪山 🌄 · 風景";
    static final class Fixture extends HttpsURLConnection {
        final byte[] data;
        Fixture(URL url) {
            super(url);
            String body;
            switch (url.getHost()) {
                case "safebooru.org":
                    body="[{\"id\":1,\"rating\":\"general\",\"preview_url\":\"https://safebooru.org/a.jpg\","
                        +"\"file_url\":\"https://safebooru.org/b.jpg\",\"tags\":\""+TITLE+"\"}]";
                    break;
                case "wallpaperscraft.com":
                    body="src=\"https://images.wallpaperscraft.com/image/single/mountain_300x168.jpg\" alt=\""+TITLE+"\"";
                    break;
                default:throw new AssertionError("unexpected fixture URL");
            }
            data=body.getBytes(StandardCharsets.UTF_8);
        }
        public String getCipherSuite(){return "fixture";}
        public Certificate[] getLocalCertificates(){return null;}
        public Certificate[] getServerCertificates(){return null;}
        public void connect(){}
        public void disconnect(){}
        public boolean usingProxy(){return false;}
        public int getResponseCode(){return 200;}
        public long getContentLengthLong(){return data.length;}
        public String getHeaderField(String key){return null;}
        public InputStream getInputStream(){return new ByteArrayInputStream(data);}
    }
    public static void main(String[] args) {
        try {
            URL.setURLStreamHandlerFactory(protocol->"https".equals(protocol)?new URLStreamHandler(){
                protected URLConnection openConnection(URL url){return new Fixture(url);}
            }:null);
            for(int source:new int[]{5,9}) {
                ArrayList<Discover.Item> result=Discover.search(source,0,false,"",0);
                if(result.size()!=1||!result.get(0).title.contains(TITLE))
                    throw new AssertionError("UTF-8 source "+source);
            }
            System.out.println("PASS offline UTF-8, supplementary characters, JSON and HTML");
            System.exit(0);
        } catch (Throwable t) {t.printStackTrace();System.exit(1);}
    }
}
