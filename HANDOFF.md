# rdb / Turso-Inspired 课程与 Codex Handoff

## 0. 文档用途

本项目用于同时学习：

- Rust 工程开发
- 二进制文件解析
- SQLite 文件格式
- Pager 与 Page
- B-Tree Cursor
- Record 编解码
- SQL Lexer 和 Parser
- 查询执行器
- 字节码虚拟机
- Turso / SQLite 风格的 VDBE 架构

项目不以“尽快造出一个生产数据库”为目标，而是采用 CodeCrafters 风格：

1. 每一步只引入一个核心概念。
2. 每一步都有明确输入输出。
3. 每一步都有单元测试和集成测试。
4. 每一步必须保持之前所有测试通过。
5. 不允许提前实现后续功能。
6. 每一步完成后都可以独立提交。

---

# 1. 项目目标

项目正式名称：

```text
rdb
```

最终分成两个主要里程碑。

## 里程碑 A：SQLite 只读 MVP

完成到 Step 15。

能够读取真实 SQLite3 文件，并执行：

```bash
rdb sample.db .dbinfo
rdb sample.db .tables
rdb sample.db "SELECT COUNT(*) FROM users"
rdb sample.db "SELECT id, name FROM users"
rdb sample.db "SELECT id, name FROM users WHERE country = 'SG'"
```

执行架构：

```text
SQL
 ↓
Lexer
 ↓
Parser
 ↓
AST
 ↓
Direct Executor
 ↓
Catalog
 ↓
Table Cursor
 ↓
B-Tree
 ↓
Pager
 ↓
SQLite 文件
```

## 里程碑 B：Turso 风格 Mini VDBE

完成到 Step 22。

把直接执行器替换为：

```text
SQL
 ↓
Lexer
 ↓
Parser
 ↓
AST
 ↓
Compiler
 ↓
Bytecode Program
 ↓
Mini VDBE
 ↓
B-Tree Cursor
 ↓
Pager
```

支持：

```sql
EXPLAIN SELECT id, name
FROM users
WHERE country = 'SG';
```

能够看到类似：

```text
0|Init|1|0|0|
1|OpenRead|0|2|0|users
2|Rewind|0|10|0|
3|Column|0|2|1|country
4|String|0|0|2|SG
5|NotEqual|1|2|9|
6|RowId|0|0|3|
7|Column|0|1|4|name
8|ResultRow|3|2|0|
9|Next|0|3|0|
10|Halt|0|0|0|
```

这里不要求和 SQLite 的 Opcode 编号或格式完全一致，只要求整体架构相似。

---

# 2. 第一阶段明确不做的事情

在 Step 22 之前，禁止实现：

```sql
CREATE TABLE
INSERT
UPDATE
DELETE
DROP TABLE
ALTER TABLE

JOIN
ORDER BY
GROUP BY
LIMIT
OFFSET
DISTINCT
UNION
子查询
窗口函数
```

存储层暂不实现：

- 写入 SQLite 文件
- Page Cache
- Dirty Page
- WAL
- Rollback Journal
- 事务
- 并发
- 文件锁
- MVCC
- Freelist
- B-Tree Split
- 索引查询
- `WITHOUT ROWID`
- Virtual Table
- UTF-16
- 加密数据库
- 数据库修复
- 异步 I/O

允许读取索引存在的数据库，但 MVP 不使用索引执行查询。

---

# 3. 外部行为契约

## 3.1 CLI 格式

```bash
rdb <database-file> <command-or-sql>
```

成功结果写入：

```text
stdout
```

错误写入：

```text
stderr
```

成功退出码：

```text
0
```

普通错误退出码：

```text
1
```

参数使用错误退出码：

```text
2
```

## 3.2 Usage

缺少参数时：

```text
usage: rdb <database-file> <command-or-sql>
```

写入 `stderr`，退出码为 `2`。

## 3.3 错误格式

所有运行时错误统一为：

```text
error: <具体错误>
```

示例：

```text
error: file not found: sample.db
error: invalid SQLite database header
error: table not found: users
error: column not found: nickname
error: unsupported feature: WITHOUT ROWID
error: SQL syntax error at byte 14: expected FROM
```

不得输出 Rust Backtrace，不得直接 Panic。

## 3.4 `.dbinfo`

Step 08 后：

```bash
rdb sample.db .dbinfo
```

输出：

```text
database page size: 4096
number of tables: 2
```

## 3.5 `.tables`

```bash
rdb sample.db .tables
```

输出：

```text
apples users
```

规则：

- 只显示用户表
- 排除名称以 `sqlite_` 开头的内部表
- 排除索引、View 和 Trigger
- 按表名升序排列
- 使用一个空格分隔
- 最后带换行
- 没有用户表时输出空行

## 3.6 查询结果格式

```sql
SELECT id, name FROM users;
```

输出：

```text
1|Alice
2|Bob
```

规则：

| 类型 | 输出 |
|---|---|
| `NULL` | 空字符串 |
| `INTEGER` | 十进制 |
| `REAL` | Rust `f64::to_string()` 结果 |
| `TEXT` | 原文本 |
| `BLOB` | 大写十六进制 |
| 多列 | `|` 分隔 |
| 多行 | 换行分隔 |
| 表头 | 不输出 |

字符串中即使包含 `|`，MVP 也不转义。这是本项目 CLI 契约，不是通用序列化格式。

---

# 4. SQL 子集

## 4.1 支持的文法

```text
statement
    := select_statement semicolon?

select_statement
    := SELECT projection FROM identifier where_clause?

projection
    := COUNT '(' '*' ')'
     | '*'
     | identifier (',' identifier)*

where_clause
    := WHERE identifier '=' literal

literal
    := signed_integer
     | string
     | NULL
```

## 4.2 示例

支持：

```sql
SELECT COUNT(*) FROM users;
SELECT * FROM users;
SELECT id FROM users;
SELECT id, name FROM users;
SELECT name, id FROM users;
SELECT id, name FROM users WHERE id = 10;
SELECT id, name FROM users WHERE country = 'SG';
select name from users where id = -10;
```

## 4.3 标识符规则

第一期支持：

- 普通标识符：`users`
- 下划线：`user_profiles`
- ASCII 字母大小写不敏感
- 双引号标识符：`"user table"`

暂不支持：

- 反引号标识符
- 方括号标识符
- `schema.table`
- `table.column`
- 列别名
- 表别名

## 4.4 字符串规则

支持：

```sql
'Alice'
'hello world'
'Alice''s book'
```

其中：

```sql
'Alice''s book'
```

表示：

```text
Alice's book
```

## 4.5 WHERE 语义

MVP 只支持：

```sql
column = literal
```

规则：

- `INTEGER` 与 `INTEGER` 比较
- `TEXT` 与 `TEXT` 比较
- 相同类型按值比较
- 不实现 SQLite 完整的 Type Affinity 转换
- `NULL = NULL` 不匹配任何行
- `NULL = 1` 不匹配
- `NULL = 'a'` 不匹配
- 不支持 `IS NULL`
- 不支持 `AND`、`OR`
- 不支持 `>`、`<`、`!=`

遇到未支持操作符必须返回明确错误，不能静默忽略。

---

# 5. 架构边界

最终目标依赖关系：

```text
cli
 ↓
engine
 ↓
sql ──────────┐
 ↓            │
compiler      │
 ↓            │
vm            │
 ↓            │
catalog       │
 ↓            │
btree         │
 ↓            │
record        │
 ↓            │
pager         │
 ↓            │
header        │
```

必须遵守：

- `pager` 不知道 SQL 的存在。
- `record` 不知道表名和列名。
- `btree` 不解析 SQL。
- `sql` 不读取数据库文件。
- `catalog` 不负责 CLI 输出。
- `cli` 不直接解析 Page。
- `vm` 通过 Cursor 访问 B-Tree。
- `compiler` 不直接读取数据库行。
- `Value` 放在共享模块，避免模块循环依赖。

---

# 6. 目标目录结构

目录可以逐步形成，不需要 Step 00 一次创建全部空文件。

```text
rdb/
├── Cargo.toml
├── AGENTS.md
├── HANDOFF.md
├── README.md
├── docs/
│   ├── ARCHITECTURE.md
│   ├── PROGRESS.md
│   └── LIMITATIONS.md
├── scripts/
│   └── generate_fixtures.py
├── fixtures/
│   ├── empty_4096.db
│   ├── one_table_1024.db
│   ├── schema_multi_page_512.db
│   ├── rows_multi_page_512.db
│   ├── value_types_4096.db
│   └── overflow_512.db
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── cli.rs
│   ├── error.rs
│   ├── value.rs
│   ├── db/
│   │   ├── mod.rs
│   │   ├── bytes.rs
│   │   ├── header.rs
│   │   ├── pager.rs
│   │   ├── varint.rs
│   │   ├── record.rs
│   │   ├── catalog.rs
│   │   └── btree/
│   │       ├── mod.rs
│   │       ├── page.rs
│   │       ├── cell.rs
│   │       └── cursor.rs
│   ├── sql/
│   │   ├── mod.rs
│   │   ├── token.rs
│   │   ├── lexer.rs
│   │   ├── ast.rs
│   │   ├── parser.rs
│   │   └── ddl.rs
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── direct.rs
│   │   └── compiler.rs
│   └── vm/
│       ├── mod.rs
│       ├── opcode.rs
│       ├── program.rs
│       ├── machine.rs
│       └── cursor.rs
└── tests/
    ├── common/
    │   └── mod.rs
    ├── stage_00_cli.rs
    ├── stage_02_header.rs
    ├── stage_08_catalog.rs
    ├── stage_09_btree_cursor.rs
    ├── stage_13_count.rs
    ├── stage_14_projection.rs
    ├── stage_15_where.rs
    ├── stage_16_overflow.rs
    ├── stage_17_differential.rs
    └── stage_22_vm.rs
```

---

# 7. Rust 工程规则

## 7.1 生产代码依赖

`src/` 默认只使用 Rust 标准库。

禁止在生产依赖中加入：

- `rusqlite`
- `libsqlite3-sys`
- 完整 SQL Parser
- SQLite 文件解析库
- Turso 或 libSQL 代码
- 现成 B-Tree 数据库实现

测试代码允许使用：

- `rusqlite`，仅作为测试 Oracle
- `tempfile`
- `proptest`
- `assert_cmd`
- `predicates`

所有这些只能出现在：

```toml
[dev-dependencies]
```

## 7.2 Rust 约束

Step 22 前禁止：

- `unsafe`
- `async`
- 多线程
- 自定义宏系统
- 复杂 Trait 抽象
- 全局可变状态
- `Rc<RefCell<...>>` 作为默认逃避借用检查的方案

生产代码禁止：

```rust
unwrap()
expect()
todo!()
unimplemented!()
```

测试代码可以使用 `unwrap()`，但应尽量让失败信息明确。

## 7.3 安全解析规则

所有二进制偏移运算必须考虑溢出：

```text
checked_add
checked_sub
checked_mul
```

所有 Slice 访问都必须检查边界。

非法数据库必须返回错误，不能 Panic。

---

# 8. 通用验收门禁

每个 Step 完成时必须执行：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

如果当前 Step 引入差分测试，还需要执行：

```bash
cargo test --features oracle-tests
```

一个 Step 只有在以下条件全部满足时才算完成：

- 当前 Step 新测试通过。
- 之前所有测试仍然通过。
- 没有新的 Clippy 警告。
- 没有未完成的 `todo!()`。
- 没有提前实现下一 Step。
- 错误路径有测试。
- `docs/PROGRESS.md` 已更新。
- 当前限制已写入 `docs/LIMITATIONS.md`。
- 生产代码没有引入被禁止的依赖。
- Codex 已给出变更文件、测试结果和剩余限制报告。

---

# 9. 测试体系

## 9.1 单元测试

与模块代码放在一起，测试纯逻辑：

- 字节读取
- 大端整数
- Varint
- Page Header
- Cell
- Record
- Lexer
- Parser
- DDL Parser
- Opcode
- VM 寄存器

## 9.2 集成测试

放在 `tests/`，从外部执行二进制：

```rust
std::process::Command
```

验证：

- stdout
- stderr
- 退出码
- 真正 SQLite 文件兼容性

## 9.3 Fixture 测试

所有固定 Fixture 都必须由：

```text
scripts/generate_fixtures.py
```

可重复生成。

生成脚本应：

- 使用 Python 标准库 `sqlite3`
- 设置固定 Page Size
- 禁用 WAL
- 使用固定 SQL 和固定数据
- 删除遗留的 `-wal`、`-shm`、`-journal`
- 输出 Fixture 说明

测试不能修改仓库中的 Fixture。

## 9.4 差分测试

Step 17 后使用测试侧 `rusqlite`：

```text
同一数据库
    ↓
同一 SQL 子集
    ↓
rdb 结果
    对比
SQLite 结果
```

由于没有实现 `ORDER BY`，差分测试应：

- 对 `COUNT(*)` 直接比较
- 对 Projection 查询按 Rowid 或测试端排序后比较
- 不依赖 SQL 标准未保证的默认行顺序

## 9.5 随机化测试

隐藏测试风格应随机变化：

- Page Size
- 表名
- 列名
- 列顺序
- 行数
- Rowid
- 文本内容
- SQL 关键字大小写
- 是否带分号
- WHERE 匹配和不匹配
- 是否存在索引
- 是否存在 `AUTOINCREMENT`

禁止硬编码：

- Page Size 为 4096
- 表名为 `users`
- Root Page 为 2
- 列顺序
- 行数
- Cell 数量

---

# 10. 课程总览

| Step | 内容 | 可见能力 |
|---:|---|---|
| 00 | 项目契约和 CLI 骨架 | Usage 和错误处理 |
| 01 | 安全字节读取器 | 内部基础设施 |
| 02 | SQLite Header | `.dbinfo` Page Size |
| 03 | Pager | 按页读取文件 |
| 04 | SQLite Varint | 可解码 Cell 字段 |
| 05 | B-Tree Page Header | 可识别 Leaf / Interior |
| 06 | Table Leaf Cell | 可提取 Rowid 和 Payload |
| 07 | SQLite Record | 可解码行值 |
| 08 | sqlite_schema 和 Catalog | `.dbinfo`、`.tables` |
| 09 | Table B-Tree Cursor | 支持多页表和多页 Schema |
| 10 | SQL Lexer | SQL → Token |
| 11 | SELECT Parser | Token → AST |
| 12 | CREATE TABLE 元数据解析 | 表列信息和 Rowid Alias |
| 13 | `COUNT(*)` | 第一条查询 |
| 14 | 单列、多列和 `*` | Projection |
| 15 | `WHERE column = literal` | 只读 MVP 完成 |
| 16 | Overflow Page | 支持大 TEXT/BLOB |
| 17 | 差分、随机和损坏测试 | Reader 加固 |
| 18 | Mini VM 基础 | 手写字节码可运行 |
| 19 | VM Cursor Opcode | VM 可扫描表 |
| 20 | Projection Compiler | SELECT 编译成字节码 |
| 21 | WHERE 和 COUNT Compiler | 完整 SQL 子集进入 VM |
| 22 | 切换到 VM 和 EXPLAIN | Turso 风格里程碑完成 |
| 23 | 发布验收 | `0.1.0` |

---

# 11. Step 00：项目契约和 CLI 骨架

## 目标

建立能够稳定运行测试的 Rust 工程。

## 实现范围

创建：

```text
Cargo.toml
src/main.rs
src/lib.rs
src/cli.rs
src/error.rs
tests/stage_00_cli.rs
docs/PROGRESS.md
docs/LIMITATIONS.md
```

CLI 接受：

```bash
rdb <database-file> <command-or-sql>
```

此时不解析数据库。

已知命令可以返回：

```text
error: feature not implemented
```

## 单元测试

测试 `cli` 参数解析：

1. 无参数。
2. 只有数据库路径。
3. 有数据库路径和命令。
4. 多余参数。
5. 空命令字符串。

## 集成测试

### 测试 1：无参数

```bash
rdb
```

要求：

- 退出码 `2`
- stderr 为 Usage
- stdout 为空

### 测试 2：文件不存在

```bash
rdb missing.db .dbinfo
```

要求：

- 退出码 `1`
- stderr 以 `error:` 开头
- 不 Panic

### 测试 3：未知点命令

```bash
rdb sample.db .unknown
```

要求：

```text
error: unknown command: .unknown
```

## 禁止

- 不解析 SQLite Header。
- 不创建 B-Tree 模块。
- 不实现 SQL Parser。
- 不引入 `clap`。

## 成功标准

```bash
cargo test stage_00
```

以及通用门禁全部通过。

## 建议提交

```text
stage(00): bootstrap CLI and project contract
```

---

# 12. Step 01：安全字节读取器

## 目标

建立所有二进制解析共用的边界安全工具。

## 建议接口

```rust
pub struct ByteCursor<'a> {
    // implementation hidden
}
```

需要支持概念上的：

```text
position()
remaining()
read_u8()
read_be_u16()
read_be_u32()
read_be_u64()
take(length)
skip(length)
```

不要求接口名称完全一致，但语义必须明确。

## 核心不变量

- 读取成功后移动位置。
- 读取失败时位置不变。
- 不允许越界。
- 错误包含期望长度、剩余长度和当前位置。
- `take(0)` 合法。

## 单元测试

1. 顺序读取多个字段。
2. `u16` 大端序。
3. `u32` 大端序。
4. `u64` 大端序。
5. `take(0)`。
6. 恰好读到 Slice 结尾。
7. 越界读取。
8. 越界失败后 Position 不变。
9. `skip` 越界。
10. 空 Slice。

## 集成测试

没有新的 CLI 行为。

必须保证 Step 00 测试继续通过。

## 禁止

- 不读取文件。
- 不解析 SQLite Header。
- 不使用 `unsafe`。
- 不通过裸 Slice Index 绕过 `ByteCursor`。

## 成功标准

所有二进制读取测试通过，越界路径不 Panic。

## 建议提交

```text
stage(01): add bounds-checked byte cursor
```

---

# 13. Step 02：SQLite Database Header

## 目标

读取 SQLite 文件前 100 字节。

## 需要解析的字段

```text
Magic Header
Page Size
Reserved Bytes
Text Encoding
```

建议数据结构：

```rust
pub struct DatabaseHeader {
    pub page_size: usize,
    pub reserved_bytes: usize,
    pub text_encoding: TextEncoding,
}
```

计算：

```text
usable_size = page_size - reserved_bytes
```

## 规则

Magic Header 必须是：

```text
SQLite format 3\0
```

Page Size：

- 512 到 65536
- 必须为 2 的幂
- Header 中字段值 `1` 表示 65536

Text Encoding：

- `0`：空数据库时暂按 UTF-8
- `1`：UTF-8
- `2`：返回不支持 UTF-16LE
- `3`：返回不支持 UTF-16BE
- 其他值：数据库损坏

## 单元测试

1. Page Size 512。
2. Page Size 1024。
3. Page Size 4096。
4. 字段值 1 对应 65536。
5. Header 不足 100 字节。
6. Magic Header 错误。
7. Page Size 为 0。
8. Page Size 为 1000。
9. Reserved Bytes 大于等于 Page Size。
10. Encoding 为 0。
11. Encoding 为 1。
12. Encoding 为 2 和 3。
13. Encoding 为非法值。

## 集成测试

```bash
rdb fixtures/empty_4096.db .dbinfo
```

当前输出：

```text
database page size: 4096
```

暂时不输出表数量。

## 禁止

- 不把 Page Size 写死。
- 不读取完整文件到内存。
- 不解析 Page 1 的 B-Tree。

## 成功标准

至少使用 512、1024、4096 三种 Fixture 验证。

## 建议提交

```text
stage(02): parse SQLite database header
```

---

# 14. Step 03：Pager

## 目标

按 Page Number 读取数据库文件。

## 建议接口

```rust
pub struct Pager {
    // File
    // page_size
    // file_length
}
```

概念接口：

```text
read_page(page_number) -> page bytes
page_count()
page_size()
```

Page Number 从 `1` 开始。

计算：

```text
offset = (page_number - 1) * page_size
```

必须使用 Checked Arithmetic。

## 规则

- Page 0 非法。
- 超出文件 Page Count 非法。
- 最后一页不足 Page Size 视为数据库截断。
- 每次返回完整 Page。
- 暂不做缓存。

## 单元测试

使用临时文件写入多个不同内容的 Page：

1. Page 1 Offset。
2. Page 2 Offset。
3. 最后一页。
4. Page 0。
5. Page Count + 1。
6. 文件长度不是 Page Size 整数倍。
7. Offset 计算溢出。
8. 连续读取同一页。
9. 读取顺序与 Page Number 无关。

## 集成测试

`.dbinfo` 必须通过 `Pager` 或 `Database` 抽象完成，CLI 不直接打开文件。

## 禁止

- 不实现 Page Cache。
- 不把所有 Page 保存在 `Vec<Vec<u8>>`。
- Pager 不知道 B-Tree 类型。

## 成功标准

Pager 测试通过，Step 02 行为不变。

## 建议提交

```text
stage(03): implement one-based SQLite pager
```

---

# 15. Step 04：SQLite Varint

## 目标

实现 SQLite 1～9 字节 Varint 解码。

## 建议接口

```rust
pub fn decode_varint(bytes: &[u8]) -> Result<(u64, usize), DbError>;
```

返回：

```text
value
consumed_bytes
```

## 规则

- 前 8 个字节每个提供 7 Bit。
- 第 9 个字节提供完整 8 Bit。
- 最大长度 9 字节。
- 输入截断返回错误。
- Rowid 需要时通过 `u64 as i64` 解释二进制补码。

## 单元测试

至少覆盖：

```text
0
1
127
128
255
16383
16384
2^21 - 1
2^32
i64::MAX
u64::MAX
```

还要测试：

1. 输入为空。
2. 只有继续位但数据截断。
3. 9 字节 Varint。
4. 返回长度正确。
5. 解码后剩余字节不受影响。
6. 测试侧 Encoder 与 Decoder 的随机 Round Trip。

## 集成测试

没有新增 CLI 行为。

## 禁止

- 不实现通用 LEB128 后假设与 SQLite 相同。
- 不读取第 10 个字节。
- 不丢失 Consumed Length。

## 成功标准

固定边界测试与随机 Round Trip 通过。

## 建议提交

```text
stage(04): decode SQLite varints
```

---

# 16. Step 05：B-Tree Page Header

## 目标

识别四种 SQLite B-Tree Page。

## Page 类型

```text
0x02 Index Interior
0x05 Table Interior
0x0A Index Leaf
0x0D Table Leaf
```

建议枚举：

```rust
pub enum BtreePageKind {
    IndexInterior,
    TableInterior,
    IndexLeaf,
    TableLeaf,
}
```

## Page Header Offset

Page 1：

```text
100
```

其他 Page：

```text
0
```

## 需要解析

- Page Type
- First Freeblock
- Cell Count
- Cell Content Area
- Fragmented Free Bytes
- Right-most Child，仅 Interior Page
- Cell Pointer Array

Leaf Header 为 8 字节。

Interior Header 为 12 字节。

## 单元测试

使用手工构造 Page：

1. Table Leaf。
2. Table Interior。
3. Index Leaf。
4. Index Interior。
5. Page 1 Header Offset 100。
6. 其他 Page Offset 0。
7. Cell Count 为 0。
8. 多个 Cell Pointer。
9. Cell Pointer 越界。
10. Pointer Array 越界。
11. 非法 Page Type。
12. Interior 缺少 Right-most Pointer。
13. Cell Content Area 字段为 0 时，在 65536 Page 中解释为 65536。

## 集成测试

读取真实 SQLite Fixture 的 Page 1，确认类型和 Cell Count 可解析。

## 禁止

- 不解析 Cell 内容。
- 不遍历子 Page。
- 不支持 Freelist Page。

## 成功标准

四种 Page Header 都能被识别，但后续查询仍只使用 Table Page。

## 建议提交

```text
stage(05): parse SQLite B-tree page headers
```

---

# 17. Step 06：Table Leaf Cell

## 目标

从 Table Leaf Cell 中提取：

```text
Payload Size
Rowid
Local Payload
Overflow Page Number
```

## Cell 格式

```text
payload-size varint
rowid varint
payload local bytes
overflow-page-number?
```

## Local Payload 规则

定义：

```text
U = usable page size
P = payload size
X = U - 35
M = ((U - 12) * 32 / 255) - 23
K = M + ((P - M) % (U - 4))
```

Local Payload 长度：

```text
如果 P <= X：
    N = P
否则如果 K <= X：
    N = K
否则：
    N = M
```

Step 06 只计算并识别 Overflow，不跟随 Overflow Chain。

## 建议结果结构

```rust
pub struct TableLeafCell {
    pub rowid: i64,
    pub payload_size: usize,
    pub local_payload: Vec<u8>,
    pub overflow_page: Option<u32>,
}
```

也可以通过 Slice 避免复制，但不得引入复杂生命周期导致模块难以使用。

## 单元测试

1. 单字节 Payload Size。
2. 多字节 Payload Size。
3. 单字节 Rowid。
4. 多字节 Rowid。
5. 负 Rowid。
6. Payload 完全位于本页。
7. Payload 需要 Overflow。
8. Overflow Pointer 缺失。
9. Cell Pointer 指向 Page 外。
10. Varint 截断。
11. Local Payload 长度计算边界。
12. Reserved Bytes 影响 Usable Size。

## 集成测试

从真实 SQLite 单页表读取所有 Leaf Cell：

- Rowid 与插入值一致。
- Payload 数量与行数一致。

## 禁止

- 不解码 Record。
- 不跟随 Overflow Page。
- 不假定 Cell Content 在物理位置上有序。

## 成功标准

可以输出测试内部的：

```text
rowid
payload_size
local_payload_length
overflow_page
```

不需要新增 CLI 命令。

## 建议提交

```text
stage(06): parse SQLite table leaf cells
```

---

# 18. Step 07：SQLite Record Decoder

## 目标

将 Payload 解码为 SQLite 行值。

## Value 类型

```rust
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}
```

## Record 结构

```text
header-size varint
serial-type varint...
column body...
```

Header Size 包含自身 Varint 长度。

## Serial Type

必须支持：

| Serial Type | 结果 |
|---:|---|
| 0 | NULL |
| 1 | 1 字节有符号整数 |
| 2 | 2 字节有符号整数 |
| 3 | 3 字节有符号整数 |
| 4 | 4 字节有符号整数 |
| 5 | 6 字节有符号整数 |
| 6 | 8 字节有符号整数 |
| 7 | 8 字节浮点数 |
| 8 | Integer 0 |
| 9 | Integer 1 |
| 10、11 | 错误或不支持 |
| 偶数且 ≥12 | BLOB |
| 奇数且 ≥13 | TEXT |

长度：

```text
BLOB = (serial_type - 12) / 2
TEXT = (serial_type - 13) / 2
```

3 字节和 6 字节整数必须正确做符号扩展。

## 单元测试

1. NULL。
2. 所有整数宽度。
3. 正整数。
4. 负整数。
5. Integer 0。
6. Integer 1。
7. Real。
8. 空 Text。
9. UTF-8 Text。
10. 非法 UTF-8。
11. 空 Blob。
12. 非空 Blob。
13. 多列 Record。
14. Header Size 截断。
15. Serial Type 截断。
16. Body 截断。
17. Serial Type 10 和 11。
18. Header Size 小于自身长度。
19. Header Size 超出 Payload。

## 格式化单元测试

验证：

```text
Null -> ""
Integer(10) -> "10"
Text("Alice") -> "Alice"
Blob([0x0a, 0xff]) -> "0AFF"
```

## 集成测试

读取 `value_types_4096.db`，确认行中不同类型可以解码。

## 禁止

- 不关联列名。
- 不解析 `CREATE TABLE`。
- 不实现 SQLite Type Affinity。

## 成功标准

可以将一个 Leaf Cell 解码为：

```rust
Row {
    rowid,
    values,
}
```

## 建议提交

```text
stage(07): decode SQLite record payloads
```

---

# 19. Step 08：sqlite_schema 和 Catalog

## 目标

解析 Page 1 中的 `sqlite_schema`。

本 Step 暂时只要求 `sqlite_schema` 根页为单个 Table Leaf Page。

遇到 Interior Page 时返回：

```text
error: unsupported feature: multi-page sqlite_schema
```

Step 09 会移除该限制。

## sqlite_schema 列

按顺序：

```text
type
name
tbl_name
rootpage
sql
```

## 建议结构

```rust
pub struct SchemaEntry {
    pub object_type: String,
    pub name: String,
    pub table_name: String,
    pub root_page: u32,
    pub sql: Option<String>,
}

pub struct Catalog {
    pub entries: Vec<SchemaEntry>,
}
```

需要提供：

```text
user_tables()
table(name)
table_names()
```

表名查询使用 ASCII 大小写不敏感比较。

## 用户表过滤

只保留：

```text
type == "table"
name 不以 "sqlite_" 开头
```

必须排除：

- Index
- View
- Trigger
- `sqlite_sequence`
- 其他 SQLite 内部对象

## 单元测试

1. 正确映射五个字段。
2. Root Page 必须是 Integer。
3. SQL 可以为 NULL。
4. 非法字段数量。
5. 非法字段类型。
6. 用户表过滤。
7. 表名大小写不敏感查找。
8. 表名排序。

## 集成测试

### 空数据库

```bash
rdb empty.db .dbinfo
```

输出：

```text
database page size: 4096
number of tables: 0
```

```bash
rdb empty.db .tables
```

输出空行。

### 多表数据库

必须包含：

- 两张用户表
- 一个索引
- 一个 `AUTOINCREMENT` 表

验证：

- 索引不被统计
- `sqlite_sequence` 不被统计
- `.tables` 排序稳定

## 禁止

- 不解析列定义。
- 不执行 SQL。
- 不支持多页 Schema。
- 不把 Root Page 写死。

## 成功标准

`.dbinfo` 和 `.tables` 完整可用。

## 建议提交

```text
stage(08): build catalog from sqlite_schema
```

---

# 20. Step 09：Table B-Tree Cursor

## 目标

支持 Table Interior Page 和多页 Table B-Tree。

同时移除 Step 08 的单页 Schema 限制。

## Cursor API

概念接口：

```rust
pub struct TableCursor {
    // root page
    // traversal stack
    // current row
}
```

操作：

```text
rewind()
next()
row()
is_eof()
```

`rewind()`：

- 定位到最左侧 Leaf Page 第一条记录。
- 空表返回 EOF。

`next()`：

- 在当前 Leaf Page 内移动。
- Leaf Page 结束后回到 Interior Stack。
- 进入下一个子树。
- 最终访问 Right-most Child。

## Interior Cell

Table Interior Cell：

```text
4-byte left child page number
varint integer key
```

遍历顺序：

```text
每个 Cell 的 Left Child
最后访问 Right-most Child
```

## Rust 借用设计

Cursor 不长期持有 `&mut Pager`。

推荐：

```text
cursor.rewind(&mut pager, &header)
cursor.next(&mut pager, &header)
```

Cursor 只保存：

- Page Number
- Cell Index
- Interior Traversal Frame
- 当前 Row

这样 VM 后续可以持有多个 Cursor，而不让 Cursor 永久借用 Pager。

## 单元测试

使用手工构造的小型 Page Tree：

```text
Interior Root
├── Leaf A: rowid 1, 2
├── Leaf B: rowid 3, 4
└── Right-most Leaf C: rowid 5, 6
```

测试：

1. `rewind()` 到 Rowid 1。
2. 连续 `next()` 得到 1～6。
3. Right-most Child 未遗漏。
4. 空 Leaf Page。
5. 空表。
6. Root 本身为 Leaf。
7. 两层 Interior。
8. Child Page Number 为 0。
9. Child Page 越界。
10. Page 循环引用。
11. 同一个 Page 被重复引用。
12. 过深树返回损坏错误，而不是栈溢出。

## 集成测试

### 多页表

使用 Page Size 512，插入足够多的行。

验证：

```bash
rdb rows_multi_page_512.db .dbinfo
```

正常。

### 多页 Schema

创建大量表，使 `sqlite_schema` 产生 Interior Page。

验证：

```bash
rdb schema_multi_page_512.db .tables
```

所有表都出现，不重复、不遗漏。

## 禁止

- 不实现 Index B-Tree。
- 不一次读取整个数据库。
- 不通过递归无限调用处理损坏树。
- 不遗漏 Right-most Child。

## 成功标准

Cursor 对真实多页 Table B-Tree 返回完整且按 Rowid 递增的行。

## 建议提交

```text
stage(09): traverse multi-page table B-trees with cursor
```

---

# 21. Step 10：SQL Lexer

## 目标

将 SQL 字符串转换为 Token。

## Token

至少需要：

```text
SELECT
FROM
WHERE
COUNT
NULL
Identifier
QuotedIdentifier
Integer
String
Comma
Star
LeftParen
RightParen
Equal
Minus
Semicolon
EOF
```

关键字大小写不敏感。

Identifier 保留原始文本。

每个 Token 需要记录 Byte Offset，供错误信息使用。

## 单元测试

1. 基础 SELECT。
2. 大小写混合关键字。
3. 多列和逗号。
4. `COUNT(*)`。
5. WHERE。
6. 正整数。
7. 负整数。
8. 普通字符串。
9. 字符串包含空格。
10. 字符串中的 `''`。
11. 双引号标识符。
12. 多余空白。
13. Tab 和换行。
14. 可选分号。
15. 字符串未闭合。
16. 双引号标识符未闭合。
17. 非法字符。
18. Token Byte Offset 正确。
19. 非 ASCII 文本字符串。
20. EOF。

## 集成测试

暂不执行 SQL。

可以为内部测试增加 Lexer Debug 输出，但不能加入正式 CLI。

## 禁止

- 不使用完整 SQL Parser 库。
- 不解析 AST。
- 不接受未知字符后继续执行。

## 成功标准

所有支持 SQL 都能稳定产生 Token Stream。

## 建议提交

```text
stage(10): tokenize supported SQL subset
```

---

# 22. Step 11：SELECT Parser

## 目标

将 Token Stream 转换为 AST。

## 建议 AST

```rust
pub enum Statement {
    Select(SelectStatement),
}

pub struct SelectStatement {
    pub projection: Projection,
    pub table: Identifier,
    pub filter: Option<Predicate>,
}

pub enum Projection {
    CountAll,
    All,
    Columns(Vec<Identifier>),
}

pub struct Predicate {
    pub column: Identifier,
    pub value: Literal,
}

pub enum Literal {
    Null,
    Integer(i64),
    Text(String),
}
```

## 单元测试：合法 SQL

1. `SELECT COUNT(*) FROM users`
2. `SELECT * FROM users`
3. `SELECT id FROM users`
4. `SELECT id, name FROM users`
5. `SELECT name, id FROM users`
6. 带分号。
7. 不带分号。
8. 大小写混合。
9. WHERE Integer。
10. WHERE Negative Integer。
11. WHERE Text。
12. WHERE NULL。
13. 双引号表名。
14. 双引号列名。

## 单元测试：非法 SQL

1. 空 SQL。
2. 缺少 Projection。
3. 缺少 FROM。
4. 缺少表名。
5. 逗号结尾。
6. 连续逗号。
7. `COUNT(id)`。
8. `COUNT()`。
9. `COUNT(*)` 后还有列。
10. WHERE 缺少列。
11. WHERE 缺少 `=`。
12. WHERE 缺少 Literal。
13. 多余 Token。
14. 两条 Statement。
15. 未支持的操作符。
16. 未支持的 `AND`。
17. 未支持的 `ORDER BY`。

## 错误要求

错误需要包含：

- Byte Offset
- Expected Token
- Actual Token 或 EOF

## 集成测试

暂不执行查询，但可以测试：

```text
parse("SELECT ...") 返回正确 AST
```

## 禁止

- 不读取数据库。
- 不查 Catalog。
- 不执行查询。
- 不做错误恢复。

## 成功标准

支持子集的 SQL 能产生稳定 AST，非法 SQL 不 Panic。

## 建议提交

```text
stage(11): parse SELECT statements into AST
```

---

# 23. Step 12：CREATE TABLE 元数据解析

## 目标

从 `sqlite_schema.sql` 中提取列定义。

这不是执行 `CREATE TABLE`，只是读取 Schema 元数据。

## 目标输入

```sql
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    name TEXT,
    age INTEGER,
    country TEXT
)
```

## 建议结构

```rust
pub struct TableSchema {
    pub name: String,
    pub root_page: u32,
    pub columns: Vec<ColumnSchema>,
    pub integer_primary_key_index: Option<usize>,
    pub create_sql: String,
}

pub struct ColumnSchema {
    pub name: String,
    pub declared_type: Option<String>,
}
```

## 分割列定义

禁止直接：

```rust
sql.split(',')
```

必须追踪：

- 括号深度
- 单引号字符串
- 双引号标识符

只在最外层逗号处分割。

例如：

```sql
CREATE TABLE t (
    id INTEGER,
    name TEXT DEFAULT 'a,b',
    score INTEGER CHECK(score IN (1, 2, 3))
)
```

必须分成三列，而不是更多。

## 表级约束

以下 Segment 不是列：

```text
PRIMARY KEY
UNIQUE
CHECK
FOREIGN KEY
CONSTRAINT
```

MVP 可以忽略表级约束，但不能把它们识别成列。

## INTEGER PRIMARY KEY

仅支持明确的列级：

```sql
id INTEGER PRIMARY KEY
```

将其标记为 Rowid Alias。

暂不支持：

```sql
PRIMARY KEY(id)
id INTEGER PRIMARY KEY DESC
复合主键
```

遇到 `WITHOUT ROWID` 返回明确不支持错误。

## 单元测试

1. 单列。
2. 多列。
3. 大小写混合。
4. 多行 SQL。
5. 默认字符串中有逗号。
6. CHECK 括号中有逗号。
7. 双引号列名。
8. 无类型列。
9. `INTEGER PRIMARY KEY`。
10. 普通 `INT PRIMARY KEY` 不视为 Rowid Alias。
11. 表级 PRIMARY KEY 不视为列。
12. UNIQUE 约束。
13. FOREIGN KEY。
14. `WITHOUT ROWID`。
15. 缺少右括号。
16. 空列定义。
17. 重复列名。
18. 非法 CREATE TABLE 文本。

## 集成测试

从真实 Fixture 的 `sqlite_schema.sql` 构造 `TableSchema`。

验证：

- 列顺序正确
- Root Page 正确
- Integer Primary Key Index 正确
- 表名大小写不敏感查找

## 禁止

- 不实现完整 SQLite DDL Grammar。
- 不执行 CREATE TABLE。
- 不支持 `WITHOUT ROWID`。
- 不静默接受无法正确理解的结构。

## 成功标准

Executor 可以通过 TableSchema 将列名映射到 Record 中的列索引。

## 建议提交

```text
stage(12): derive table columns from CREATE TABLE SQL
```

---

# 24. Step 13：执行 `SELECT COUNT(*)`

## 目标

实现第一条 SQL 查询。

## 执行流程

```text
Parse SQL
 ↓
Catalog 查找表
 ↓
创建 TableCursor
 ↓
Rewind
 ↓
逐行 Next
 ↓
统计行数
 ↓
返回单行结果
```

## 建议查询结果

```rust
pub struct QueryResult {
    pub rows: Vec<Vec<Value>>,
}
```

COUNT 结果：

```rust
[[Value::Integer(count)]]
```

CLI 再负责格式化。

## 单元测试

1. AST 必须为 `CountAll`。
2. 空表返回 0。
3. 单行表。
4. 多行表。
5. 多页表。
6. 表名大小写不敏感。
7. 表不存在。
8. `COUNT(id)` 明确不支持。
9. Count 不需要解码所有列值。
10. Count 不把 Interior Cell 算成数据行。

## 集成测试

```bash
rdb sample.db "SELECT COUNT(*) FROM users"
```

输出：

```text
4
```

还要测试：

```sql
select count(*) from USERS;
```

## 禁止

- 不实现 Projection。
- 不实现 WHERE。
- 不实现索引 Count。
- 不读取整个数据库到内存。

## 成功标准

空表、单页表和多页表 Count 都正确。

## 建议提交

```text
stage(13): execute SELECT COUNT star
```

---

# 25. Step 14：Projection

## 目标

支持：

```sql
SELECT name FROM users;
SELECT id, name FROM users;
SELECT name, id FROM users;
SELECT * FROM users;
```

## 执行规则

- 列顺序以 SQL Projection 为准。
- `*` 使用表定义顺序。
- WHERE 尚未执行。
- 列查找大小写不敏感。
- 输出中不带列名。

## INTEGER PRIMARY KEY

对于：

```sql
id INTEGER PRIMARY KEY
```

Record 对应位置可能为 `NULL`。

查询该列时必须使用 B-Tree Cell 中的 Rowid：

```text
如果查询列为 Integer Primary Key Alias：
    输出 row.rowid
否则：
    输出 record.values[column_index]
```

## 单元测试

1. 单列。
2. 多列。
3. Projection 顺序变化。
4. `*`。
5. 不存在的列。
6. 列名大小写不敏感。
7. Integer Primary Key Alias。
8. 非 Primary Key 的 NULL。
9. TEXT。
10. INTEGER。
11. BLOB 格式化。
12. Projection 中重复列。
13. 零行结果。
14. 多页表。

## 集成测试

```bash
rdb sample.db "SELECT id, name FROM users"
```

输出：

```text
1|Alice
2|Bob
```

```bash
rdb sample.db "SELECT name, id FROM users"
```

输出：

```text
Alice|1
Bob|2
```

## 禁止

- 不实现 WHERE。
- 不实现表达式 Projection。
- 不支持 `table.column`。
- 不去重重复列。

## 成功标准

单列、多列、`*` 和 Rowid Alias 正确。

## 建议提交

```text
stage(14): execute table projections
```

---

# 26. Step 15：WHERE 等值过滤

## 目标

完成只读 SQLite MVP。

支持：

```sql
SELECT id, name
FROM users
WHERE country = 'SG';
```

## 执行顺序

```text
扫描行
 ↓
读取 Filter Column
 ↓
执行 Equal 比较
 ↓
匹配后执行 Projection
 ↓
输出
```

WHERE 中的列不要求出现在 Projection 中。

## 比较规则

- Integer 与 Integer：数值比较
- Text 与 Text：字节内容比较
- Blob 与 Blob：字节比较
- Real 与 Real：数值比较
- 不同类型：不相等
- 任意一侧为 NULL：不匹配
- 不做 Type Affinity 转换

## 单元测试

1. Integer 匹配。
2. Integer 不匹配。
3. 负 Integer。
4. Text 匹配。
5. Text 区分大小写。
6. Text 包含空格。
7. 字符串包含单引号。
8. NULL 不匹配。
9. WHERE 列不在 Projection。
10. WHERE 使用 Integer Primary Key。
11. Filter 列不存在。
12. Projection 列不存在。
13. 空结果。
14. 单结果。
15. 多结果。
16. 多页表。
17. 关键字大小写混合。
18. 带分号和不带分号。
19. 未支持的操作符。
20. 未支持的 AND。

## 集成测试

```bash
rdb sample.db \
  "SELECT id, name FROM users WHERE country = 'SG'"
```

验证完整 stdout。

还要验证错误：

```bash
rdb sample.db \
  "SELECT id FROM users WHERE missing = 1"
```

输出：

```text
error: column not found: missing
```

## MVP-A 完成验收

以下命令全部通过：

```bash
rdb sample.db .dbinfo
rdb sample.db .tables
rdb sample.db "SELECT COUNT(*) FROM users"
rdb sample.db "SELECT id FROM users"
rdb sample.db "SELECT id, name FROM users"
rdb sample.db "SELECT * FROM users"
rdb sample.db "SELECT id, name FROM users WHERE country = 'SG'"
```

同时支持：

- 多 Page Size
- 多页 Table
- 多页 `sqlite_schema`
- Rowid Alias
- NULL、Integer、Text 基础值

## 当前允许限制

- 大 Payload 可能返回 Overflow 不支持。
- 不使用索引。
- 不支持 UTF-16。
- 不支持 WITHOUT ROWID。

## 建议提交

```text
stage(15): execute equality filters
```

建议创建 Tag：

```bash
git tag mvp-readonly
```

---

# 27. Step 16：Overflow Page

## 目标

支持超过本地 Payload 容量的 TEXT 和 BLOB。

## Overflow Page 格式

每个 Overflow Page：

```text
前 4 字节：Next Overflow Page Number
剩余 U - 4 字节：Payload
```

其中：

```text
U = usable page size
```

Page Number 为 0 表示链结束。

## 执行规则

1. 从 Table Leaf Cell 读取 Local Payload。
2. 读取第一个 Overflow Page。
3. 每页追加最多 `U - 4` 字节。
4. 直到 Payload Size 满足。
5. 最后一页必须恰好或足够提供剩余字节。
6. 多余链、提前结束、循环均视为数据库损坏。

## 单元测试

1. 一个 Overflow Page。
2. 多个 Overflow Page。
3. 最后一页部分使用。
4. Next Page 为 0。
5. 链提前结束。
6. Page Number 越界。
7. Overflow Chain 循环。
8. 重复 Page。
9. 收集字节超过 Payload Size。
10. 收集字节不足。
11. Reserved Bytes。
12. 大 TEXT。
13. 大 BLOB。

## 集成测试

使用 Page Size 512，插入几千字节 Text。

```bash
rdb overflow_512.db \
  "SELECT body FROM documents WHERE id = 1"
```

输出必须与原文一致。

## 禁止

- 不把 Overflow Page 当作 B-Tree Page。
- 不忽略循环检测。
- 不读取超过 Payload Size 的内容。

## 成功标准

大 TEXT/BLOB 可以完整解码，损坏 Overflow Chain 不 Panic。

## 建议提交

```text
stage(16): follow SQLite overflow payload chains
```

---

# 28. Step 17：加固与差分测试

## 目标

证明 Reader 不是只对固定 Fixture 有效。

## Fixture 矩阵

至少覆盖：

```text
Page Size: 512 / 1024 / 4096
表数量: 0 / 1 / 多个 / 大量
行数量: 0 / 1 / 多页
Rowid: 正数 / 负数 / 非连续
值: NULL / INTEGER / TEXT / REAL / BLOB
Payload: 本地 / Overflow
Schema: 单页 / 多页
数据库: 有索引 / 有 AUTOINCREMENT
```

## 差分测试

测试侧允许 `rusqlite`。

随机生成：

- 表名
- 列名
- 行数
- Rowid
- Text
- WHERE 值
- 关键字大小写

比较：

```sql
SELECT COUNT(*) FROM t;
SELECT col FROM t;
SELECT id, col FROM t;
SELECT id, col FROM t WHERE filter = literal;
```

## Property Tests

至少对以下函数做随机测试：

- Varint Decoder
- Lexer
- Record Decoder 边界
- Page Pointer 边界
- SQL Parser 不 Panic

## 损坏数据库测试

随机截断或修改：

- Header
- Page Type
- Cell Pointer
- Payload Size
- Varint
- Record Header
- Child Page Number
- Overflow Page Number

要求：

- 返回结构化错误
- 不 Panic
- 不无限循环
- 不栈溢出
- 不读取文件外内容

## 架构审计

确认：

- `src/` 中没有 `rusqlite`
- Pager 不依赖 SQL
- SQL 不依赖 Pager
- Cursor 不永久借用 Pager
- CLI 只负责输入输出
- `COUNT(*)` 不把所有行保存在内存
- B-Tree Traversal 有循环保护

## 成功标准

```bash
cargo test --features oracle-tests
```

通过。

至少完成一组固定 Seed 的随机差分测试，失败时打印 Seed，方便复现。

## 建议提交

```text
stage(17): add differential and corruption testing
```

建议创建 Tag：

```bash
git tag readonly-hardened
```

---

# 29. Step 18：Mini VM 基础

## 目标

建立一个与存储无关的同步字节码虚拟机。

此时先手写 Program，不从 SQL 编译。

## 数据结构

```rust
pub struct Program {
    pub instructions: Vec<Instruction>,
}

pub struct Machine {
    pub pc: usize,
    pub registers: Vec<Value>,
    // halted
}

pub enum StepResult {
    Continue,
    Row(Vec<Value>),
    Halt,
}
```

## 第一批 Opcode

```text
Init
Goto
Integer
String
Null
Copy
ResultRow
Halt
```

寄存器统一使用 0-Based 或 1-Based，但整个项目只能选一种。

建议使用 0-Based，降低 Rust Index 转换复杂度。

## 语义示例

手写程序：

```text
Integer 42 -> r0
String "hello" -> r1
ResultRow r0 count=2
Halt
```

输出：

```text
42|hello
```

## 单元测试

1. Integer 写寄存器。
2. String 写寄存器。
3. Null 写寄存器。
4. Copy。
5. Goto。
6. Init。
7. ResultRow 复制值，而不是引用内部寄存器。
8. ResultRow 越界。
9. Register 越界。
10. PC 越界。
11. Halt。
12. Halt 后继续 Step。
13. 空 Program。
14. 无限 Goto 的执行步数保护，仅测试或 Debug 模式。
15. 多个 ResultRow。

## 集成测试

可提供内部开发命令，但不能污染最终 CLI。

正式验收通过 Rust API 执行手写 Program。

## 禁止

- 不访问数据库。
- 不实现 Cursor。
- 不编译 SQL。
- 不实现 async。
- 不复制 SQLite 全部 Opcode。

## 成功标准

VM 能逐条 Step，并产生 0～多行结果。

## 建议提交

```text
stage(18): implement register-based bytecode machine
```

---

# 30. Step 19：VM Cursor Opcode

## 目标

让 VM 通过现有 TableCursor 扫描数据库。

## 新 Opcode

```text
OpenRead
Rewind
Column
RowId
Next
Close
```

建议语义：

```text
OpenRead cursor_id root_page
Rewind cursor_id jump_if_empty
Column cursor_id column_index destination_register
RowId cursor_id destination_register
Next cursor_id jump_target
Close cursor_id
```

## Cursor 管理

Machine 保存：

```text
cursor_id -> VM Cursor
```

VM Cursor 包装 Step 09 的 `TableCursor`。

VM 不直接解析 Page。

## 手写程序示例

等价于：

```sql
SELECT id, name FROM users;
```

概念程序：

```text
0 OpenRead cursor=0 root=2
1 Rewind cursor=0 jump=6
2 RowId cursor=0 dest=r0
3 Column cursor=0 column=1 dest=r1
4 ResultRow start=r0 count=2
5 Next cursor=0 jump=2
6 Halt
```

## 单元测试

1. OpenRead 创建 Cursor。
2. 重复 Cursor ID。
3. Cursor 不存在。
4. Rewind 空表跳转。
5. Rewind 非空表。
6. Column。
7. RowId。
8. Integer Primary Key Alias 仍由 Compiler 或 Schema 层处理。
9. Next 在同一 Leaf。
10. Next 跨 Leaf。
11. Next 到 EOF。
12. Close。
13. Close 后使用 Cursor。
14. 多个 Cursor ID。
15. Root Page 非法。

## 集成测试

手写 Program 查询真实数据库：

- 空表
- 单页表
- 多页表
- 多列
- 多个 ResultRow

结果必须与 Direct Executor 相同。

## 禁止

- 不编译 SQL。
- 不把整个表预先加载到 VM。
- 不让 VM 依赖 CLI。
- 不在 Opcode 内重新实现 B-Tree。

## 成功标准

纯手写字节码能够扫描真实 SQLite Table。

## 建议提交

```text
stage(19): expose table cursors to the VM
```

---

# 31. Step 20：Projection Compiler

## 目标

将不带 WHERE 的 SELECT AST 编译为 Program。

支持：

```sql
SELECT id FROM users;
SELECT id, name FROM users;
SELECT * FROM users;
```

## Compiler 输入

```text
AST
Catalog
TableSchema
```

## Compiler 输出

```text
Program
```

Compiler 只生成 Opcode，不执行 Opcode。

## 编译流程

```text
OpenRead
Rewind
Column / RowId
ResultRow
Next
Halt
```

## 寄存器分配

寄存器分配必须确定性。

例如 Projection 有 N 列：

```text
r0 ... r(N-1)
```

用于 ResultRow。

不得因为 HashMap 遍历顺序产生不同 Program。

## 单元测试

1. 单列 Program。
2. 多列 Program。
3. Projection 顺序。
4. `*`。
5. Rowid Alias 生成 RowId Opcode。
6. 普通列生成 Column Opcode。
7. 空表 Jump Target。
8. 不存在的列。
9. 不存在的表。
10. Jump Target 全部有效。
11. Program 最终有 Halt。
12. Register 范围正确。
13. 编译结果确定性。

## 集成测试

对同一 SQL：

```text
Direct Executor Result
==
Compiler + VM Result
```

覆盖：

- 单页表
- 多页表
- 单列
- 多列
- `*`

## 禁止

- 不编译 WHERE。
- 不编译 COUNT。
- Compiler 不读取行数据。
- Compiler 不执行 VM。

## 成功标准

所有无 WHERE Projection 都可以通过 VM 执行。

## 建议提交

```text
stage(20): compile projections into VM bytecode
```

---

# 32. Step 21：WHERE 和 COUNT Compiler

## 目标

完成现有 SQL 子集的字节码编译。

## 新 Opcode

可以选择：

```text
NotEqual
AddImmediate
```

或者设计更通用的：

```text
Compare
JumpIfFalse
Add
```

第一版推荐保持最小：

```text
NotEqual left_register right_register jump_target
AddImmediate register value
```

还需要 Literal 装载：

```text
Integer
String
Null
```

## WHERE 编译概念

```sql
SELECT id, name
FROM users
WHERE country = 'SG';
```

概念：

```text
OpenRead
Rewind
Column country -> filter register
String "SG" -> literal register
NotEqual filter literal -> Next
RowId / Column projection
ResultRow
Next
Halt
```

Literal 应尽量放在循环外，避免每行重复创建。

## COUNT 编译概念

```sql
SELECT COUNT(*) FROM users;
```

概念：

```text
Integer 0 -> count register
OpenRead
Rewind
AddImmediate count 1
Next
ResultRow count
Halt
```

空表也必须输出：

```text
0
```

## 单元测试

1. Integer WHERE。
2. Text WHERE。
3. Negative Integer。
4. NULL WHERE。
5. Literal 初始化位于循环外。
6. 不匹配跳转到 Next。
7. 匹配执行 ResultRow。
8. Count 空表。
9. Count 多行。
10. Count 多页表。
11. Jump Target 正确。
12. Filter 列不在 Projection。
13. Filter 为 Rowid Alias。
14. 不存在的 Filter 列。
15. Program 确定性。

## 集成测试

所有 Step 13～15 SQL 同时通过：

```text
Direct Executor
==
Compiler + VM
==
预期结果
```

## 禁止

- 不做 Query Planner。
- 不使用索引。
- 不添加复杂表达式。
- 不增加 AND / OR。

## 成功标准

现有完整 SQL 子集都可以由 VM 执行。

## 建议提交

```text
stage(21): compile filters and count into bytecode
```

---

# 33. Step 22：切换到 VM 和 EXPLAIN

## 目标

正式让生产查询路径使用：

```text
Parser → Compiler → VM
```

Direct Executor 不再作为生产执行路径。

可以保留为：

```text
测试 Oracle
```

或移动到：

```text
tests/common
```

## EXPLAIN

增加：

```sql
EXPLAIN SELECT id, name FROM users;
```

建议输出列：

```text
addr|opcode|p1|p2|p3|p4
```

格式必须确定性。

不要求和 SQLite 官方 EXPLAIN 完全一致。

## EXPLAIN 测试

1. 地址从 0 开始连续。
2. Opcode 名称稳定。
3. Operand 顺序稳定。
4. Jump Target 正确。
5. 相同 SQL 多次输出一致。
6. 不执行查询，只展示 Program。
7. 非法 SQL 返回 Parser Error。
8. 表不存在返回 Catalog Error。
9. Projection 顺序反映在 Opcode 中。
10. WHERE Literal 不在循环中重复初始化。

## 回归测试

之前所有命令结果完全不变：

```bash
rdb sample.db .dbinfo
rdb sample.db .tables
rdb sample.db "SELECT COUNT(*) FROM users"
rdb sample.db "SELECT id, name FROM users"
rdb sample.db "SELECT id, name FROM users WHERE country = 'SG'"
```

## 架构验收

生产执行路径中：

- Direct Executor 不被调用。
- SQL Parser 不直接访问 Pager。
- Compiler 不读取 Table Row。
- VM 不解析 SQL 文本。
- Cursor 不负责 Projection。
- CLI 不理解 Opcode 语义。

## MVP-B 完成标准

项目已经具备 Turso / SQLite 风格的：

```text
SQL
AST
Bytecode Compiler
Register Machine
Program Counter
Cursor
ResultRow
Conditional Jump
Table Scan
```

## 建议提交

```text
stage(22): route query execution through mini VDBE
```

建议创建 Tag：

```bash
git tag mini-vdbe
```

---

# 34. Step 23：0.1.0 发布验收

## 功能验收

必须支持：

```text
.dbinfo
.tables
COUNT(*)
单列查询
多列查询
SELECT *
WHERE 等值
多页表
多页 Schema
Overflow Payload
EXPLAIN
VM 执行
```

## 工程验收

执行：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
cargo test --features oracle-tests
cargo tree
```

## 静态审计

确认 `src/`：

- 没有 `unsafe`
- 没有 `unwrap()`
- 没有 `expect()`
- 没有 `todo!()`
- 没有 `unimplemented!()`
- 没有 `rusqlite`
- 没有完整 SQL Parser
- 没有 Turso 源码复制
- 没有无界递归
- 没有未检查的文件 Offset 运算

## 文档验收

README 必须包含：

- 项目目标
- 架构图
- 支持的 SQL
- 不支持的功能
- 示例命令
- 如何生成 Fixture
- 如何运行测试
- 各阶段 Tag
- 与 SQLite/Turso 的关系
- 这是学习项目，不是生产数据库

`docs/ARCHITECTURE.md` 必须说明：

```text
Pager
B-Tree Page
Record
Catalog
Lexer
Parser
Compiler
VM
Cursor
```

`docs/LIMITATIONS.md` 必须明确：

- 只读
- 无事务
- 无 WAL
- 无索引执行
- 无 UTF-16
- 无 WITHOUT ROWID
- 无完整 Type Affinity
- 无完整 SQL 标准

## 发布

更新：

```toml
version = "0.1.0"
```

创建：

```bash
git tag v0.1.0
```

## 建议提交

```text
release: prepare rdb v0.1.0
```

---

# 35. 后续课程，不属于本 Handoff

完成 `v0.1.0` 后再单独设计。

推荐顺序：

```text
Course 2：Index B-Tree
    ↓
Index Schema
Index Record
Seek
简单 Query Planner
Indexed WHERE

Course 3：自定义可写数据库
    ↓
Page Allocator
Dirty Page
B+Tree Insert
Leaf Split
Interior Split
Freelist

Course 4：事务
    ↓
Rollback Journal
Atomic Commit
Crash Recovery
Fault Injection

Course 5：Turso 风格高级功能
    ↓
异步 I/O
可恢复 VM
WAL
MVCC
CDC
```

不要在当前课程中提前实现这些内容。

---

# 36. Codex 工作模式

Codex 每次任务必须指定一种模式。

## PREPARE 模式，默认推荐

用途：

> Codex 创建当前 Step 的测试、Fixture、接口和说明，但不实现核心算法。

Codex允许：

- 添加测试
- 添加 Fixture
- 添加最小接口
- 添加错误类型
- 添加必要 Stub
- 更新文档

Codex禁止：

- 填写核心算法
- 查看或复制现成实现
- 提前完成下一个 Step
- 为了让测试暂时通过而降低测试强度

PREPARE 完成后，新 Step 测试应当失败，并清晰指出缺失能力。

推荐流程：

```text
Codex PREPARE
    ↓
用户实现
    ↓
Codex VERIFY
    ↓
提交
    ↓
进入下一个 Step
```

## VERIFY 模式

用途：

> 用户完成代码后，让 Codex 检查当前 Step。

Codex应：

- 阅读 Diff
- 运行所有门禁
- 检查范围是否超出
- 检查 Panic 和越界
- 检查测试是否充分
- 指出问题
- 默认不修改核心代码

只有用户明确要求修复时才修改。

## IMPLEMENT 模式

用途：

> 让 Codex 完整实现当前 Step。

即使是 IMPLEMENT，也必须：

- 一次只实现一个 Step
- 先写测试
- 不实现未来功能
- 执行全部门禁
- 提交完整验收报告

---

# 37. `docs/PROGRESS.md` 格式

建议始终维护：

```markdown
# Progress

Current step: 00
Mode: PREPARE
Status: ready

## Completed

- None

## Current acceptance

- [ ] Stage-specific unit tests
- [ ] Stage-specific integration tests
- [ ] cargo fmt
- [ ] cargo clippy
- [ ] cargo test

## Known limitations

- SQLite file parsing is not implemented.

## Next step

Step 01: Safe byte cursor
```

完成 Step 后：

```markdown
Current step: 01
Status: completed

## Completed

- [x] Step 00: Project bootstrap
- [x] Step 01: Safe byte cursor
```

---

# 38. Codex 每次结束时的报告格式

Codex 必须使用：

```text
Step:
Mode:
Status:

Files changed:
- ...

Tests added:
- ...

Commands executed:
- ...
- ...

Results:
- cargo fmt:
- cargo clippy:
- cargo test:

Acceptance:
- [x] ...
- [ ] ...

Known limitations:
- ...

Scope check:
- No future step was implemented: yes/no
- No forbidden dependency was added: yes/no
- Production unwrap/expect/todo added: yes/no

Next step not started:
- Step XX
```

不得只回复：

```text
Done
```

---

# 39. 建议的 `AGENTS.md`

将下面内容保存为仓库根目录 `AGENTS.md`：

```markdown
# AGENTS.md

## Source of truth

Read `HANDOFF.md` before making changes.

The current step and mode are defined in `docs/PROGRESS.md`.

## Scope

Work on exactly one step at a time.

Do not implement functionality belonging to later steps.

Do not create speculative abstractions for future features.

## Modes

- PREPARE: create tests, fixtures, interfaces and documentation, but do not implement the core algorithm.
- VERIFY: review and test the user's implementation; do not modify core code unless explicitly requested.
- IMPLEMENT: implement exactly the current step, tests first.

## Required gates

Before reporting completion, run:

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-targets`

Run Oracle tests when available.

## Production restrictions

Code under `src/` must not use:

- rusqlite
- libsqlite3-sys
- a complete SQL parser
- a SQLite file parsing library
- Turso/libSQL implementation code
- unsafe
- async
- unwrap
- expect
- todo
- unimplemented

## Architecture

- Pager does not know SQL.
- SQL modules do not read files.
- CLI does not parse pages.
- Compiler does not execute queries.
- VM does not parse SQL.
- Cursor is the boundary between VM and B-Tree.
- Shared SQL/storage values belong in `value.rs`.

## Testing

Tests are cumulative.

Never weaken or remove a previous test just to make a new implementation pass.

Malformed input must return a structured error and must not panic.

## Reporting

Use the completion report format defined in `HANDOFF.md`.

Always state whether future-step functionality was introduced.
```

---

# 40. 第一次交给 Codex 的提示词

默认推荐先让 Codex 建立 Step 00，而不是一次实现整个项目。

```text
你正在接手一个 Rust 数据库学习项目。

仓库根目录包含 HANDOFF.md，它是项目的唯一需求来源。请先完整阅读 HANDOFF.md。

当前任务：

MODE=PREPARE
CURRENT_STEP=00

请严格执行 Step 00：项目契约和 CLI 骨架。

要求：

1. 只处理 Step 00，不要开始 SQLite Header、Pager、Varint、B-Tree 或 SQL Parser。
2. 创建最小 Rust Binary + Library 工程。
3. 创建 Step 00 要求的单元测试和 CLI 集成测试。
4. 创建 docs/PROGRESS.md 和 docs/LIMITATIONS.md。
5. 创建或更新 AGENTS.md。
6. 错误输出和退出码必须符合 HANDOFF.md。
7. 不使用 clap。
8. 不在生产代码中使用 unwrap、expect、todo、unimplemented。
9. 执行 cargo fmt、cargo clippy 和 cargo test。
10. 使用 HANDOFF.md 规定的报告格式返回结果。
11. 明确说明没有提前实现 Step 01。
```

---

# 41. 每一步交给 Codex 的通用提示词

## 让 Codex 准备测试

```text
请先阅读仓库根目录的 HANDOFF.md、AGENTS.md 和 docs/PROGRESS.md。

MODE=PREPARE
CURRENT_STEP=<STEP_NUMBER>

只准备 HANDOFF.md 中当前 Step 的内容：

- 单元测试
- 集成测试
- Fixture
- 必要的最小接口
- 文档更新

不要实现核心算法。
不要开始下一 Step。
不要削弱之前的测试。

运行所有能够运行的已有测试，并解释新测试为什么失败。

最后使用 HANDOFF.md 规定的报告格式。
```

## 用户完成后让 Codex 验证

```text
请先阅读 HANDOFF.md、AGENTS.md 和 docs/PROGRESS.md。

MODE=VERIFY
CURRENT_STEP=<STEP_NUMBER>

我已经完成当前 Step 的核心实现。

请：

1. 审查当前 Git Diff。
2. 对照当前 Step 的每条验收要求。
3. 运行 cargo fmt、cargo clippy、cargo test。
4. 检查越界、整数溢出、Panic、错误类型和借用设计。
5. 检查是否提前实现未来 Step。
6. 检查是否引入被禁止依赖。
7. 不要默认修改核心实现。
8. 如果有问题，给出具体文件、位置、复现方式和建议。
9. 使用 HANDOFF.md 规定的报告格式。
```

## 让 Codex 完整实现当前 Step

```text
请先阅读 HANDOFF.md、AGENTS.md 和 docs/PROGRESS.md。

MODE=IMPLEMENT
CURRENT_STEP=<STEP_NUMBER>

严格实现当前 Step：

1. 先补充测试。
2. 再实现最小代码使测试通过。
3. 不实现任何未来 Step。
4. 不引入禁止依赖。
5. 不使用 unsafe、async、unwrap、expect、todo 或 unimplemented。
6. 运行所有质量门禁。
7. 更新 docs/PROGRESS.md 和 docs/LIMITATIONS.md。
8. 使用 HANDOFF.md 规定的报告格式。
```

---

# 42. 推荐的实际学习节奏

每个 Step 使用两个提交：

```text
test(stage-XX): add acceptance tests
feat(stage-XX): implement current capability
```

较大的 Step 可以使用：

```text
test(stage-09): add multi-page cursor cases
feat(stage-09): parse interior table pages
feat(stage-09): implement cursor traversal stack
refactor(stage-09): use cursor for catalog scan
```

但在所有中间提交中：

- 已完成 Step 的测试必须通过
- 当前 Step 可以暂时处于 Red 状态
- 不允许把未完成代码合并到主分支

推荐分支：

```text
step/00-bootstrap
step/01-byte-cursor
step/02-header
...
```

完成后合并并打阶段 Tag。

---

# 43. 最重要的范围控制原则

Codex 和实现者都必须遵守：

> 当前 Step 没有要求的能力，即使看起来顺手，也不要实现。

例如：

- Step 02 不实现 Pager。
- Step 05 不解析 Cell。
- Step 08 不解析列定义。
- Step 13 不实现 Projection。
- Step 14 不实现 WHERE。
- Step 18 不连接数据库。
- Step 20 不编译 WHERE。
- Step 22 不实现索引。

这个限制不是为了降低代码质量，而是为了：

- 每一步都能独立理解
- Bug 容易定位
- 测试能够精确说明能力
- 避免一次进入过多数据库概念
- 保持 CodeCrafters 式学习体验
- 确保最终架构是逐步演进出来的，而不是一次堆砌出来的
