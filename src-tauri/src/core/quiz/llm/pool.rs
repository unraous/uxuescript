use anyhow::Result;
use parking_lot::Mutex as SyncMutex;
use std::collections::HashMap;
use std::sync::{
    Arc, LazyLock, Weak,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use tokio::sync::{Mutex, Notify, Semaphore, SemaphorePermit};
use tokio::time::{Duration, Instant};

/// 同一次求解的批次共享限流冷却；恢复后错开发送，避免一起重试。
#[derive(Default)]
struct Cooldown(Mutex<Option<Instant>>);

impl Cooldown {
    /// 仅等待当前冷却期结束而不推进间隔，用于获取许可前让出并发槽位。
    async fn wait_until_ready(&self) {
        loop {
            let deadline = *self.0.lock().await;
            let Some(deadline) = deadline else { return };
            if deadline <= Instant::now() {
                return;
            }
            tokio::time::sleep_until(deadline).await;
        }
    }

    async fn wait(&self) {
        loop {
            let mut next = self.0.lock().await;
            let Some(deadline) = *next else { return };
            if deadline <= Instant::now() {
                *next = Some(Instant::now() + Duration::from_millis(250));
                return;
            }
            // 等待期间释放锁，使其他批次收到 429 时仍能延长冷却。
            drop(next);
            tokio::time::sleep_until(deadline).await;
        }
    }

    async fn defer(&self, delay: Duration) {
        let mut next = self.0.lock().await;
        let deadline = Instant::now() + delay;
        *next = Some(next.map_or(deadline, |current| current.max(deadline)));
    }
}

struct InflightGuard<'a> {
    pool: &'a RequestPool,
    _slot: SemaphorePermit<'a>,
    _serial: Option<SemaphorePermit<'a>>,
}

impl Drop for InflightGuard<'_> {
    fn drop(&mut self) {
        self.pool.inflight.fetch_sub(1, Ordering::AcqRel);
        self.pool.drained.notify_waiters();
    }
}

/// 同一次求解（及并发运行的多账号标签共用同一服务商时）共享请求许可、限流冷却和串行恢复状态。
pub(super) struct RequestPool {
    slots: Semaphore,
    serial_slot: Semaphore,
    serial: AtomicBool,
    inflight: AtomicUsize,
    drained: Notify,
    cooldown: Cooldown,
}

static SHARED_POOLS: LazyLock<SyncMutex<HashMap<String, Weak<RequestPool>>>> =
    LazyLock::new(|| SyncMutex::new(HashMap::new()));

impl RequestPool {
    pub(super) fn new(concurrency: usize) -> Self {
        Self {
            slots: Semaphore::new(concurrency),
            serial_slot: Semaphore::new(1),
            serial: AtomicBool::new(false),
            inflight: AtomicUsize::new(0),
            drained: Notify::new(),
            cooldown: Cooldown::default(),
        }
    }

    /// 多个课程标签同时向同一服务商/密钥求解时共用同一并发池；
    /// 全部在途求解结束后弱引用自动失效，下一次求解恢复配置的并发数。
    pub(super) fn shared(key: String, concurrency: usize) -> Arc<Self> {
        let mut pools = SHARED_POOLS.lock();
        pools.retain(|_, pool| pool.strong_count() > 0);
        if let Some(existing) = pools.get(&key).and_then(Weak::upgrade) {
            return existing;
        }
        let pool = Arc::new(Self::new(concurrency));
        pools.insert(key, Arc::downgrade(&pool));
        pool
    }

    async fn acquire(&self) -> Result<InflightGuard<'_>> {
        let slot = self.slots.acquire().await?;
        let serial = if self.serial.load(Ordering::Acquire) {
            let guard = self.serial_slot.acquire().await?;
            // 收缩为串行后需等待此前已在途的请求全部结束，避免与长耗时多模态请求重叠继续撞 429。
            loop {
                let notified = self.drained.notified();
                if self.inflight.load(Ordering::Acquire) == 0 {
                    break;
                }
                notified.await;
            }
            Some(guard)
        } else {
            None
        };
        self.inflight.fetch_add(1, Ordering::AcqRel);
        Ok(InflightGuard {
            pool: self,
            _slot: slot,
            _serial: serial,
        })
    }

    fn shrink(&self) {
        if !self.serial.swap(true, Ordering::AcqRel) {
            log::warn!("触发 API 限流，本次求解请求并发收缩为 1");
        }
    }

    /// 对 HTTP 429 最多重试六次（含首次共七次请求）。
    /// 取服务端 Retry-After 与指数退避（1、2、4、8、16、16 秒）中的较大值，
    /// 避免并发上限为 1 且多模态单次请求耗时较长时过早耗尽重试次数。
    pub(super) async fn send<F>(&self, build_req: F) -> Result<reqwest::Response>
    where
        F: Fn() -> reqwest::RequestBuilder,
    {
        const MAX_RETRIES: u32 = 6;
        const MAX_RETRY_AFTER_SECS: u64 = 120;

        for retry in 0..=MAX_RETRIES {
            // 先等全局冷却再申请许可，避免冷却期间已占非串行槽位的批次在解冻后并发涌出。
            self.cooldown.wait_until_ready().await;
            let _guard = self.acquire().await?;
            self.cooldown.wait().await;
            let res = build_req().send().await?;

            if res.status() != reqwest::StatusCode::TOO_MANY_REQUESTS {
                return Ok(res);
            }
            let backoff_secs = (1u64 << retry).min(16);
            let retry_after = res
                .headers()
                .get("retry-after")
                .and_then(|h| h.to_str().ok()?.trim().parse::<u64>().ok());

            self.shrink();
            if let Some(secs) = retry_after
                && secs > MAX_RETRY_AFTER_SECS
            {
                log::warn!(
                    "API 限流 (429) 要求等待 {secs}s，超过单次重试上限 {MAX_RETRY_AFTER_SECS}s，放弃本次重试"
                );
                return Ok(res);
            }
            if retry == MAX_RETRIES {
                return Ok(res);
            }
            let delay = Duration::from_secs(
                retry_after.map_or(backoff_secs, |secs| secs.max(backoff_secs)),
            );
            self.cooldown.defer(delay).await;
            log::warn!(
                "触发 API 限流 (429)，将在 {:?} 后进行第 {}/{} 次重试...",
                delay,
                retry + 1,
                MAX_RETRIES
            );
        }

        unreachable!("最后一次请求直接返回响应")
    }
}

#[cfg(test)]
#[path = "../../../../tests/unit/core/quiz/llm/pool.rs"]
mod tests;
