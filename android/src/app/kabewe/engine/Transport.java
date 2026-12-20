package app.kabewe.engine;

import android.content.SharedPreferences;
import java.io.ByteArrayInputStream;
import java.io.DataInputStream;
import java.io.EOFException;
import java.io.IOException;
import java.io.InputStream;
import java.net.ConnectException;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.net.SocketTimeoutException;
import java.net.UnknownHostException;
import java.util.Arrays;
import javax.net.ssl.SSLException;
import org.json.JSONException;

final class Transport {
    static volatile SharedPreferences prefs;

    Transport() {
    }

    static boolean usb() {
        return prefs != null && prefs.getBoolean("usb", false);
    }

    static boolean routed(String str) {
        return Policy.matches(str,Policy.ROUTED);
    }

    static InputStream fetch(String str) throws IOException {
        if (!Policy.matches(str,Policy.RELAY_URL)) {
            throw new IOException("url");
        }
        try {
            Socket socket = new Socket();
            try {
                socket.connect(new InetSocketAddress("127.0.0.1", 39481), 800);
                socket.setSoTimeout(25000);
                socket.getOutputStream().write((str + "\n").getBytes("US-ASCII"));
                DataInputStream dataInputStream = new DataInputStream(socket.getInputStream());
                int i = dataInputStream.readInt();
                if (i < 0 && i >= -599) {
                    throw new IOException("HTTP " + (-i));
                }
                if (i <= 0 || i > 16777216) {
                    throw new IOException("size");
                }
                byte[] bArr = new byte[i];
                dataInputStream.readFully(bArr);
                ByteArrayInputStream byteArrayInputStream = new ByteArrayInputStream(bArr);
                socket.close();
                return byteArrayInputStream;
            } catch (Throwable th) {
                try {
                    socket.close();
                } catch (Throwable th2) {
                    th.addSuppressed(th2);
                }
                throw th;
            }
        } catch (EOFException | ConnectException e) {
            return Core.direct(str);
        }
    }

    static String error(Exception exc) {
        if (exc instanceof SocketTimeoutException) {
            return "连接超时，请检查网络或在设置中开启 USB 辅助";
        }
        if (exc instanceof UnknownHostException) {
            return "图源地址解析失败";
        }
        if (exc instanceof SSLException) {
            return "安全连接失败，已停止请求";
        }
        String message = exc.getMessage();
        if (exc instanceof EOFException) return "响应为空或传输中断";
        if ("limit".equals(message)) return "数据超过读取限制";
        if ("deadline".equals(message)) return "传输超过 30 秒";
        if ("format".equals(message)) return "图片格式或尺寸不支持";
        if ("decode".equals(message)) return "图片解码失败";
        if ("rename".equals(message)) return "无法保存图片文件";
        if ("HTTP 403".equals(message)) {
            return "站点拒绝访问或要求验证（403）";
        }
        if ("HTTP 429".equals(message)) {
            return "图源限流，请稍后重试";
        }
        if (message != null && message.matches("HTTP [0-9]+")) {
            return message;
        }
        if (exc instanceof JSONException) {
            return "未收到有效的公开数据";
        }
        return "full".equals(message) ? "图库达到上限或存储空间不足" : "读取失败，请检查网络或图片格式";
    }
}
