use super::jni::{Env, Kind::*, Mode::*, R, V};
use crate::runtime::Java_app_kabewe_engine_Policy_readPlan as retry_delay;

// Keep the original exception object and cause. Never repeat a storage write,
// an HTTP error, a certificate rejection or an interrupted request.
fn read(env: Env, token: usize, request: usize) -> R {
    let cancelled = || -> Result<bool, V> {
        Ok(env.call(Virtual, c"java/util/function/BooleanSupplier", c"getAsBoolean", c"()Z", Bool, token, &[])?.i() != 0)
    };
    let cancellation = || env.fail(c"java/util/concurrent/CancellationException");
    for attempt in 1..=2 {
        if cancelled()? {
            return Err(cancellation());
        }
        let error = match env.call(Virtual, c"java/util/concurrent/Callable", c"call", c"()Ljava/lang/Object;", Object, request, &[]) {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        if !env.instance(error.p(), c"java/lang/Exception")? {
            return Err(error);
        }
        let transient = env.instance(error.p(), c"java/net/SocketException")?
            || env.instance(error.p(), c"java/net/SocketTimeoutException")?
            || env.instance(error.p(), c"java/net/UnknownHostException")?
            || env.instance(error.p(), c"java/io/EOFException")?;
        match retry_delay(0, 0, attempt, transient as u8, cancelled()? as u8) {
            -2 => return Err(cancellation()),
            delay if delay < 0 || attempt == 2 => return Err(error),
            delay => {
                env.call(Static, c"java/lang/Thread", c"sleep", c"(J)V", Void, 0, &[delay as u64])?;
            }
        }
    }
    unreachable!()
}

#[no_mangle]
pub extern "system" fn Java_app_kabewe_engine_NetworkRetry_read__Ljava_util_function_BooleanSupplier_2Ljava_util_concurrent_Callable_2(
    env: Env,
    _class: usize,
    cancelled: usize,
    request: usize,
) -> usize {
    env.finish(read(env, cancelled, request)) as usize
}
