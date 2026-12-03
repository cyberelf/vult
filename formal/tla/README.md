# TLA+ 自动锁定模型

使用 Java 21 和 [TLC](https://github.com/tlaplus/tlaplus/releases/tag/v1.8.0) 执行检查。

```powershell
./formal/tla/check.ps1 -TlcJar C:/path/to/tla2tools.jar
```

两套配置各使用两个保险库、两个抽象计时步的超时阈值和一个 TLC worker。两套配置均须通过。

| 配置 | 检查范围 | 不同状态数 |
| --- | --- | ---: |
| [safety.cfg](safety.cfg) | 允许用户活动和手动锁定，检查 `TypeOK`、`Isolation`、`NoPrematureLock` | 64 |
| [liveness.cfg](liveness.cfg) | 持续空闲且后台动作满足弱公平，检查 `TypeOK`、`Isolation`、`EventuallyLocks` | 25 |

状态数来自 2026-12-03 使用 TLC `faafd17` 的复跑。旧版 Windows Hello 同步遗漏和提前锁定竞态的反例日志仍可查阅。 [Hello 反例](results/legacy.log) · [提前锁定反例](results/race.log) · [旧五配置复跑记录](results/recheck-all.log)

## 模型与 Rust 的对应关系

- `core` 对应核心认证状态，`gui` 对应 GUI 后端会话缓存。`Unlock` 抽象 PIN 或 Windows Hello 认证成功后的核心解锁和会话同步。`FailOrCancel` 将失败或取消抽象为状态原样保留。
- `Tick` 对应 `start_activity_counter`，在 `Limit` 饱和。`Activity` 重置空闲计数，对应 `update_activity`。`ManualLock` 对应 `lock`。
- `Check` 把已经到期的后台工作标记为待处理。用户活动、手动锁定和重新解锁都可能发生在待处理工作真正执行之前。`Commit` 在一次状态转换里检查当前核心状态与计时，并执行锁定。Rust 的 `auto_lock_if_needed` 在同一会话状态写锁内完成判断和锁定，认证转换锁串行化 PIN、Hello 和锁定操作。 [Rust 实现](../../src/gui/auth_manager.rs)
- `Isolation` 检查单次转换对其他保险库的状态和计时没有影响。`NoPrematureLock` 检查待处理工作是否曾在当前会话尚未超时时锁定它。
- `Quiet = TRUE` 禁用用户活动和手动锁定，允许再次解锁。`Tick`、`Check` 和 `Commit` 的弱公平假设保证持续可执行的动作最终执行。

TLC 结果覆盖这两套有限配置及其假设。模型将认证结果、提交锁定等操作抽象为原子动作，未覆盖真实时间与休眠、认证内部异步交错、前端锁定事件投递、密钥清除或 Rust 实现精化。
