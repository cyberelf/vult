# 工作流模型检查记录

在仓库根目录运行 [check.ps1](../check.ps1)，使用本地 Java 21、TLC 2.20（修订号 `22bd004`），单 worker，未设置深度或时间上限。工具包 SHA-256 为 `120EDAE8A8C303F8017FC1687D52E4FA0C193EC4580037C7C0544ECF778D260C`。

| 模型 | 配置 | 生成状态 | 不同状态 | 搜索深度 | 剩余队列 | 结果 |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| AutoLock | [safety](../safety.cfg) | 385 | 64 | 13 | 0 | 通过 |
| AutoLock | [liveness](../liveness.cfg) | 76 | 25 | 9 | 0 | 通过 |
| KeyLifecycle | [key-lifecycle](../key-lifecycle.cfg) | 54,172 | 19,587 | 18 | 0 | 通过 |
| Updater | [updater](../updater.cfg) | 1,088 | 138 | 9 | 0 | 通过 |

## 反例检查

每次从正确模型复制一份临时文件，只做表中的一处修改。使用 `SPECIFICATION Spec`，每次只启用目标性质。三个转换性质使用 `PROPERTY`，其他使用 `INVARIANT`。下表各项均得到对应的 TLC 反例。原始模型保留全部保护条件。

| 临时模型中的变动 | TLC 报告的违反项 |
| --- | --- |
| 改名时把原密钥强制替换为第二个值 | NoSecretLoss |
| 将成功响应的掩码换成临时明文 | NoPlaintextExposure |
| 只改元数据时仍取出原值 | MinimalPlaintext |
| 使用旧名称重新加密 | EncryptionContextConsistency |
| 去掉写入前的名称冲突检查 | CompositeUniqueness |
| 允许编辑尚未结束时完成锁定 | NoWriteAfterLock |
| 回滚时改动元数据位 | AtomicUpdate |
| 开始更新时跳过确认版本匹配 | NoInstallWithoutConsent |
| 接受任意验签结果 | NoUnverifiedInstall |
| 允许安装当前版本 | NoDowngrade |
| 启动安装时不再重新判断锁定状态 | LockBeforeInstall |
| 两个请求各自检查自己的空闲状态，忽略对方 | NoConcurrentInstall |

模型假设和未覆盖范围见[说明](../README.md)。
