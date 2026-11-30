# zvvnmod-utn57

[English](README.md)

独立的 ZVVNMOD ↔ UTN #57 Rust 库。

当前第一步包含：

- 根据用户名称表进行可重复的代码生成；
- 生成 ZVVNMOD code 的语义化 Rust 常量；
- 生成 `merged ZVVNMOD code → component ZVVNMOD code sequence` 分解 Map；
- 从输入 stream 删除旧 FVS1/FVS2/FVS3/MVS/FVS4；
- 生成 30 条用户确认的 `Ir_fina` 替换规则；
- 生成包含97个 positioned UTN #57 written units与146条非空 reviewed rows（99条main + 47条particle）的 typed relation；
- 对一个 ZVVNMOD shape run 执行 longest-match replacement，得到 positioned UTN #57 written units；
- 编排完整文本：只转换正式 ZVVNMOD shape codes，把 Nirugu/MVS 作为结构输入处理，翻译分写后缀边界，输入 ZWJ 与其余字符全部原样保留；
- 通过纯 Rust 的 [`mongol-norm`](https://crates.io/crates/mongol-norm) crate 把 positioned UTN #57 written units 规范化为 canonical Unicode，直接链接进库中。
- 反向：把蒙古文文本 shape 成 positioned UTN #57 written units 再拼成 ZVVNMOD，并做联合字形合并。

数据流为：

```text
包含 ZVVNMOD shape 的完整文本
→ 分类正式 ZVVNMOD runs 与 passthrough spans
→ 每个 ZVVNMOD run 直接转成 `Utn57PositionedWrittenUnit`
→ mongol-norm 在进程内分别规范化每个 run
→ 按原边界交错补回 passthrough spans
```

passthrough 文本不进入 normalizer；本库保存其原 code point 与 source boundary，并在
normalization 后补回。全程在进程内完成：没有子进程、没有解释器，运行时不访问文件系统和网络，
因此 Rust 能跑的地方本库都能跑，包括 `wasm32-unknown-unknown`。反向转换见下文；
未 reviewed 的结构推断仍不在当前范围内。

## 目录

```text
.
├── Cargo.toml
├── LICENSE
├── README.md
├── README.zh-CN.md
├── data/
│   ├── ir-fina-replacements.csv
│   ├── utn57-written-units.csv
│   ├── utn57-zvvnmod-map.csv
│   ├── zvvnmod-unicode-names.csv
│   └── zvvnmod-utn57-map.csv
├── scripts/
│   ├── check_website_contract.py
│   ├── derive_utn57_zvvnmod_map.py
│   ├── generate_ir_fina.py
│   ├── generate_utn57_mapping.py
│   ├── generate_zvvnmod.py
│   ├── generate_zvvnmod_codes.py
│   ├── generate_code_decomposition_map.py
│   └── strict_csv.py
├── src/
│   ├── lib.rs
│   ├── normalize.rs
│   ├── reverse.rs
│   ├── conversion.rs
│   ├── preprocess.rs
│   ├── text.rs
│   └── generated/
│       ├── code_decomposition_map.rs
│       ├── ir_fina.rs
│       ├── utn57_mapping.rs
│       └── zvvnmod_codes.rs
└── tests/
    ├── generated.rs
    └── test_generator.py
```

## 命名规则

CSV 名称由 `written-unit + position` 对组成。

```text
i    → INIT
m    → MEDI
f    → FINA
isol → ISOL
```

单 shape 示例：

```text
A i    → A_INIT
A m    → A_MEDI
Ir f   → IR_FINA
```

multi-part ZVVNMOD code 会合并 unit 名。

```text
B i I f → B_I_ISOL
B i I m → B_I_INIT
B m I m → B_I_MEDI
B m I f → B_I_FINA
```

多 shape 的整体位置规则：

1. `i ... f` → `ISOL`；
2. `i ... m` → `INIT`；
3. `m ... m` → `MEDI`；
4. `m ... f` → `FINA`；
5. `f ... f` → `FINA`。

`ZvvnmodCode` 是唯一生成的 Rust identity；不再定义独立的 `ZvvnmodShape` 对象。`B_I_INIT` 这样的 multi-part code 本身已经表示它的字形。

生成的分解 Map 以 merged ZVVNMOD code 为 key，以 component code sequence 为 value：

```text
B_I_INIT   → [B_INIT, I_MEDI]
B_I_MEDI   → [B_MEDI, I_MEDI]
G_O_I_INIT → [G_INIT, O_MEDI, I_MEDI]
```

该 Map 在转换到 UTN #57 written units 之前展开 merged ZVVNMOD code；component-oriented 输出更接近 UTN #57 表示。`Ir_fina` helper replacement 必须先执行，因为它会消耗 helper 并修改前一个 merged code。CSV 缺少必要 component code 时，不补造 decomposition。

正式 inventory 只包含来自字体的显式 ZVVNMOD shapes。旧 FVS1/FVS2/FVS3/MVS/FVS4
值不是 ZVVNMOD codes，因此不生成对应 Rust 常量。`discard_legacy_controls()`
在 `Ir_fina` replacement 前从输入 stream 删除 U+E140 至 U+E144；后续 mapping
阶段再根据 ZVVNMOD written-unit patterns 重建所需的 UTN #57 MVS units。

## 删除旧 controls

旧 control 值在转换第一阶段被删除：

```text
[A_INIT, U+E140, A_MEDI, U+E144]
→ [A_INIT, A_MEDI]
```

该操作保留其他所有 codes 及其顺序，并且必须在 `replace_ir_fina()` 前执行。

## `Ir_fina` 替换

`Ir_fina` 是 ZVVNMOD helper，没有可独立输出的 UTN written unit。它表示必须把前一个 ZVVNMOD form 替换为特定 final form。因此该替换必须发生在 code decomposition 以及后续 written-form 或 UTN 转换之前：`IR_FINA` 会与前一个 code 一起被消费，而不会作为独立 unit 输出。

示例：

```text
O_MEDI + IR_FINA   → UE_FINA
T_MEDI + IR_FINA   → T_FINA
B_I_INIT + IR_FINA → B_I_ISOL
B_O_MEDI + IR_FINA → B_UE_FINA
```

30 条权威规则保存在 `data/ir-fina-replacements.csv`，使用 `O_MEDI`、`IR_FINA`、`UE_FINA` 这类可读的生成名称。生成器根据 `data/zvvnmod-unicode-names.csv` 派生的 model 解析并验证每个名称；替换表不使用原始十六进制 code reference。

`replace_ir_fina()` 从左到右扫描完整 code stream。支持的 `preceding + IR_FINA` helper sequence 会替换为特定 final-form code；无法匹配的 `IR_FINA` 返回 `IrFinaReplacementError`，不会静默保留或删除。

## Reviewed mapping replacement

直接消费合并网站合同 `Satsrag/satsrag.github.io@0d8e512ccdcf7f440ec33a37949ef16e0ce8ffb4` 中的CSV：

- `data/utn57-written-units.csv` 与网站同名 catalogue 逐字节相同，定义97个 positioned UTN #57 written units，其中包括control `MVS`（`U+180E`）；锁定SHA-256为`2b924e3baeaab7582793585b5911a672037b05b5b65daa2771521839c3e088f6`。
- `data/zvvnmod-utn57-map.csv` 与网站下载artifact逐字节相同。文件先包含canonical metadata comment，随后是`id,sources,targets,note` CSV header与146条双边非空reviewed sequence relations：99条main mappings和全部47条particle mappings。锁定SHA-256为`6b98bc871f61b65e3b8064134b6ae8922d9947232c675efbc8263d5d01d8bcfa`；独立锁定的reviewed baseline为`sha256:ba68de4e892c945abd92e11892343835902d84e720dcedf226a7b8f89b421096`。

生成器验证canonical metadata、exact CSV schemas、row widths、quote transitions、单空格ordered sequences、稳定row ID语法与reviewed ambiguity set。`python3 scripts/check_website_contract.py --website-root ../satsrag-site-mapping-editor`读取网站已合并的Git blobs，证明byte identity，并把原样复制的bytes交给实际generator。

relation中的 ZVVNMOD source identifiers通过 `data/zvvnmod-unicode-names.csv` 解析；mapping CSV不再重复保存 source或target catalogues。

`convert_zvvnmod_run()` 依次执行：

1. 删除旧 U+E140–U+E144；
2. 执行 `Ir_fina` replacement；
3. 分解普通 merged codes，同时保留 reviewed chachlag forms；
4. 执行longest-match并保留全部equal-longest candidates；
5. 通过位置resolver和已注册的语义resolver选择candidate。

对于equal-longest位置candidates，target整体位置与source sequence理论位置一致的唯一
candidate是fallback。若normalized run中的实际matched span位置存在另一唯一candidate，
则覆盖fallback；若不存在，则继续使用fallback。Target sequence的整体位置由第一个
position-bearing unit的左边界和最后一个position-bearing unit的右边界共同决定；`MVS`、
Nirugu等control不承担边界。K/K2仍是独立的调用方语义选择。任何其他无法唯一选择的
family都返回typed `Utn57ConversionError::UnresolvedAmbiguity`，其中包含排序后的稳定
candidate row IDs；CSV顺序不会决定语义结果。

reviewed relation同时包含`AA_FINA → Aa:isol`和`AA_FINA → Aa:fina`。因此独占整个run的
`AA_FINA`选择`Aa:isol`，位于实际word尾部的matched span直接选择`Aa:fina`（不再吞并前置
`A_MEDI`，因此 `B_A_INIT AA_FINA` 分解为 `[B:init, A:medi, Aa:fina]` 后由 `mongol-norm`
0.5.0 在规范化内部按 C2 收缩，而非圆弧 `N_INIT A_MEDI AA_FINA` 会完整保留中间齿）。
十条reviewed chachlag relations仍通过longest match优先，输出各自的final/isolated onset
及紧随其后的`Aa:isol`（其前置chachlag `MVS` 由 `mongol-norm` 0.5.0 在规范化阶段自动补出）；
不推断额外的chachlag relation。ZVVNMOD的K/K2共用shape：
默认输出K；调用方拥有nominal/context信息时，可通过`Utn57ConversionOptions`显式选择K2。

Nirugu 输出为 `Utn57WrittenUnit::Nirugu` + `Utn57Position::Control`，不会虚构 positional Nirugu。

## 生成

分别生成 code 定义、decomposition Map 和 replacement：

```bash
python3 scripts/generate_zvvnmod_codes.py
python3 scripts/generate_code_decomposition_map.py
python3 scripts/generate_ir_fina.py
python3 scripts/generate_utn57_mapping.py
```

也可以一次生成全部输出：

```bash
python3 scripts/generate_zvvnmod.py
```

## Rust API

```rust
use zvvnmod_utn57::{
    convert_zvvnmod_run, convert_zvvnmod_run_with_options, Utn57ConversionOptions,
    Utn57KVariant, Utn57Position, Utn57WrittenUnit, Utn57PositionedWrittenUnit, B_I_INIT, K_INIT,
};

assert_eq!(
    convert_zvvnmod_run(&[B_I_INIT]).unwrap(),
    vec![
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::B, Utn57Position::Init),
        Utn57PositionedWrittenUnit::new(Utn57WrittenUnit::I, Utn57Position::Medi),
    ],
);

let options = Utn57ConversionOptions { k_variant: Utn57KVariant::K2 };
assert_eq!(convert_zvvnmod_run_with_options(&[K_INIT], options).unwrap()[0].written_unit, Utn57WrittenUnit::K2);
```

完整文本转换由 Rust 调用方和 CLI 共用同一个 API：

```rust
use zvvnmod_utn57::convert_zvvnmod_to_utn57;

let output = convert_zvvnmod_to_utn57(zvvnmod_text)?;
```

`convert_zvvnmod_to_utn57` 是稳定的公共边界。它通过下面说明的 `mongol-norm` crate 完成
normalization，不需要任何安装步骤。

完整文本分类器只转换140个正式 ZVVNMOD shape codes，其中包含 ZVVNMOD 自己的 Nirugu 编码。
标准 Unicode `U+180A` Nirugu、`U+180E` MVS、输入 `U+200D` ZWJ 和 `U+200C` ZWNJ
都没有 ZVVNMOD shaping 语义：本库原样保留它们，并以它们分隔相邻 shape runs。
`U+202F` 同样分隔相邻 runs，但它不是 passthrough：它是[分写后缀边界](#分写后缀边界)，
读回时还原为 UTN #57 `MVS`。
normalizer 在编码 positioned written units 时可能自行输出 ZWJ；
该后端输出同样原样保留，不会拿输入 ZWJ 去替换或去重。当某个连接符留在规范 written-unit 序列
（`Shaper::canonical_positioned_units`）中时，它属于后端补出的残缺边界连接符——输入 ZWJ 不会进入 run——标记该 run 以 ZVVNMOD 没有独立形式的连写字形开头或结尾，且在 `mongol-norm` 0.5.0 的规范控制策略（`mng-canonical/6`）下其连写与非连写字形不等价。反之，仅由 `mongol-norm` 0.5.0 的 C3/C4 独立链尾收缩产出的前导 `U+200D`（把首尾闭合的 `O_INIT AA_FINA` / `I_INIT AA_FINA` 编码为 `‍ᠪ᠋` `[zwj, b, fvs1]` / `‍ᠭ᠌` `[zwj, g, fvs2]`）不会出现在规范形状中，因此不触发 `InventedZwj` 告警。`convert_zvvnmod_to_utn57_with_warnings` 返回相同文本，并对每个需要残缺边界连接符的 run 附带一条 `Utn57ConversionWarning::InventedZwj`（指明该 run 的编码）；`zvvnmod-to-utn57` 二进制将其打印到 stderr。正式 shape inventory 之外
的所有字符——包括 Unicode 标点、数字、空白、普通混合文本、emoji 和非 ZVVNMOD PUA——
都按原 code point 和原顺序保留。MenkShape `U+E23F..=U+E242` 等 source-specific aliases
由上游 source converter 处理，本库不解释其语义。旧 ZVVNMOD `U+E140..=U+E144`
FVS1-FVS4/MVS 控制码明确排除。

## 反向转换：蒙古文文本 → ZVVNMOD

```rust
use zvvnmod_utn57::convert_utn57_to_zvvnmod;

let output = convert_utn57_to_zvvnmod(mongolian_text)?;
```

```bash
utn57-to-zvvnmod '<mongolian-text>'
```

数据流与正向对称：

```text
包含蒙古文单词的完整文本
→ 分离单词 runs 与 passthrough spans
→ 用 mongol-norm 的公开无重复 written-unit 流 shape 每个 run，并还原每个单位的连写位置
→ 按 reviewed longest match 把 positioned units 替换为 ZVVNMOD 码
→ 把组件序列合并成联合 ZVVNMOD 字形
→ 按原边界补回 passthrough spans
```

`data/utn57-zvvnmod-map.csv` 是 reviewed 关系表：每个 positioned written unit
一行，外加十条 `X:fina Aa:isol` / `I:isol Aa:isol` chachlag 二元组。
`scripts/derive_utn57_zvvnmod_map.py` 从正向表推导它，其 `baseline` 钉住正向表的
摘要，两张表不会各自漂移。

### 分写后缀边界

词干与其分写后缀之间的边界，UTN #57 写作 `MVS`，ZVVNMOD 写作 `U+202F`；
普通词间空格两边都写作 `U+0020`：

| | UTN #57 | ZVVNMOD |
|---|---|---|
| 分写后缀 | `MVS`（`U+180E`），输入亦接受 `U+202F` | `U+202F` |
| 词间空格 | `U+0020` | `U+0020` |

两个方向都翻译它。ᠲᠠᠯ᠎ᠠ ᠶᠢᠨ——`1832 1820 182F 180E 1820 202F 1836 1822 1828`
——转换为 `E042 E005 E03B E00D 202F E04D E006 E00C`，读回时 `MVS` 完好。两种空格
必须分开才能做到这一点：若都写成 `U+0020`，反向转换只能猜哪些空格分词、哪些分写后缀。

chachlag ᠠ/ᠡ 之前的边界不需要 `U+202F` 分隔符——在 `mongol-norm` 0.5.0 中，`Aa:isol`
自带隐式前置 `MVS`（显式传入前置 `MVS` 会以 `Error::RedundantChachlagMvs` 拒绝），shaping
阶段也会把紧邻孤立 `Aa` 前的 `Mvs` 吸收进 `Aa:isol`，上面的 `E03B E00D` 就命中十条
chachlag 二元组之一。因此 `Utn57PositionedWrittenUnit` 流中的 `MVS` 记录专门表示分写后缀边界。
`U+202F` 是边界而不是 shape，因此没有正式 inventory 编码；分类器把它报告为
`ZvvnmodTextCharacterKind::SuffixSeparator`。

0.1.1 及之前，该边界以原始 `U+180E` 进入 ZVVNMOD。那是 UTN #57 的控制码而不是
ZVVNMOD 的，下游各 spoke 都把它渲染成一个多余控制符
（[meco-rust#22](https://github.com/Satsrag/meco-rust/issues/22)）。ZVVNMOD 输入中的
`U+180E` 仍然原样穿过并落到同一个 `MVS`，所以旧版本写出的文本边界不丢。

同一处分写后缀边界只能跨越一次，`MVS` 在词干末字母与后缀首字母之间也只能出现一次。
因此连续两个及以上的 `U+202F` 仍只标记一个边界，正向转换只输出一个 `MVS`，并由
`convert_zvvnmod_to_utn57_with_warnings` 报告 `Utn57ConversionWarning::CollapsedSuffixSeparators`
（[meco-rust#40](https://github.com/Satsrag/meco-rust/issues/40)）。在 `mongol-norm` 0.5.0
（`mng-canonical/6`）下，UTN #57 输入中连续的 `MVS` 控制符在 shaping 阶段也会折叠为单个
`Mvs` 单位，因此正反两个方向都会将重复边界折叠为一个。

### 非连写断开（`ZWNJ`，`U+200C`）

在 `mongol-norm` 0.5.0（`mng-canonical/6`）中，`U+200C ZERO WIDTH NON-JOINER` 是蒙古文词内字符：
它断开连写链，同时对上下文规则（如元音和谐）保持透明；当断开不改变相邻字母字形时会作为冗余 ZWNJ
被移除，而 Z-Keep 规则会保留 `<bowed> + ZWNJ + Aa:fina` 中用于阻断合字长齿的 `ZWNJ`（如 `ᠪ‌ᠠ᠌`
`[b, zwnj, a, fvs2]`）。与 `ZWJ` 一样，`ZWNJ` 仅用于确定相邻单位的连写位置（`init` / `medi` /
`fina` / `isol`），不在 ZVVNMOD 字形码流中输出 `U+200C`；当从 ZVVNMOD 转回 UTN #57 时，`mongol-norm`
0.5.0 会在断开的子链及非连写 `Nirugu` 边界自动补上 `ZWNJ`（例如 `A_INIT B_FINA AA_FINA` 会规范化为
`ᠠ᠋ᠪ‌ᠠ᠌` `[a, fvs1, b, zwnj, a, fvs2]`），并仅在必须靠 `ZWNJ` 才能实现字形时保留 `U+200C`。
已知边界：在 `PositionedWrittenUnit` 接口层，`Aa:isol` 固定合成 `MVS` 且拒绝显式 `ZWNJ`，因此独立的
Z-Keep 断开（`ᠪ‌ᠠ᠌` `[b, zwnj, a, fvs2]` → `[B:init, Aa:isol]` → `B_INIT AA_FINA`）无法区分显式 `ZWNJ`
与 `MVS`，而未合并的 `B_INIT AA_FINA` 在正向按 `target:Aa:fina` 规范化为 `ᠪᠠ᠋` `[b, a, fvs1]`。

### 联合字形由运行时合并，不写进表

表里一律写组件形式，之后由 `recompose_zvvnmod_codes` 合并，所以
`B:medi A:medi Aa:fina` 得到 `B_A_MEDI AA_FINA` 而不是 `B_MEDI A_MEDI AA_FINA`。
这不是美观问题——下游转换器按联合码查表，拆开的写法会多出一个 MVS：

| ᠪᠠ 后缀的 ZVVNMOD 写法 | 经 meco-core → Delehi |
|---|---|
| `B_A_MEDI AA_FINA`（联合） | ᠪᠠ |
| `B_MEDI A_MEDI AA_FINA`（拆开） | ᠪᠠ᠎ᠠ |

把分解表的每个条目单独以及后接 `AA_FINA` 各测一遍，118 例中有 86 例两者结果不同。

### 没有字形的单位报错，不替换

140 个码的 ZVVNMOD 清单里有七个 positioned unit 没有字形：`Gx:init`、`Gx:medi`、
`Hx:fina`、`Ix:isol`、`N:fina`、`Sz:fina`、`Ux:isol`。其中 `Hx:fina` 和 `N:fina`
仍可通过 chachlag 行到达（最长匹配会先命中）；单独出现时返回
`Utn57ReverseError::Unrepresentable`，并带上出错记录的索引。用相近字形顶替会静默
改变文本，本库不这么做。

### 反向无法还原的部分

ZVVNMOD 编码的是字形，因此合并了 UTN #57 保留的区分：`K` 与 `K2` 共用一个字形；
`Dd:medi`、`Dd:fina`、`H:medi`、`Hx:medi`、`Cr`、`G:fina`、`B2` 与 `A:isol` 各自与一个两单位序列写法相同。
`mongol-norm` 0.5.0（`mng-canonical/6`）通过纯单趟展开（`E1–E9`）提供统一的公开无重复 written-unit 流：
`Dd:medi → O:medi A:medi`、`Dd:fina → O:medi A:fina`、`H:medi → A:medi A:medi`、
`Hx:medi → N:medi N:medi`、所有位置的 `Cr → O + O`、`G:fina → I + Aa`、`B2 → O + Aa`、
`<bowed> [Zwj*] Aa:fina → <bowed> [Zwj*] A + Aa`（涵盖 `B`、`P`、`F`、`G`、`Gx`、`K`、`K2` 七个圆弧单位）以及 `A:isol → A + Aa`，
随后执行控制符规范化；4 条链尾收缩（`C1–C4`，含独立 `O + Aa → ‍ᠪ᠋` `[zwj, b, fvs1]` 与 `I + Aa → ‍ᠭ᠌` `[zwj, g, fvs2]`）仅在规范化内部执行。
由于 `Aa:fina` 直接映射到 `AA_FINA`（`U+E00D`），反向转换对词内共享拼法保持不变（孤立 `‍ᠪ᠋` / `‍ᠭ᠌` 对应 `O_INIT AA_FINA` / `I_INIT AA_FINA`），并将 `<bowed> + A:medi` 合并回联合 ZVVNMOD 字形。

同理，`Unicode → ZVVNMOD → Unicode` 本就有损，不能用作正确性标准。这张表真正
该保证的是 `positioned units → ZVVNMOD → positioned units`，
`tests/reverse_round_trip.rs` 对每一行都做了检查。

## `mongol-norm` normalization 后端

Normalization 使用纯 Rust 的 [`mongol-norm`](https://crates.io/crates/mongol-norm) crate，
作为普通 Cargo dependency 链接。它自身零依赖，不需要 Python，也没有要安装的数据文件：

```toml
[dependencies]
zvvnmod-utn57 = "0.5"
```

```bash
cargo install zvvnmod-utn57
zvvnmod-to-utn57 '<zvvnmod-text>'
utn57-to-zvvnmod '<mongolian-text>'
```

`src/normalize.rs` 把每个 reviewed `Utn57PositionedWrittenUnit` 映射到后端的
`PositionedWrittenUnit`，然后调用：

```rust
Shaper::new(Locale::Mng).normalize_positioned_written_units(&records)
```

unit 和 position 的映射写成穷尽 `match`，而不是走 `contract_name` 查表：
`src/generated/utn57_mapping.rs` 是生成代码，所以生成器新增 written unit 时会让本 crate
**编译失败**，而不是只在运行时报错。`MNG` shaper 由 `OnceLock` 每进程构建一次，所有 run 共用。

后端的错误变体本身就是有用信息，因此不做包装。`Utn57TextConversionError::Normalize`
原样携带 `mongol_norm::Error`，并且本 crate 重导出了 `mongol_norm`，调用方无需单独声明
依赖即可 match `UnsupportedPositionedUnit`、`RedundantChachlagMvs`、`ExplicitZwnj`、
`ChainPositionMismatch` 等具体变体：

```rust
use zvvnmod_utn57::{convert_zvvnmod_to_utn57, mongol_norm, Utn57TextConversionError};

match convert_zvvnmod_to_utn57(text) {
    Ok(output) => println!("{output}"),
    Err(Utn57TextConversionError::Normalize(mongol_norm::Error::ChainPositionMismatch)) => { /* … */ }
    Err(error) => eprintln!("{error}"),
}
```

`mongol-norm = "0.5.0"` 提供反向转换所消费的公开无重复 written-unit 流。
`Cargo.lock` 会记录精确解析到的版本，确保 application 和 CLI 构建可复现。

## 验证

```bash
python3 -m unittest discover -s tests -v
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo check --target wasm32-unknown-unknown --lib
cargo package
```

反向关系有两道检查：`tests/reverse_round_trip.rs` 把每一行送回正向转换器，
`tests/reverse_api.rs` 覆盖公开 API。

这里的 Python 只是 `scripts/` 下的构建期生成器套件；库本身运行时不含 Python。
没有任何测试带 `#[ignore]`，也没有任何测试需要先跑安装步骤。

## 许可证

本项目使用 [Apache License 2.0](LICENSE)，与上游 `meco` 和 `meco-rust` 保持一致。
