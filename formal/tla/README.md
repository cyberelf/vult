# Vult 的 TLA+ 模型

使用 Java 21 和 [TLC](https://github.com/tlaplus/tlaplus/releases) 执行检查。脚本依次运行四套配置，任意一项失败都会停止并返回错误。

```powershell
./formal/tla/check.ps1 -TlcJar C:/path/to/tla2tools.jar
```

下表来自使用 TLC 2.20（修订号 `22bd004`）和一个 worker 的[完整搜索记录](results/workflows.md)。四套配置的搜索队列均已清空，未发现违反下列性质的状态或转换。

| 配置 | 检查范围 | 不同状态数 |
| --- | --- | ---: |
| [safety.cfg](safety.cfg) | 允许用户活动和手动锁定，检查 `TypeOK`、`Isolation`、`NoPrematureLock` | 64 |
| [liveness.cfg](liveness.cfg) | 持续空闲且后台动作满足弱公平，检查 `TypeOK`、`Isolation`、`EventuallyLocks` | 25 |
| [key-lifecycle.cfg](key-lifecycle.cfg) | 保留密钥、限制明文、名称与加密上下文一致、联合唯一、原子提交和锁定顺序 | 19,587 |
| [updater.cfg](updater.cfg) | 指定版本的确认、验签、禁止降级、安装前锁定、安装互斥 | 138 |

## 密钥编辑

[KeyLifecycle.tla](KeyLifecycle.tla) 从两条同名、不同应用的记录出发。两个抽象密钥值、四组名称和一个表示元数据变化的布尔值构成有限输入。空应用名和未指定应用名归为一组。模型覆盖已有记录的编辑、失败和重试，创建与删除由 Rust 测试覆盖。

- `Begin` 抽象 [KeyService::update](../../src/services/key_service.rs) 获取会话读锁并进入 SQLite 写事务。允许竞争者按不同顺序获得事务。锁定请求进入等待后，已获准的写入可以完成，新请求需要等待。锁定生效后不能再写入（`LockExclusion`、`NoWriteAfterLock`）。
- `Prepare` 区分仅修改元数据、改名并保留原值、主动替换。只有后两种需要临时明文。`MinimalPlaintext` 检查临时值的生命周期，`NoPlaintextExposure` 检查编辑响应只包含掩码或错误。显式查看与复制不属于编辑响应。
- `Write` 和 `Rollback` 抽象事务结果。`AtomicUpdate` 比较整个期望行以及另一条未编辑的记录，失败必须保留原状态。`NoSecretLoss` 检查未指定替换时的值，`EncryptionContextConsistency` 检查名称和加密上下文，`CompositeUniqueness` 检查联合唯一性。

## 桌面更新

[Updater.tla](Updater.tla) 使用两个竞争的请求、一个当前版本和两个候选新版本。无可用更新、检查失败和不合格的目标都清空候选。版本和签名是抽象标记。模型将前端确认视为可信输入，[原生更新器](../../src/gui/updates.rs) 负责匹配版本、下载验签、锁定和启动安装程序。

- `NoInstallWithoutConsent` 检查请求确认的版本与当前候选一致。`NoDowngrade` 要求严格更新，`NoUnverifiedInstall` 要求验签通过且签名绑定同一版本。
- `NoConcurrentInstall` 检查下载到交接期间只有一个请求持有安装权限。`LockBeforeInstall` 检查交接时保险库已锁定。模型允许锁定后、取得认证转换锁之前发生重新解锁。

## 验证边界

这些有限配置只检验抽象状态机。它们不证明 Rust 与模型等价，也不证明内存物理清零、签名算法、网络可用性、跨进程协调、进程崩溃恢复或操作系统安装程序行为。实际加密及错误路径见 [服务测试](../../src/services/key_service.rs)、[并发编辑测试](../../tests/inline_editing_test.rs) 和 [更新器测试](../../src/gui/updates.rs)。

## 自动锁定

两套自动锁定配置各使用两个保险库和两个抽象计时步的超时阈值。旧版 Windows Hello 同步遗漏和提前锁定竞态的反例日志仍可查阅。 [Hello 反例](results/legacy.log) · [提前锁定反例](results/race.log) · [旧五配置复跑记录](results/recheck-all.log)

### 模型与 Rust 的对应关系

- `core` 对应核心认证状态，`gui` 对应 GUI 后端会话缓存。`Unlock` 抽象 PIN 或 Windows Hello 认证成功后的核心解锁和会话同步。`FailOrCancel` 将失败或取消抽象为状态原样保留。
- `Tick` 对应 `start_activity_counter`，在 `Limit` 饱和。`Activity` 重置空闲计数，对应 `update_activity`。`ManualLock` 对应 `lock`。
- `Check` 把已经到期的后台工作标记为待处理。用户活动、手动锁定和重新解锁都可能发生在待处理工作真正执行之前。`Commit` 在一次状态转换里检查当前核心状态与计时，并执行锁定。Rust 的 `auto_lock_if_needed` 在同一会话状态写锁内完成判断和锁定，认证转换锁串行化 PIN、Hello 和锁定操作。 [Rust 实现](../../src/gui/auth_manager.rs)
- `Isolation` 检查单次转换对其他保险库的状态和计时没有影响。`NoPrematureLock` 检查待处理工作是否曾在当前会话尚未超时时锁定它。
- `Quiet = TRUE` 禁用用户活动和手动锁定，允许再次解锁。`Tick`、`Check` 和 `Commit` 的弱公平假设保证持续可执行的动作最终执行。

TLC 结果覆盖这两套有限配置及其假设。模型将认证结果、提交锁定等操作抽象为原子动作，未覆盖真实时间与休眠、认证内部异步交错、前端锁定事件投递、密钥清除或 Rust 实现精化。
