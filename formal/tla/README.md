# TLA+ 自动锁定模型

## 重现
使用 Java 21 与官方 TLC 1.8.0：
https://github.com/tlaplus/tlaplus/releases/tag/v1.8.0

```powershell
./formal/tla/check.ps1 -TlcJar C:/path/to/tla2tools.jar
```
脚本要求 safety、liveness 成功，legacy 返回时间性质违例（13），race 返回不变量违例（12）。后两者是保留的反例，不是证明通过。原始执行日志见 results/。

## 抽象与实现映射
- core：AuthService 的认证状态；gui：AuthManager 会话缓存。
- Unlock：认证成功及 GUI 同步的合并抽象；hello + Legacy 模拟旧版同步遗漏。失败、取消抽象为无状态变化，不验证操作系统或密码校验器。
- Tick：start_activity_counter。计数在 Limit 饱和，因只关心是否到期；不模拟真实秒数或调度延迟。
- Activity：update_activity；ManualLock：lock。
- Check / Commit：vult-gui 后台任务中 should_auto_lock 与 lock_with_event 的两阶段调用。pending 保留已作出的决定，活动和新会话不会撤销它，对应当前实现。
- 每个 vault 的转换独立，Isolation 检查单个动作不能改变两个 vault。没有建模实际前端保险库切换。

## 实际检查结果（2026-12-03）
两个保险库，阈值 2，单 worker，无对称约简或状态裁剪：
- safety：TypeOK、Isolation 通过；128 个不同状态，929 个生成状态。
- liveness：Quiet=TRUE，禁用活动和手动锁定，对 Tick、Check、Commit 施加弱公平；EventuallyLocks、Isolation 通过，25 个不同状态，86 个生成状态。
- legacy：旧版 Hello 路径违反 EventuallyLocks；64 个不同状态。core=true、gui=false、age=Limit 后可永久停滞。
- race：当前实现违反 NoPrematureLock；25 个不同状态后发现反例，搜索提前结束，不能视为完整状态数。

竞态最短反例：解锁 → Tick → Tick → Check → Activity（age=0）→ Commit（仍然锁定）。同一结构允许 Check → 手动锁定 → 重新解锁 → 旧 Commit。后者尚未设置独立的会话编号性质，不能声称已独立验证。

## 边界
这是有限实例检查，不是 Rust 精化证明或任意保险库数量的定理。Unlock 和锁定内部暂时合并为原子动作，未覆盖其内部 await、认证进行中的取消、密钥零化、敏感操作 TOCTOU、GUI 事件延迟/丢失、系统休眠、异常和操作系统密码库。gui 仅表示后端会话缓存，不是前端 UI 状态。失败/取消安全性由模型定义假设，不是此次独立验证成果。

Quiet 是持续空闲的专用配置，不代表一般活动场景也必须最终锁定。弱公平只确保持续可执行的后台动作最终执行，不保证现实时间内的调度或 300 秒精确截止。

下一步应为 Check/Commit 加入会话代次及活动版本校验，并在同一串行化边界完成判定与核心锁定，之后更新模型和实现回归测试。本次仅补充模型、运行证据和报告，没有将该竞态冒充已修复。

TLC 配置与公平性参考：
https://github.com/tlaplus/vscode-tlaplus/blob/master/resources/knowledgebase/tlc-config-files.md
https://dl.tlapl.us/tlatoolbox/doc/model/overview-page.html

## 竞态修复后的模型增量
新增 Recheck 参数与 race_fixed.cfg。同一 AutoLock 模块现有五种配置，并非五套独立实现模型：
- safety：当前修复语义的状态类型及保险库隔离。
- liveness：持续空闲、后台弱公平下最终锁定。
- legacy：保留 Windows Hello 同步缺失的负向模型。
- race：保留旧两阶段锁定反例。
- race_fixed：提交锁定时重新检查核心状态及计时，要求 NoPrematureLock，实际通过：64 个不同状态，417 个生成状态。

Rust 对应修复：auto_lock_if_needed 在 session_state 写锁内检查并锁定，活动更新无法插入两者之间；transition Mutex 覆盖 PIN 初始化/解锁、Hello 认证、手动锁定与自动锁定。后台直接调用该方法。锁定事件在自动锁定临界区内发出。回归测试覆盖 Check→Activity、Check→Lock→Unlock、实际到期锁定及重复检查。

Recheck 模型的 pending 表示唤醒后待执行的后台检查，不再赋予旧判断执行权。它可在新会话真正到期后执行，符合重新检查当前会话的语义；不保证旧任务必须取消。未增加会话编号、前端事件投递模型或 Rust 精化证明。

此前“竞态尚未修复”的说明保留为发现记录；此次已修复运行时代码，并用 race_fixed 对照旧 race。原 results/safety.log 与 liveness.log 是前轮证据，最新五配置重跑输出见 results/recheck-all.log。
