# Desktop Foundation

## Goal

交付一个可在 Windows 与 macOS 持续构建、可运行和可测试的 Pi Switch 桌面基础工程，
让后续模型、Packages、资源、网关、会话、用量和同步子任务能够在统一的安全边界、类型契约、
平台端口和产品界面壳上增量实现，而不需要重建项目骨架。

本子任务只交付基础能力和确定性演示状态，不实现或伪装任何尚未接入的 Pi 业务操作。

## Requirements

- **F1 - Reproducible workspace:** 建立 npm 与 Cargo workspace、锁文件、严格 TypeScript、
  React/Vite/Tauri 2 开发与构建脚本，以及统一的格式化、lint、测试和依赖审计入口。干净检出
  后使用文档化的受支持 Node/Rust 版本即可安装和运行，不依赖全局 JavaScript 包。
- **F2 - Secure desktop boundary:** Tauri renderer 只能调用显式注册的类型化命令；首个版本
  不启用任意 shell、文件系统或远程 JavaScript 能力。CSP、capabilities、窗口下限和应用标识
  进入版本控制，开发/发布构建使用同一安全边界。
- **F3 - Typed contracts:** Rust 拥有 `AppBootstrapDto`、`PiContextDto`、`OperationStateDto` 和
  `AppErrorDto` 等基础契约，并生成前端 TypeScript bindings。命令错误包含稳定 code、面向用户
  的安全消息、可选 field/operation/diagnostic ID 与 retryable，不向 renderer 暴露内部错误链。
- **F4 - Persistence foundation:** 使用 bundled SQLite 提供单连接初始化、事务化追加迁移和
  repository 边界。初始 schema 只包含 `app_meta`、`ui_preferences` 与脱敏 `diagnostics`；空库可
  从零迁移并重复打开，未来 schema 版本不被旧应用静默降级。数据库层禁止新增秘密值字段。
- **F5 - Platform ports:** 定义路径、原子文件、可执行发现、系统安全存储、废纸篓、终端、网络
  接口、开机启动和文件监听端口。Child 01 提供可编译的 Windows/macOS 适配器边界与确定性
  fake；未实现的副作用必须返回 typed unsupported error，不能假装成功或回退到不安全实现。
- **F6 - Operational shell:** 实现父 PRD UI1 的常驻 Pi-only 导航、Pi 上下文栏、活动/诊断入口
  和所有一级路由占位页。Overview 使用明确的“正在检测/尚未连接/只读/可用”演示状态，不显示
  虚假的已安装 Pi、模型、同步或网关结果。模型等后续页面说明当前可用结果并保留稳定布局。
- **F7 - UI system and accessibility:** 建立语义 design tokens、系统/浅色/深色主题、简体中文
  与英文资源、Lucide 图标、键盘焦点、skip link、可访问名称和 reduced-motion 基线。满足父
  PRD UI12-UI14：`1280x800` 与 `960x640` 无重叠，导航可折叠，动态状态不改变固定控制尺寸。
- **F8 - Deterministic frontend data:** 使用 TanStack Router/Query 建立路由和 backend-state
  边界；开发和测试可注入确定性 mock transport，生产 renderer 只使用生成 bindings。loading、
  empty、read-only、error 与 recovery-required 使用共享的可访问状态组件，不以 toast 代替。
- **F9 - Observability and redaction:** Rust 初始化结构化 tracing 与安全 redaction；前端错误边界
  提供可恢复页面。日志、错误 DTO、fixture 和截图不得包含真实用户路径、凭据或 Pi 内容。
- **F10 - Verification and CI:** 提供 Rust/前端单元测试、Playwright 浏览器 UI 测试、SQLite
  集成测试、Windows/macOS CI 和 Tauri debug/release 编译入口。CI 固定工具版本、使用缓存但
  不依赖本机状态，并为后续 packaged smoke tests 留下明确入口。

## Acceptance Criteria

- [ ] **DF-AC1 (F1):** 干净安装后，format、lint、typecheck、frontend test、Rust fmt/clippy/test
  和 production frontend build 均由仓库脚本成功执行；npm/Cargo lockfile 均存在。
- [ ] **DF-AC2 (F2, F3):** 最小 Tauri 应用完成 debug 编译，renderer 通过生成 bindings 获取
  bootstrap 状态且不包含手写 response cast；capability/CSP 审查确认没有 shell、任意文件系统
  或远程脚本权限。
- [ ] **DF-AC3 (F3):** Rust 与 TypeScript 测试覆盖成功 bootstrap 及至少一个 typed failure，
  并验证用户消息不包含内部 cause、绝对用户目录或 canary secret。
- [ ] **DF-AC4 (F4):** 临时目录中的空数据库从零迁移后包含三个基础表与当前 schema 版本，
  二次打开幂等；模拟未来 schema 版本会失败关闭，事务失败不会留下半迁移。
- [ ] **DF-AC5 (F5):** 九个端口均有 trait/contract 和确定性 fake；Windows/macOS cfg 构建不会
  引入 renderer 直连 OS 的路径，unsupported adapter 返回稳定错误而非执行替代副作用。
- [ ] **DF-AC6 (F6, F8; parent AC20/AC21 foundation):** 所有 11 个一级导航目的地可通过键盘
  到达，当前项和 Pi 上下文持续可见；Pi 缺失、检测中、只读和恢复阻塞 fixture 均显示准确能力
  与下一步，不呈现尚未实现的成功操作。
- [ ] **DF-AC7 (F7; parent AC24 foundation):** Overview 与至少一个密集列表占位页在
  `1280x800`、`960x640` 的中文/英文、浅色/深色代表组合截图中无文字遮挡、关键动作截断、
  导航溢出或加载跳位，并通过 axe 严重级别检查。
- [ ] **DF-AC8 (F8):** route refresh、unknown route、query loading/failure 和 renderer error
  boundary 有自动化测试；mock transport 不能被 production build 默认启用。
- [ ] **DF-AC9 (F9):** Rust/前端测试使用 canary secret 扫描错误与日志输出，诊断只包含稳定
  ID 和脱敏上下文；默认日志级别不记录 command payload。
- [ ] **DF-AC10 (F10):** Windows 与 macOS CI 分别执行前后端质量门和 Tauri 编译；本机完成
  可执行的前端 UI 测试及当前平台 Rust/Tauri 验证，未能在本机执行的签名/notarization 明确
  留给最终发布子任务。

## Out of Scope

- 真实 Pi 发现、版本兼容判断、配置读写、模型资料和 secret broker。
- Package、提示词、Skills、MCP、翻译、网关、用量、会话、同步或凭据保险库业务实现。
- 生产级系统安全存储、原子替换、废纸篓、终端、网卡绑定、开机启动与 watcher 适配器；本任务
  冻结端口并提供显式 unsupported 边界，后续拥有这些能力的子任务实现。
- 安装包签名、macOS notarization、自动更新和最终品牌资产；这些属于 Child 12。

## Parent Traceability

- Parent task: `07-25-pi-desktop-management-center`
- Parent inputs: R1/R8/R9/R10，UI1/UI12/UI13/UI14，AC9/AC20/AC21/AC24。
- Shared technical source: parent `design.md` sections 3, 4, 6-8, 11-15。
- Dependency: none. Child 02 and all later children depend on this task's accepted workspace and contracts.
