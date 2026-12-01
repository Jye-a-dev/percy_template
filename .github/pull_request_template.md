## Mô tả thay đổi

<!-- Tóm tắt ngắn gọn mục tiêu và phạm vi của Pull Request này -->

## Loại thay đổi

- [ ] `feat`: Tính năng mới
- [ ] `fix`: Sửa lỗi
- [ ] `refactor`: Tái cấu trúc mã nguồn (không thay đổi hành vi)
- [ ] `docs`: Cập nhật tài liệu
- [ ] `chore` / `ci`: Bảo trì cấu hình, build hoặc CI

## Kiểm tra trước khi gửi PR

- [ ] `npm run type-check` (Rust `wasm32-unknown-unknown`) vượt qua không lỗi
- [ ] `npm run lint` (`cargo clippy -D warnings` + ESLint) vượt qua không cảnh báo
- [ ] `npm run build` đóng gói Tailwind CSS v4 + Trunk Wasm thành công
- [ ] Không commit tệp `.env` chứa thông tin nhạy cảm
- [ ] Tuân thủ kiến trúc Thin Entry + Feature-Based Hybrid (`crate::features::*`)
