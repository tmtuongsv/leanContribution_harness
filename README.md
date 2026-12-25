# Lean Contribution Harness (LCH)

LCH là một harness Rust nhỏ hỗ trợ quá trình học Lean 4 và đóng góp cho Mathlib.
Quy định chi tiết của dự án nằm trong [SPEC.md](SPEC.md).

## Mục tiêu

LCH có hai mục tiêu độc lập:

1. **Đóng góp:** tạo ra contribution nhỏ, hữu ích và mong muốn được merge vào Mathlib.
2. **Học:** hiểu Lean 4 và Mathlib đủ để tự viết, chỉnh sửa và bảo vệ contribution.

Không sử dụng số proof pass, số dòng code hoặc số phase hoàn thành làm thước đo
thành công. Thành công thực tế là PR hợp lệ được mở và cuối cùng được merge.

## Nguyên tắc hoạt động

### 1. Không tự động submit

LCH không push, tự mở PR, đăng issue, gửi Zulip hoặc viết PR description.
Tác giả:

- tự viết lời thảo luận và comment;
- tự viết hoặc chịu trách nhiệm nội dung proof;
- kiểm tra code trước khi submit;
- là người duy nhất quyết định commit và push.

AI use phải được disclosure trong PR; code được tạo đáng kể bởi LLM phải có
nhãn `LLM-generated`.

### 2. Ba PR đầu là bài học thực hành

Với ba PR đầu:

- tác giả tự viết proof ban đầu;
- agent chỉ được giải thích khái niệm, đề xuất lemma hoặc comment draft;
- agent không thay thế tác giả trong việc viết proof submitted;
- tác giả phải hiểu mọi dòng và giải thích được từng quyết định thiết kế.

LCH không thay đổi rule này bằng automation.

### 3. Làm việc trực tiếp trong Mathlib

Đóng góp Mathlib được phát triển trực tiếp trong một fork của Mathlib:

1. làm trong file target và vị trí thích hợp;
2. giữ import của module Mathlib hiện có;
3. build module đã thay đổi;
4. kiểm tra axiom bằng `#print axioms`;
5. chạy local CI/relevant test khi có;
6. chờ Mathlib CI và review.

Không copy proof sang layout riêng rồi dịch ngược vào Mathlib nếu không thực sự
cần. Layout `items/<name>/` chủ yếu dành cho work item của `lch verify`.

### 4. Chỉ build tooling khi thực tế cần

`lch verify` hiện là một design note có điều kiện. Nó chỉ được triển khai đầy đủ
khi ít nhất một trong hai vấn đề xảy ra hai lần:

- proof của agent untrusted không thể kiểm tra thủ công đủ tin cậy;
- công việc ngoài Mathlib cần verification record có thể lặp lại.

Cho đến khi điều kiện đó xảy ra, use local build, `#print axioms` và manual review
là workflow chính.

### 5. Phiên bản implementation hiện tại

CLI Rust hiện cung cấp:

- tạo work item;
- kiểm tra layout;
- so sánh base commit;
- scan một số construct được coi là nguy hiểm;
- gọi external comparator;
- ghi `report.json` và `report.md`.

Implementation này chưa thay thế local Lean build/CI của Mathlib. Nó không tự
build container, không chạy Lean kernel độc lập và không thêm verifier chuyên dụng
nếu binary comparator chưa được cung cấp.

## Cài đặt

Yêu cầu:

- Rust/Cargo;
- Git;
- tùy optional: Lean/Lake và comparator khi chạy verification.

Build:

```bash
cargo build
```

Chạy bằng Cargo:

```bash
cargo run -- <subcommand>
```

Cài binary vào PATH:

```bash
cargo install --path .
lch --help
```

## Cấu trúc work item

Lệnh `lch init <name>` tạo:

```text
items/<name>/
  item.md          source, informal statement, assumptions
  Challenge.lean   definitions và theorems ending in sorry
  Solution.lean    proof, xem là untrusted
  config.json      theorem names và permitted axioms
  report/          báo cáo sau khi verify
```

### `item.md`

Ghi:

- source hoặc issue/review yêu cầu;
- phát biểu informal;
- hypotheses;
- tìm kiếm declaration tương đương;
- boundary cases;
- open questions;
- kết quả explain-back.

### `Challenge.lean`

Đây là phần trusted:

- do tác giả viết hoặc review;
- import chỉ Mathlib;
- chứa định nghĩa và theorem với `sorry`;
- không được tác tử agent sửa sau khi base commit được chọn.

### `Solution.lean`

Đây là phần untrusted:

- không được tin cậy khi đọc hoặc chạy;
- có thể chứa proof sai statement, axiom tùy chỉnh hoặc macro;
- agent có thể sửa file này trong quá trình giải proof;
- verifier phải kiểm tra statement và axiom độc lập.

### `config.json`

Ví dụ:

```json
{
  "theorems": [],
  "permitted_axioms": [
    "propext",
    "Classical.choice",
    "Quot.sound"
  ]
}
```

Các theorem name và permitted axiom phải do tác giả chủ động review.

## Tạo work item

```bash
lch init quantile-gap
```

Hoặc khi chạy qua source:

```bash
cargo run -- init quantile-gap
```

Lệnh tạo thư mục `items/quantile-gap/` với các file mẫu.
Tên item phải không rỗng; dùng tên ngắn, mô tả gap hoặc task.

Sau khi tạo:

1. điền source và statement vào `item.md`;
2. viết hoặc review `Challenge.lean`;
3. điền danh sách theorem trong `config.json`;
4. commit trusted base;
5. ghi hash của base commit;
6. mới cho agent edit `Solution.lean`.

## Verify work item

```bash
lch verify items/quantile-gap --base <commit>
```

Qua Cargo:

```bash
cargo run -- verify items/quantile-gap --base <commit>
```

`<commit>` là trusted base do tác giả chọn. Base có thể là SHA đầy đủ,
short SHA hoặc revision Git hợp lệ được `git rev-parse` resolve.

Ví dụ:

```bash
BASE=$(git rev-parse HEAD)
lch verify items/quantile-gap --base "$BASE"
```

### Timeout

Thêm timeout bằng giây:

```bash
lch verify items/quantile-gap --base "$BASE" --timeout 300
```

Timeout được truyền tới lệnh `timeout` khi gọi comparator.
Phải dùng timeout để tránh build hoặc checker treo vô thời hạn.

### External comparator

Thiết lập binary comparator bằng environment variable:

```bash
export LCH_COMPARATOR=/absolute/path/to/comparator
lch verify items/quantile-gap --base "$BASE"
```

Khi không đặt `LCH_COMPARATOR`, CLI gọi `lch-comparator` qua PATH.

Nếu comparator:

- exit thành công: gate `comparator` pass;
- exit thất bại: gate `comparator` fail;
- thiếu binary: kết quả inconclusive;
- timeout/không thể chạy: inconclusive hoặc fail tùy lỗi trả về.

Comparator trong tương lai sẽ được dùng để:

- so statement Challenge và Solution;
- kiểm tra các axiom cho phép;
- replay solution vào Lean kernel;
- phát hiện macro hoặc declaration bypass.

## Các gate hiện tại

Thứ tự chạy:

1. **Layout:** các file bắt buộc phải tồn tại.
2. **Trusted base:** base commit phải resolve được.
3. **Trusted files:** file ngoài `Solution.lean`, `item.md` và `report/`
   trong work item không được thay đổi so với base.
4. **Proof scan:** scan nhanh `sorry`, `sorryAx`, `axiom ` và `native_decide`.
5. **Comparator:** gọi external comparator nếu các gate trước pass.

Nếu layout hoặc trusted-base gate fail, result là `fail`.
Nếu base không resolve hoặc binary checker thiếu, result là `inconclusive`.

Lưu ý: proof scan không thay thế `#print axioms` hoặc comparator.

## Exit code

| Code | Ý nghĩa |
|---|---|
| `0` | Pass |
| `1` | Fail |
| `2` | Inconclusive hoặc operational error |

`inconclusive` không bao giờ được coi là pass.

## Tổ chức Rust và Lean trong workspace

Hai toolchain dùng cây thư mục và output riêng:

```text
leanContribution_harness/
  Cargo.toml          Rust package
  Cargo.lock          Rust dependency lock
  src/                Rust CLI
  target/             Cargo build output, không commit

  SPEC.md             quy tắc dự án
  README.md           hướng dẫn sử dụng
  items/              Lean work items
    <name>/
      item.md
      Challenge.lean
      Solution.lean
      config.json
      report/       LCH report, không commit

  tmp/                Lean/Rust scratch file tạm, không commit
```

Quy tắc phân tách:

- Cargo chỉ quản lý Rust dependency trong `Cargo.toml` và `Cargo.lock`.
- Lean chỉ quản lý source trong `items/<name>/`; không đặt Lean source trong `src/`.
- `target/`, `tmp/`, `*.olean`, `.lake/` và report verification không commit.
- Không chạy `cargo clean` để xóa file Lean hoặc ngược lại.
- Không thêm Lake project chung ở root trừ khi workspace thực sự cần chạy Lean
  module. Khi đó Lake project phải nằm dưới work item hoặc một thư mục riêng,
  không xen lẫn với Rust package.
- Lean toolchain và Lake dependencies thuộc work item hoặc external Mathlib fork.
  Rust toolchain không tham gia build Lean.
- Dùng `lean-toolchain` chỉ trong thư mục Lean project thực sự được pin.
  Không đặt Lean toolchain tại root để Cargo hoặc LCH vô tình thay đổi.

### Scratch Lean file

File thử nhanh có thể đặt trong `tmp/`, ví dụ `tmp/<name>.lean`.
Thư mục này là scratch và không thuộc work item; không chạy verification hoặc
commit các file trong đó.

Khi file scratch trở thành work item thật:

1. chạy `lch init <name>`;
2. chuyển statement đã review vào `Challenge.lean`;
3. chuyển proof đang làm sang `Solution.lean`;
4. điền `item.md` và `config.json`;
5. xóa hoặc giữ scratch cục bộ trong `tmp/` để tiếp tục tham chiếu.

### Thư viện Lean và Mathlib đã cài

Máy này đã có Mathlib, không cần chạy `lake update` hoặc tải thêm package
khi dùng workspace hiện hữu.

- Lean executable: `/home/tmt/.elan/bin/lean`
- Lake executable: `/home/tmt/.elan/bin/lake`
- Elan: `/home/tmt/.elan/bin/elan`
- Toolchain Lean đang hiện hành: `leanprover/lean4:v4.37.1`
- Toolchain pinned trong workspace Mathlib: `leanprover/lean4:v4.36.0`
- Lean 4.36.0: `/home/tmt/.elan/toolchains/leanprover--lean4---v4.36.0`
- Lean workspace chính:
  `/home/tmt/lean_workspace`
- Mathlib build hiện có:
  `/home/tmt/lean_workspace/.lake/packages/mathlib/.lake/build/lib/lean`
- Mã nguồn Mathlib:
  `/home/tmt/lean_workspace/.lake/packages/mathlib/Mathlib`

Không clone hoặc download thêm. Dùng duy nhất workspace
`/home/tmt/lean_workspace` để tránh tạo bản Mathlib trùng lặp.

Chạy file scratch bằng environment của Lake và dùng đúng toolchain pinned:

```bash
cd /home/tmt/lean_workspace
lake env lean /data/Harness/leanContribution_harness/tmp/tmp.lean
```

In ra toàn bộ Lean module search path:

```bash
cd /home/tmt/lean_workspace
lake env printenv LEAN_PATH
```

Environment trong `/home/tmt/lean_workspace` là Lean 4.36.0. Nếu không cần pin
chính xác cho harness, có thể dùng Lean 4.37.1 hiện hành, nhưng không mix `.olean` hoặc dependencies build
giữa hai toolchain. Khi tạo work item thực tế, pin cùng một Lean và Mathlib
revision trong `lean-toolchain`/Lake manifest của work item hoặc external
Mathlib fork.

Để dùng environment này trong mọi terminal và VS Code được mở từ shell,
cấu hình sau đã được thêm vào `~/.bashrc`:

```bash
export ELAN_HOME="$HOME/.elan"
export PATH="$ELAN_HOME/bin:$PATH"
export ELAN_TOOLCHAIN="leanprover/lean4:v4.36.0"

if [ -d "/home/tmt/lean_workspace" ] && command -v lake >/dev/null 2>&1; then
  LEAN_PATH_FROM_LAKE="$(cd /home/tmt/lean_workspace && lake env printenv LEAN_PATH 2>/dev/null)"
  if [ -n "$LEAN_PATH_FROM_LAKE" ]; then
    export LEAN_PATH="$LEAN_PATH_FROM_LAKE"
  fi
  unset LEAN_PATH_FROM_LAKE
fi
```

Sau khi sửa `.bashrc`, nạp lại bằng:

```bash
source ~/.bashrc
lean --version
lake env printenv LEAN_PATH
```

Mở VS Code từ cùng terminal để extension kế thừa environment:

```bash
code /data/Harness/leanContribution_harness
```

Nếu VS Code đã mở trước khi `.bashrc` được nạp, Lean server giữ environment
cũ. Đóng toàn bộ cửa sổ VS Code, rồi mở lại bằng terminal đã chạy `source ~/.bashrc`.
Trong VS Code, chạy **Lean: Restart Server** nếu diagnostic chưa cập nhật.

## Report

Mỗi lần verify ghi hai file:

```text
items/<name>/report/report.json
items/<name>/report/report.md
```

### `report.json`

Chứa:

- base commit;
- solution hash;
- hash của các file work item;
- timestamp;
- overall result;
- từng gate result;
- log.

Ví dụ:

```json
{
  "base_commit": "<commit>",
  "solution_hash": "<sha256>",
  "item_hashes": {},
  "timestamp": 0,
  "result": "pass",
  "gates": []
}
```

### `report.md`

Markdown bám theo cùng thông tin, thuận tiện đọc trong terminal hoặc Git review.

## Manual review trước PR

Hoàn thành checklist trong `item.md` trước khi mở PR:

- [ ] Mỗi hypothesis là cần thiết hoặc lý do giữ hypothesis đã ghi.
- [ ] Hypothesis có concrete instance compile được.
- [ ] Boundary cases đã kiểm tra.
- [ ] Không có declaration tương đương; search query và Mathlib commit đã ghi.
- [ ] Name, module và generality phù hợp code lân cận.
- [ ] Có thể giải thích từng dòng không dùng AI.
- [ ] Explain-back đã ghi bằng lời của tác giả.
- [ ] Open questions và reviewer concerns đã ghi.

Explain-back nên trả lời:

1. Statement nghĩa là gì?
2. Proof dùng những khái niệm Lean/Mathlib nào?
3. Từng bước chứng minh làm gì?
4. Vì sao chọn lemma và design này?
5. Những câu hỏi nào chưa trả lời đầy đủ?
6. Reviewer có thể hỏi phần nào và cách kiểm tra phần đó?

## Quy trình đóng góp thực tế

### Bước 1: chọn lemma

- audit một vùng candidate area;
- tìm gap nhỏ trong theory hiện hữu;
- kiểm tra neighboring declarations;
- xác nhận không có declaration tương đương.

### Bước 2: hỏi trước cộng đồng

- đăng trên Zulip bằng lời tác giả;
- nêu gap, statement và lý do contribution hữu ích;
- không để agent thay tác giả viết comment.

### Bước 3: viết proof

Ba PR đầu:

- proof do tác giả viết;
- dùng Lean LSP để hiểu goal và type;
- agent chỉ hỗ trợ giải thích hoặc đề xuất lemma;
- tránh nhận proof hoàn chỉnh mà không hiểu.

### Bước 4: review nội bộ

- hoàn thành manual review;
- chạy local build;
- chạy `#print axioms`;
- ghi explain-back;
- kiểm tra hypothesis và boundary cases.

### Bước 5: mở PR

- tác giả tự viết PR description;
- disclosure công cụ AI và cách sử dụng;
- thêm `LLM-generated` khi substantial generated code cần nhãn;
- không push hoặc submit tự động.

### Bước 6: học từ review

Ghi lại:

- reviewer sửa gì;
- tại sao cách cũ sai;
- convention mới học được;
- pain point lặp lại.

## Phase sau ba PR

Sau ba PR đã submitted:

1. liệt kê repeated pain points;
2. chỉ automation một pain point nếu nó xảy ra ít nhất hai lần;
3. chỉ build phần `lch verify` nếu một trong điều kiện ở section 4.1 xảy ra
   ít nhất hai lần;
4. nếu không có pain point lặp lại, dừng build thêm tooling.

Công việc không phù hợp Mathlib có thể chuyển sang repository riêng phụ thuộc
Mathlib thay vì mở rộng LCH thành harness tổng quát.

## Test harness

Chạy unit test:

```bash
cargo test
```

Build release:

```bash
cargo build --release
```

Khi thêm gate hoặc thay đổi exit code, test phải cover:

- valid proof;
- `sorry`;
- custom axiom;
- `native_decide`;
- weaker statement;
- extra hypothesis;
- challenge changed;
- macro rewrite;
- declaration bypass;
- solution writes trusted file;
- syntax/type error;
- timeout;
- missing checker.
