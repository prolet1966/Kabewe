package app.kabewe.engine;

import java.io.EOFException;
import java.net.SocketException;
import java.net.SocketTimeoutException;
import java.net.UnknownHostException;
import java.util.concurrent.Callable;
import java.util.concurrent.CancellationException;
import java.util.function.BooleanSupplier;

final class NetworkRetry {
    private NetworkRetry() {}

    // One repeat for a transient transport error. Never replay HTTP errors,
    // TLS rejection, format/size checks or library mutations.
    static <T> T read(BooleanSupplier cancelled, Callable<T> request) throws Exception {
        for (int attempt=0;;attempt++) {
            if (cancelled.getAsBoolean()) throw new CancellationException();
            try {
                return request.call();
            } catch (Exception e) {
                boolean transientFailure=e instanceof SocketException || e instanceof SocketTimeoutException
                        || e instanceof UnknownHostException || e instanceof EOFException;
                int wait=Policy.readPlan(attempt+1,transientFailure,cancelled.getAsBoolean());
                if (wait==-2) throw new CancellationException();
                if (wait<0) throw e;
                Thread.sleep(wait);
            }
        }
    }
}
