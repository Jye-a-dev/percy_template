# AGENTS.md — Quy chuẩn phát triển `percy_template`

## 1. Tech Stack & Nền tảng

- **Frontend Runtime**: Rust WebAssembly (`wasm32-unknown-unknown`) với `percy-dom` (`html!` macro + `PercyDom` Virtual DOM diff/patch).
- **Bundler & Styling**: Trunk đóng gói Wasm + Tailwind CSS v4 (`@import "tailwindcss";`, không dùng `tailwind.config.js`).
- **Validation & Serialization**: `validator` (`#[derive(Validate)]`) + `serde` / `serde_json`.
- **Node Scripts**: ESM (`"type": "module"`) quản lý dev/build/preview, đọc `.env` với `process.env.PORT` luôn ưu tiên ghi đè.

## 2. Kiến trúc Thin Entry + Feature-Based Hybrid

- `src/main.rs` và `src/lib.rs` phải mỏng: chỉ khởi tạo panic hook, đọc `crate::config::env`, mount `PercyDom::new_replace_mount` và ủy quyền toàn bộ giao diện cho `crate::features::*`.
- Mỗi tính năng nằm gọn trong `src/features/<feature>/` với đầy đủ: `api/`, `components/`, `schemas/`, `services/` (hoặc `stores/`), `types/`.
- Thành phần dùng chung đặt tại `src/components/ui/` (kèm icon SVG Lucide tại `src/components/ui/icons.rs`), tiện ích gộp class tại `src/utils/cn.rs`.
- Luôn import theo đường dẫn tuyệt đối từ gốc crate (`crate::...`), tránh đường dẫn tương đối lồng nhiều cấp (`super::super::`).

## 3. Quy tắc Percy Isomorphic VDOM & State

- Xây dựng giao diện bằng macro `html! { ... }` trả về `VirtualNode`.
- Quản lý trạng thái sạch bằng `Rc<RefCell<...>>` trong `stores/` hoặc `services/`; mỗi thay đổi trạng thái gọi `PercyDom::update(new_vdom)` để diff/patch tối ưu.
- Tách biệt dữ liệu form, validation (`validator::Validate`) và render UI; không viết logic nghiệp vụ trực tiếp trong closure sự kiện DOM.
- Chuẩn hóa class Tailwind bằng helper `crate::utils::cn::cn(&[...])`.

## 4. Biến môi trường & Cổng chạy

- Không hardcode cổng trong `Trunk.toml` hoặc `package.json`; cấu hình qua `.env` (`PORT=5000`) và cho phép ghi đè bằng biến môi trường `PORT`.
- Không commit `.env`; luôn cập nhật `.env.example` khi thêm biến mới.

## 5. Chất lượng mã nguồn & Conventional Commits

- Trước khi commit/PR phải vượt qua 100%: `npm run type-check`, `npm run lint` (`cargo clippy -D warnings` + ESLint), `npm run build`.
- Commit message bắt buộc tuân thủ Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`, `test:`, `ci:`), kiểm soát tự động bởi Husky + Commitlint + lint-staged.
- Không tạo file báo cáo/log `.md`, `.log`, `.txt` ngoài các tài liệu chuẩn của repository.
