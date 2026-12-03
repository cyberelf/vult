# 超时失效修复与验证报告

日期：2026-12-03

本报告记录当时的缺陷、修复与五配置验证结果。当前可运行的 TLC 配置见 [自动锁定模型说明](../../formal/tla/README.md)。

## 范围与结论
本次针对桌面保险库空闲自动锁定排查。确认 Windows Hello 解锁路径存在确定的状态同步缺陷，已修复；另修复畸形密文导致调试构建 panic 的问题。未改动加密算法、数据库格式或认证策略。

## 根因与修复
PIN 初始化和解锁经过 AuthManager，更新核心认证状态和 GUI 会话状态。Windows Hello 命令直接调用 AuthService，只更新核心状态。原 should_auto_lock 先判断 GUI is_unlocked，因此即使后台计数递增，也始终跳过锁定。

修复分两层：成功的 Windows Hello 解锁后同步 GUI 状态并重置活动计数；超时判断以核心认证状态为准，避免 GUI 缓存遗漏成为绕过条件。失败或取消不会执行同步。现有后台检查仍每 10 秒运行一次，因此锁定并非精确在第 300 秒发生。

解密函数原先对空密文使用 debug_assert，外部畸形输入在调试构建会引发 panic。现移除此断言，让 AES-GCM 对非法密文返回认证错误；非法 nonce 长度仍提前返回错误。

## 验证覆盖与证据分类
- 有限域穷举：真实 should_auto_lock 方法，核心状态 2 种、GUI 状态 2 种、阈值 0～4 秒、计数 0～5 秒，共 120 组状态；逐组验证活动重置后的结果，共 240 次断言。覆盖锁定、解锁、状态不一致、零阈值、阈值前后及恰好到期。
- 超时集成：保留现有 5 个测试，新增核心直接解锁后的超时回归，以及多保险库隔离、错误 PIN 和锁定后密钥不可访问场景。
- 非法输入：nonce 长度 0～24、密文长度 0～15，共 400 组输入，要求返回错误且不 panic。
- 加密回归：明文长度 0、1、15、16、17、64、1024；明确要求加解密成功，验证错误密钥拒绝，并逐字节篡改 nonce、密文和认证标签，要求拒绝。
- 保留现有 Argon2、密钥派生、盐隔离和属性测试。

这些穷举和回归测试不等于对整个系统的形式化证明。原 Kani 文件大量采用 if let Ok，操作失败时可能不执行任何断言，且随机数、昂贵 KDF 及“不同输入必然无碰撞”等断言不适合作为未经说明的全称安全证明。现替换为范围明确的非法 nonce 拒绝 harness（长度 0～16，排除合法长度 12），不使用随机源或 KDF。

## 形式化验证限制
本机 cargo kani 不可用；新 harness 未执行，也不宣称已经证明。普通 cargo test 不编译 cfg(kani) 分支。后续应在兼容的 Kani 环境执行 cargo kani --harness invalid_nonce_rejected，并记录工具版本、完整输出和展开边界。

本次没有证明 AES-GCM 或 Argon2 的密码学安全性、随机源质量、内存清零机器码性质、操作系统挂起后的精确超时语义，或全部并发交错。后台检查与锁定之间仍为既有两阶段流程，可能与用户活动竞争；这不在当前有限域检查的证明范围内。

## 实机验收边界
没有通过真实 Windows Hello 硬件和桌面 UI 完整复现。需要在构建后的应用分别使用 PIN 和 Windows Hello 解锁，空闲至少 5 分钟加一个检查周期，确认界面锁定、明文清除、后续操作要求重新认证；持续活动时不应提前锁定，取消 Hello 不应解锁。自动化测试覆盖后端路径，不能替代该实机验收。

## 验证执行结果
库级完整测试：112 passed，0 failed。最终质量检查及全套测试结果见下方补充。
最初完整检查受前端构建目录缺失阻挡；当前终端未提供 npm，使用临时目录中的 Node.js 工具链补建前端后重试。

### 最终结果
- quick_check.sh backend：通过（Clippy -D warnings、cargo fmt、cargo check）。
- npm run build：通过，存在既有 Svelte 弃用/未使用样式警告。
- cargo test --features "cli gui"：各测试目标汇总 165 passed、0 failed；34 个文档示例 ignored。库单元测试 112，自动锁定集成 7，生物识别可用性 4，生物识别集成 8，CLI 22，行内编辑 8，其他集成 3，文档测试 1。
- git diff --check：通过。
- Kani：未安装，未执行；Windows Hello 实机 E2E：未执行。

PowerShell 将原生工具 stderr 编译进度包装成 NativeCommandError，外层执行状态不能单独代表测试失败；上述结论依据日志中每个测试目标的 test result，均为 ok。日志保留在仓库根目录 timeout-quality.log、timeout-tests.log、timeout-library-tests.log。

代码修复已完成并通过可执行检查；完整形式化证明和实机验收仍不可宣称完成。现有用户工作区的三个 Python 缓存删除未改动。

## TLA+ / TLC 补充（2026-12-03）
模型及重现说明：../../formal/tla/README.md，模型 AutoLock.tla，原始日志 formal/tla/results/。
实际运行 TLC 1.8.0、Java 21、单 worker；两个保险库、阈值 2：状态类型与动作隔离检查通过（128 个不同状态），持续空闲加弱公平假设下最终锁定通过（25 个不同状态）。旧版 Hello 同步遗漏通过负向配置成功复现活性反例。

**新增未解决问题**：race 配置发现 Check → Activity → Commit 竞态；活动已经重置计数，后台仍执行旧锁定决定。该结果细化了此前报告中的并发限制，不能将现有修复称为所有超时语义均正确。登记为问题 #4；本轮只补充形式化证据，没有修改运行时代码。

TLA+ 检查已经实际执行，与尚未执行的 Kani 检查不同。模型不包含真实 GUI 事件、认证过程内部 await、操作系统或内存清零，不能代替实现精化证明和 Windows Hello 实机验收。详情及四种配置结果以 formal/tla/README.md 为准。

## #4 竞态修复与模型增量
已将后台自动锁定改为同一活动写锁内重新检查并提交；新增认证转换 Mutex，覆盖 PIN 与 Hello 解锁、初始化、手动/自动锁定。自动锁定事件在转换锁释放前发出，减少新会话与旧锁定事件发出的交错；不保证前端接收事件的时序。

新增 Recheck 参数、race_fixed.cfg，与旧 race 反例对照。五配置含通用安全、空闲活性、旧 Hello 故障、旧竞态、修复后竞态检查。race_fixed 检查 64 个不同状态、417 个生成状态，NoPrematureLock 通过。没有新增独立的密码算法模型或会话编号模型。

新增 Rust 回归 stale_timeout_decisions_are_rechecked，覆盖活动重置、锁定后重新解锁、正常到期和重复检查。详细映射与限制见 formal/tla/README.md。

最终验证：backend quick_check 通过（Clippy、fmt、check）；完整 cargo test --features "cli gui" 退出码 0，166 passed、0 failed、34 ignored，日志 timeout-race-final.log。TLC 五种配置均符合预期：三种通过，两种负向配置保留反例。本轮未修改前端；上一轮生产构建已通过。硬件验收及 Kani 仍未执行。
