# Percy Template (`percy_template`)

## 1. Giới thiệu & Tech Stack

`percy_template` là repository mẫu Frontend dùng **Rust WebAssembly** kết hợp **Percy (`percy-dom`)** — thư viện Isomorphic Virtual DOM với macro `html!` và cơ chế diff/patch hiệu năng cao — cùng **Tailwind CSS v4**, **Trunk** và kiến trúc **Thin Entry + Feature-Based Hybrid**.

### Bảng Tech Stack

| Nhóm              | Công nghệ / Gói                                                                 | Phiên bản (`Cargo.toml` / `package.json`)       | Vai trò                                            |
| :---------------- | :------------------------------------------------------------------------------ | :---------------------------------------------- | :------------------------------------------------- |
| **Virtual DOM**   | `percy-dom`                                                                     | `0.12.1`                                        | Macro `html!`, `PercyDom` diff/patch               |
| **Wasm Bindings** | `wasm-bindgen` / `web-sys`                                                      | `0.2.130` / `0.3.107`                           | Giao tiếp Rust ↔ JS và Web DOM API                 |
| **Serialization** | `serde` / `serde_json`                                                          | `1.0.229` / `1.0.154`                           | Serialize/Deserialize dữ liệu JSON                 |
| **Validation**    | `validator`                                                                     | `0.21.0`                                        | Xác thực biểu mẫu qua `#[derive(Validate)]`        |
| **Diagnostics**   | `console_error_panic_hook`                                                      | `0.1.7`                                         | Ghi log panic Rust ra DevTools Console             |
| **Wasm Bundler**  | `trunk`                                                                         | `0.22.2`                                        | Biên dịch Wasm & nhúng tài nguyên vào `index.html` |
| **Styling**       | `tailwindcss` / `@tailwindcss/cli`                                              | `^4.3.5` / `^4.3.5`                             | Tailwind CSS v4 (`@import "tailwindcss";`)         |
| **Linting (JS)**  | `eslint` / `@eslint/js` / `eslint-config-prettier` / `globals`                  | `^10.16.0` / `^10.0.1` / `^10.1.9` / `^17.14.0` | Kiểm tra mã Node ESM (`scripts/`) theo Flat Config |
| **Formatting**    | `prettier` / `prettier-plugin-tailwindcss`                                      | `^3.10.1` / `^0.8.1`                            | Định dạng mã & sắp xếp class Tailwind tự động      |
| **Git Hooks**     | `husky` / `lint-staged` / `@commitlint/cli` / `@commitlint/config-conventional` | `^9.1.7` / `^17.6.3` / `^21.3.0` / `^21.3.0`    | Kiểm soát pre-commit & Conventional Commits        |

## 2. Yêu cầu hệ thống

- **Rust**: `stable` (đã cài target `wasm32-unknown-unknown`, `rustfmt`, `clippy`).
- **Trunk**: `>= 0.21` (khuyến nghị `0.22.2`) để build/serve ứng dụng Rust Wasm.
- **Node.js**: `>= 22` (xem `.nvmrc`) và `npm`.
- **Git**: `>= 2.40` (để kích hoạt Husky Git hooks).

## 3. Quick Start

```bash
# 1. Cài đặt các gói Node (Tailwind CSS v4, Prettier, ESLint, Husky)
npm install

# 2. Tạo tệp biến môi trường (nếu chưa có)
cp .env.example .env

# 3. Khởi chạy môi trường phát triển (mặc định cổng 5000 từ .env)
npm run dev

# Hoặc ghi đè cổng chạy tạm thời mà không sửa .env (PowerShell):
# $env:PORT="5003"; npm run dev
```

## 4. Biến môi trường (`.env`)

Tệp `.env` được đọc tự động bởi `scripts/env.mjs`, nhưng biến môi trường hệ thống (`process.env.PORT`) **luôn có độ ưu tiên cao hơn** `.env` (fallback mặc định `5000`). Không commit tệp `.env` lên Git.

| Biến           | Giá trị mặc định (`.env.example`) | Mô tả                                                                         |
| :------------- | :-------------------------------- | :---------------------------------------------------------------------------- |
| `PORT`         | `5000`                            | Cổng lắng nghe cho `npm run dev` (Trunk) và `npm run preview` (static server) |
| `APP_URL`      | `http://localhost:5000`           | Địa chỉ URL công khai của ứng dụng Frontend                                   |
| `API_BASE_URL` | `http://localhost:8000/api`       | URL gốc của dịch vụ Backend API                                               |

## 5. Sơ đồ cây thư mục & Quy tắc đặt file

```text
percy_template/
├── .github/
│   └── pull_request_template.md    # Mẫu Pull Request chuẩn
├── .husky/
│   ├── commit-msg                  # Kiểm tra Conventional Commits
│   └── pre-commit                  # Chạy lint-staged trước khi commit
├── .vscode/
│   ├── extensions.json             # Extension khuyến nghị cho VS Code
│   └── settings.json               # Format on save, rust-analyzer wasm32
├── scripts/
│   ├── build.mjs                   # Build Tailwind CSS v4 (--minify) + Trunk release
│   ├── dev.mjs                     # Watch Tailwind CSS v4 + Trunk serve theo PORT
│   ├── env.mjs                     # Nạp .env với độ ưu tiên process.env > .env
│   └── preview.mjs                 # Static HTTP server phục vụ dist/ theo PORT
├── src/
│   ├── components/
│   │   └── ui/
│   │       ├── badge.rs            # Component Badge tái sử dụng
│   │       └── icons.rs            # Bộ icon SVG phong cách Lucide
│   ├── config/
│   │   └── env.rs                  # Cấu hình ứng dụng (AppConfig)
│   ├── features/
│   │   └── example/                # Feature mẫu theo mô hình Feature-Based Hybrid
│   │       ├── api/                # Dữ liệu khởi tạo, builder endpoint, JSON payload
│   │       ├── components/         # Giao diện Percy VDOM (html! macro)
│   │       ├── schemas/            # Schema xác thực biểu mẫu với validator
│   │       ├── services/           # ExampleStore quản lý state Rc<RefCell<...>> & PercyDom
│   │       └── types/              # Kiểu dữ liệu miền nghiệp vụ
│   ├── styles/
│   │   └── global.css              # Điểm vào Tailwind CSS v4 (@import "tailwindcss";)
│   ├── utils/
│   │   └── cn.rs                   # Helper gộp và chuẩn hóa chuỗi class Tailwind
│   ├── lib.rs                      # Thin entry: mount PercyDom::new_replace_mount
│   └── main.rs                     # Entry binary gọi percy_template::run()
├── AGENTS.md                       # Quy chuẩn kiến trúc dành cho AI & lập trình viên
├── CLAUDE.md                       # Trỏ tới @AGENTS.md
├── Cargo.toml                      # Khai báo crate Rust Wasm
├── Trunk.toml                      # Cấu hình Trunk (không hardcode port)
├── index.html                      # Khung HTML nhúng CSS và Wasm qua Trunk
├── package.json                    # Scripts & công cụ chất lượng mã nguồn
└── rust-toolchain.toml             # Toolchain stable + wasm32-unknown-unknown
```

**Quy tắc đặt file:**

- Mọi tính năng mới đặt trong `src/features/<ten_tinh_nang>/` với các module `api/`, `components/`, `schemas/`, `services/`, `types/`.
- Luôn dùng import tuyệt đối theo `crate::...`.
- Thành phần UI dùng chung đặt tại `src/components/ui/`; không trộn logic nghiệp vụ vào `src/main.rs` hay `src/lib.rs`.

## 6. Danh sách NPM Scripts & Conventional Commits

### NPM Scripts

| Lệnh                   | Mô tả                                                                                   |
| :--------------------- | :-------------------------------------------------------------------------------------- |
| `npm run dev`          | Biên dịch & theo dõi Tailwind CSS v4 + chạy `trunk serve` theo `PORT`                   |
| `npm run build`        | Biên dịch Tailwind CSS v4 (`--minify`) + đóng gói `trunk build --release` vào `dist/`   |
| `npm run preview`      | Khởi chạy static HTTP server phục vụ thư mục `dist/` theo `PORT`                        |
| `npm run type-check`   | Kiểm tra kiểu Rust cho target `wasm32-unknown-unknown`                                  |
| `npm run lint`         | Chạy `cargo clippy --target wasm32-unknown-unknown -- -D warnings` và `eslint scripts/` |
| `npm run format`       | Định dạng toàn bộ mã Rust (`cargo fmt`) và JS/JSON/CSS/HTML/MD (`prettier --write .`)   |
| `npm run format:check` | Kiểm tra định dạng mã nguồn mà không ghi đè file                                        |

### Quy ước Conventional Commits

Mỗi commit phải tuân theo cấu trúc `<type>(<scope>): <mô tả ngắn>` (được kiểm tra tự động bởi Commitlint):

- `feat`: Thêm tính năng mới (VD: `feat(example): add task filtering`)
- `fix`: Sửa lỗi (VD: `fix(example): prevent empty task title`)
- `refactor`: Tái cấu trúc mã nguồn không đổi hành vi
- `docs`: Cập nhật tài liệu
- `style`: Thay đổi định dạng, CSS không ảnh hưởng logic
- `test`: Bổ sung hoặc chỉnh sửa kiểm thử
- `chore` / `ci`: Cập nhật công cụ build, phụ thuộc, cấu hình CI
