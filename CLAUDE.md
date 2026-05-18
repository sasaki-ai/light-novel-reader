# Light Novel Reader

离线优先的轻小说阅读器桌面应用。Tauri v2 + Vue3 + Element Plus。

## 常用命令

```powershell
# 开发（桌面应用 + HMR）
cd frontend && pnpm tauri dev

# 仅前端检查
cd frontend && pnpm build          # TypeScript + Vite 构建
cd frontend/src-tauri && cargo check  # Rust 编译检查

# Git（需手动设置 PATH 或重开终端）
$env:Path = [System.Environment]::GetEnvironmentVariable("Path","Machine") + ";" + [System.Environment]::GetEnvironmentVariable("Path","User")
```

## 架构

```
Vue3 UI (Pinia stores)  ──组件只读写 Store，不直接调 Tauri/HTTP──
       │                        │
  Tauri Commands (Rust)    HTTP/Axios (仅在线)
       │                        │
  SQLite + 文件系统        Spring Boot + PostgreSQL
  EPUB 解析 (rbook)        REST API
```

**核心原则：阅读器功能永不依赖网络。** 社区功能离线时显示占位提示。

## 项目结构

```
light-novel-reader/
├── frontend/                        # Tauri + Vue3
│   ├── src/
│   │   ├── views/                   # LibraryView ReaderView BookDetailView SettingsView CommunityView AuthView
│   │   ├── stores/                  # reader library auth settings (Pinia + persistedstate)
│   │   ├── services/                # tauriCommands.ts (invoke wrapper)  httpClient.ts (Axios)
│   │   ├── types/index.ts           # TS 接口，与 Rust serde 结构体对应
│   │   └── router/
│   ├── src-tauri/
│   │   └── src/
│   │       ├── commands/            # epub_commands file_commands storage_commands
│   │       ├── epub/                # parser.rs metadata.rs
│   │       ├── db/mod.rs            # SQLite (rusqlite)
│   │       └── lib.rs               # 命令注册
│   └── package.json
├── backend/                         # Spring Boot 3.x + MyBatis + PostgreSQL (Phase 2)
└── docker-compose.yml
```

## 关键数据流

### 导入书籍
1. `LibraryView.vue` → 拖拽/文件对话框 → 获取 `.epub`/`.txt` 路径
2. `importBook(path)` → `parse_book()` (Rust) → 返回 `BookMetadata`
3. `saveLocalBook(metadata)` → SQLite `local_books` 表 → 返回 `LocalBook`（含 id）
4. `library.addBook(book)` → Pinia store

### 阅读章节
1. `ReaderView.vue` → `loadChapter(spineIndex)` 
2. `getChapter(filePath, index, nextTocIndex?)` → `extract_epub_chapter()` (Rust)
3. Rust 侧：取 spine entry → 读取 XHTML → 内联图片/CSS → 合并插图页（夹在 `index` 和 `nextTocIndex` 之间的 spine 条目）
4. 返回完整 HTML → `v-html` 渲染

### EPUB 章节模型
- **spine**：EPUB 内所有 XHTML 页面（50+），包括正文和插图
- **TOC (NCX/NAV)**：逻辑目录（~10 条），只含正文标题
- `ChapterInfo.index` = spine index（调用 `getChapter` 时使用）
- `ChapterInfo.nextTocIndex` = 下一个 TOC 章节的 spine index（用于合并插图）
- 侧边栏显示顺序号 = `v-for` 的 `i + 1`，非 spine index

## 数据库（SQLite）

路径：`%APPDATA%/light-novel-reader/data.db`

- `local_books` — 书架（file_path UNIQUE）
- `reading_progress` — 进度（book_id UNIQUE, FK cascade）
- `bookmarks` — 书签（FK cascade）
- `settings` — key-value 设置
- `sync_queue` — 待同步队列

## EPUB 图片处理

5 种图片来源均覆盖：
1. `<img src="...">` （大小写不敏感）
2. `<image href="..." xlink:href="...">` （SVG）
3. `background-image: url(...)` （CSS）
4. `<object data="...">` （部分 EPUB 使用）
5. `style="background-image: url(...)"` （内联样式）

匹配逻辑：3 轮查找（resource key → entry.href() → entry id），路径归一化（去首 `/`、percent-decode、小写）。

调试：终端 `[SCAN]` = XHTML 中发现的图片引用，`[DEBUG] Images:` = 各类型内联计数，`=== EPUB Image Manifest Dump ===` = 全部图片清单。

清除旧 DB 后重新导入：`Remove-Item "$env:APPDATA\light-novel-reader\data.db"`

## 注意事项

- Rust 侧 `rbook` crate 的 `EpubManifestEntry` 用 `entry.href().as_str()` / `entry.key()` / `entry.resource()`，**不要**用 `entry.data()`（私有字段）
- `Href` 有 `.as_str()` 和 `.decode()` 方法
- TOC `children().flatten()` 已按 order 排序，但 spine index 顺序不同，需按 spine 重排
- Element Plus 图标统一用 `@element-plus/icons-vue`，组件内直接 import
- PowerShell 无 `&&`/`||`，用 `; if ($?) { }` 串联
- 每个新 PowerShell 会话需重设 `$env:Path` 才能用 git/gh

## 当前进度

- [x] EPUB/TXT 解析（元数据 + 章节 + 图片内联）
- [x] 书架（拖拽导入 + 文件对话框 + 网格展示）
- [x] 阅读器（章节渲染 + 主题切换 + 字体/行高设置）
- [x] 章节导航（上下章 + 侧边栏目录 + 插图自动合并）
- [x] 位置记忆（CFI + chapter index 恢复）
- [x] 书籍详情（标题编辑 + 删除 + 时间展示）
- [x] 书内全文搜索
- [x] 书签（CRUD）
- [ ] 分页模式（pagination）
- [ ] 社区功能（需 Spring Boot 后端）
- [ ] 云同步
